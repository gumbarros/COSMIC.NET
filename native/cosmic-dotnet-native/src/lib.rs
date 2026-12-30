//! Temporary M0 ABI. See docs/spikes/m0-report.md for the wire format.
mod app;
mod model;
mod runtime;

use cosmic::iced::futures::task::AtomicWaker;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::panic::catch_unwind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

const ABI_VERSION: u32 = 0x4d30_0001;
const HELLO_ID: &str = "org.example.CosmicNetHello";
const SECOND_ID: &str = "org.example.CosmicNetSecond";
const MAX_LABEL_BYTES: usize = 16 * 1024;
const QUEUE_CAPACITY: usize = 8;

const OK: i32 = 0;
const INVALID_ARG: i32 = -1;
const STATE: i32 = -3;
const QUEUE_FULL: i32 = -4;
const INTERNAL: i32 = -6;
const CALLBACK: i32 = -8;

type EventFn = extern "C" fn(*mut c_void, *const u8, usize) -> i32;

#[derive(Clone, Copy)]
struct Callback {
    function: EventFn,
    // Opaque managed cookie. Native code never dereferences it.
    context: usize,
}

impl Callback {
    fn emit(self, event: u8) -> i32 {
        self.emit_bytes(&[event])
    }

    fn emit_bytes(self, event: &[u8]) -> i32 {
        (self.function)(self.context as *mut c_void, event.as_ptr(), event.len())
    }
}

#[derive(PartialEq)]
enum Phase {
    Created,
    Running,
    Stopping,
    Stopped,
}

struct Session {
    handle: u64,
    second_id: bool,
    phase: Phase,
    callback: Callback,
    callback_failed: bool,
    queue: VecDeque<String>,
    ingress_pending: bool,
}

struct Bridge {
    last_handle: u64,
    attempted_run: bool,
    session: Option<Session>,
}

static BRIDGE: Mutex<Bridge> = Mutex::new(Bridge {
    last_handle: 0,
    attempted_run: false,
    session: None,
});
static INGRESS: AtomicWaker = AtomicWaker::new();

fn bridge() -> MutexGuard<'static, Bridge> {
    BRIDGE.lock().unwrap_or_else(|error| error.into_inner())
}

impl Bridge {
    fn session_mut(&mut self, handle: u64) -> Result<&mut Session, i32> {
        self.session
            .as_mut()
            .filter(|session| session.handle == handle)
            .ok_or(STATE)
    }
}

fn status(operation: impl FnOnce() -> Result<(), i32>) -> i32 {
    match catch_unwind(std::panic::AssertUnwindSafe(operation)) {
        Ok(Ok(())) => OK,
        Ok(Err(code)) => code,
        Err(_) => INTERNAL,
    }
}

/// # Safety
/// The caller provides a readable buffer for the duration of the call.
unsafe fn utf8<'a>(data: *const u8, len: usize, max: usize) -> Result<&'a str, i32> {
    if data.is_null() || len == 0 || len > max {
        return Err(INVALID_ARG);
    }
    // SAFETY: caller guarantees readable memory. The checks above bound its length.
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let text = std::str::from_utf8(bytes).map_err(|_| INVALID_ARG)?;
    if text.contains('\0') {
        return Err(INVALID_ARG);
    }
    Ok(text)
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_m0_version() -> u32 {
    ABI_VERSION
}

/// # Safety
/// app_id must point to app_id_len readable bytes. out_handle must be
/// aligned, writable and disjoint from the input. Callback and context must
/// remain valid through destroy; the callback must return without unwinding.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmic_m0_create(
    app_id: *const u8,
    app_id_len: usize,
    callback: Option<EventFn>,
    context: *mut c_void,
    out_handle: *mut u64,
) -> i32 {
    status(|| {
        if out_handle.is_null() || !out_handle.is_aligned() {
            return Err(INVALID_ARG);
        }
        // SAFETY: the caller supplies valid output storage.
        unsafe { out_handle.write(0) };
        let function = callback.ok_or(INVALID_ARG)?;
        // SAFETY: the caller supplies the readable input for this invocation.
        let second_id = match unsafe { utf8(app_id, app_id_len, 255) }? {
            HELLO_ID => false,
            SECOND_ID => true,
            _ => return Err(INVALID_ARG),
        };
        let mut bridge = bridge();
        if bridge.session.is_some() || bridge.attempted_run {
            return Err(STATE);
        }
        let handle = bridge.last_handle.checked_add(1).ok_or(INTERNAL)?;
        bridge.last_handle = handle;
        bridge.session = Some(Session {
            handle,
            second_id,
            phase: Phase::Created,
            callback: Callback {
                function,
                context: context as usize,
            },
            callback_failed: false,
            queue: VecDeque::new(),
            ingress_pending: false,
        });
        // SAFETY: the caller supplies valid output storage.
        unsafe { out_handle.write(handle) };
        Ok(())
    })
}

