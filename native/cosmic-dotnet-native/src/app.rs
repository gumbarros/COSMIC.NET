use crate::{Callback, HELLO_ID, INGRESS, OK, Phase, SECOND_ID, bridge};
use cosmic::app::{Core, Settings, Task};
use cosmic::iced::futures::stream;
use cosmic::{Application, ApplicationExt, Element, iced, widget};
use std::task::Poll;

const READY: u8 = 1;
const CLICK: u8 = 2;
const LABEL_APPLIED: u8 = 3;
pub(crate) const CLOSED: u8 = 4;

pub(crate) struct Flags {
    pub handle: u64,
    pub callback: Callback,
    pub label: String,
}

pub(crate) fn run<const SECOND: bool>(flags: Flags) -> iced::Result {
    let settings = Settings::default()
        .size(iced::Size::new(460.0, 240.0))
        .default_mmap_threshold(None);
    cosmic::app::run::<Hello<SECOND>>(settings, flags)
}

struct Hello<const SECOND: bool> {
    core: Core,
    flags: Flags,
}

#[derive(Clone, Debug)]
enum Message {
    Opened,
    Click,
    Ingress,
}

fn ingress(handle: &u64) -> impl stream::Stream<Item = Message> + use<> {
    let handle = *handle;
    stream::poll_fn(move |context| {
        // Register before checking the queue, so a concurrent submit cannot
        // leave queued work behind while the subscription sleeps.
        INGRESS.register(context.waker());
        let mut bridge = bridge();
        let Ok(session) = bridge.session_mut(handle) else {
            return Poll::Ready(None);
        };
        if session.ingress_pending {
            return Poll::Pending;
        }
        match session.phase {
            Phase::Running if session.queue.is_empty() => Poll::Pending,
            Phase::Running | Phase::Stopping => {
                session.ingress_pending = true;
                Poll::Ready(Some(Message::Ingress))
            }
            _ => Poll::Ready(None),
        }
    })
}

impl<const SECOND: bool> Application for Hello<SECOND> {
    type Executor = iced::executor::Default;
    type Flags = Flags;
    type Message = Message;

    const APP_ID: &'static str = if SECOND { SECOND_ID } else { HELLO_ID };

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, flags: Flags) -> (Self, Task<Message>) {
        let mut app = Self { core, flags };
        let title = format!("Cosmic.Net M0 — {}", Self::APP_ID);
        let task = app.set_window_title(title, iced::window::Id::RESERVED);
        (app, task)
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch([
            iced::window::open_events().map(|_| Message::Opened),
            iced::Subscription::run_with(self.flags.handle, ingress),
        ])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let label = {
            let mut bridge = bridge();
            let Ok(session) = bridge.session_mut(self.flags.handle) else {
                return iced::exit();
            };
            if session.phase == Phase::Stopping {
                return iced::exit();
            }
            if matches!(message, Message::Ingress) {
                session.ingress_pending = false;
                session.queue.pop_front()
            } else {
                None
            }
        };

        let callback = self.flags.callback;
        let result = match message {
            Message::Opened => callback.emit(READY),
            Message::Click => callback.emit(CLICK),
            Message::Ingress => {
                INGRESS.wake();
                let Some(label) = label else {
                    return Task::none();
                };
                self.flags.label = label;
                let mut event = Vec::with_capacity(1 + self.flags.label.len());
                event.push(LABEL_APPLIED);
                event.extend_from_slice(self.flags.label.as_bytes());
                callback.emit_bytes(&event)
            }
        };
        if result != OK {
            let mut bridge = bridge();
            if let Ok(session) = bridge.session_mut(self.flags.handle) {
                session.callback_failed = true;
                session.phase = Phase::Stopping;
            }
            return iced::exit();
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        widget::column([])
            .padding(24)
            .spacing(12)
            .push(widget::text(self.flags.label.as_str()))
            .push(widget::button::standard("Update label").on_press(Message::Click))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        QUEUE_CAPACITY, QUEUE_FULL, STATE, cosmic_m0_create, cosmic_m0_destroy,
        cosmic_m0_request_stop, cosmic_m0_submit_label,
    };
    use cosmic::iced::futures::Stream;
    use std::ffi::c_void;
    use std::pin::pin;
    use std::ptr;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Wake, Waker};

    #[test]
    fn copied_labels_bounded_ingress_and_wake_from_worker() {
        extern "C" fn unexpected_callback(_: *mut c_void, _: *const u8, _: usize) -> i32 {
            crate::CALLBACK
        }

        #[derive(Default)]
        struct WakeCount(AtomicUsize);

        impl Wake for WakeCount {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }

        let mut handle = 0;
        // SAFETY: both pointers refer to valid memory for the entire call.
        let created = unsafe {
            cosmic_m0_create(
                HELLO_ID.as_ptr(),
                HELLO_ID.len(),
                Some(unexpected_callback),
                ptr::null_mut(),
                &mut handle,
            )
        };
        assert_eq!(created, OK);
        bridge().session_mut(handle).unwrap().phase = Phase::Running;

        let mut stream = pin!(ingress(&handle));
        let wakes = Arc::new(WakeCount::default());
        let waker = Waker::from(wakes.clone());
        let mut context = Context::from_waker(&waker);
        assert!(stream.as_mut().poll_next(&mut context).is_pending());

        std::thread::spawn(move || {
            let mut label = *b"hello";
            // SAFETY: label lives through each submit and is readable.
            assert_eq!(
                unsafe { cosmic_m0_submit_label(handle, label.as_ptr(), label.len()) },
                OK
            );
            label.fill(b'X');
            for _ in 1..QUEUE_CAPACITY {
                // SAFETY: label lives through each submit and is readable.
                assert_eq!(
                    unsafe { cosmic_m0_submit_label(handle, label.as_ptr(), label.len()) },
                    OK
                );
            }
            // SAFETY: label lives through submit and is readable.
            assert_eq!(
                unsafe { cosmic_m0_submit_label(handle, label.as_ptr(), label.len()) },
                QUEUE_FULL
            );
        })
        .join()
        .unwrap();

        assert_eq!(wakes.0.load(Ordering::Relaxed), 1);
        assert!(matches!(
            stream.as_mut().poll_next(&mut context),
            Poll::Ready(Some(Message::Ingress))
        ));
        assert!(stream.as_mut().poll_next(&mut context).is_pending());
        assert_eq!(cosmic_m0_request_stop(handle), OK);
        assert_eq!(cosmic_m0_request_stop(handle), OK);
        assert_eq!(cosmic_m0_destroy(handle), STATE);

        {
            let mut bridge = bridge();
            let session = bridge.session_mut(handle).unwrap();
            assert_eq!(session.queue.len(), QUEUE_CAPACITY);
            assert_eq!(session.queue.pop_front().as_deref(), Some("hello"));
            assert!(session.queue.iter().all(|label| label == "XXXXX"));
            session.phase = Phase::Stopped;
        }
        assert_eq!(cosmic_m0_destroy(handle), OK);
    }
}