/// # Safety
/// data must point to len readable bytes for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmic_m0_submit_label(handle: u64, data: *const u8, len: usize) -> i32 {
    status(|| {
        // SAFETY: the caller supplies readable memory for this invocation.
        let label = unsafe { utf8(data, len, MAX_LABEL_BYTES) }?;
        let signal = {
            let mut bridge = bridge();
            let session = bridge.session_mut(handle)?;
            match session.phase {
                Phase::Created if session.queue.is_empty() => {}
                Phase::Running if session.queue.len() < QUEUE_CAPACITY => {}
                Phase::Running => return Err(QUEUE_FULL),
                _ => return Err(STATE),
            }
            session.queue.push_back(label.to_owned());
            session.phase == Phase::Running
        };
        if signal {
            INGRESS.wake();
        }
        Ok(())
    })
}

fn take_run_attempt() -> bool {
    static ATTEMPTED: AtomicBool = AtomicBool::new(false);
    !ATTEMPTED.swap(true, Ordering::Relaxed)
}

fn is_main_thread() -> bool {
    let Ok(thread) = std::fs::read_link("/proc/thread-self") else {
        return false;
    };
    thread
        .file_name()
        .is_some_and(|tid| tid == std::process::id().to_string().as_str())
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_m0_run(handle: u64) -> i32 {
    status(|| {
        if !is_main_thread() {
            return Err(STATE);
        }
        let (second_id, callback, label) = {
            let mut bridge = bridge();
            if bridge.attempted_run {
                return Err(STATE);
            }
            let session = bridge.session_mut(handle)?;
            if session.queue.is_empty() || !take_run_attempt() {
                return Err(STATE);
            }
            let label = session.queue.pop_front().ok_or(STATE)?;
            session.phase = Phase::Running;
            let args = (session.second_id, session.callback, label);
            bridge.attempted_run = true;
            args
        };

        // Record termination even if libcosmic panics, so destroy remains legal.
        let result = catch_unwind(|| {
            let flags = app::Flags {
                handle,
                callback,
                label,
            };
            if second_id {
                app::run::<true>(flags)
            } else {
                app::run::<false>(flags)
            }
        });
        let callback_failed = {
            let mut bridge = bridge();
            let session = bridge.session_mut(handle)?;
            session.phase = Phase::Stopping;
            session.callback_failed
        };

        let outcome = match result {
            _ if callback_failed => Err(CALLBACK),
            Ok(Ok(())) if callback.emit(app::CLOSED) != OK => Err(CALLBACK),
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => {
                eprintln!("M0 libcosmic error: {error}");
                Err(INTERNAL)
            }
            Err(_) => Err(INTERNAL),
        };

        let mut bridge = bridge();
        let session = bridge.session_mut(handle)?;
        session.queue.clear();
        session.phase = Phase::Stopped;
        outcome
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_m0_request_stop(handle: u64) -> i32 {
    status(|| {
        {
            let mut bridge = bridge();
            let session = bridge.session_mut(handle)?;
            match session.phase {
                Phase::Running => session.phase = Phase::Stopping,
                Phase::Stopping => return Ok(()),
                _ => return Err(STATE),
            }
        }
        INGRESS.wake();
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_m0_destroy(handle: u64) -> i32 {
    status(|| {
        let mut bridge = bridge();
        let session = bridge.session_mut(handle)?;
        if matches!(session.phase, Phase::Running | Phase::Stopping) {
            return Err(STATE);
        }
        bridge.session = None;
        Ok(())
    })
}
