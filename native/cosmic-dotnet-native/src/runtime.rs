use crate::model::Tree;
use crate::{
    CALLBACK, Callback, EventFn, HELLO_ID, INTERNAL, INVALID_ARG, OK, Phase, QUEUE_FULL, SECOND_ID,
    STATE, is_main_thread, status, take_run_attempt, utf8,
};
use cosmic::app::{Core, Settings, Task};
use cosmic::iced::futures::{stream, task::AtomicWaker};
use cosmic::{Application, ApplicationExt, Element, iced, widget};
use cosmic_protocol::{
    Frame, FrameKind, MAX_FRAME_LEN, Property, Record, VERSION_BYTES, WidgetKind,
};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::Poll;

const PROTOCOL: i32 = -5;
const LIMIT: i32 = -7;
const VERSION: i32 = -2;
const QUEUE_FRAMES: usize = 64;
const QUEUE_BYTES: usize = 8 * MAX_FRAME_LEN;
const WINDOW: iced::window::Id = iced::window::Id::RESERVED;

struct Session {
    id: u64,
    second: bool,
    callback: Callback,
    phase: Phase,
    queue: VecDeque<Vec<u8>>,
    queued_bytes: usize,
    wake: bool,
    scheduled: bool,
}

#[derive(Default)]
struct Sessions {
    last_id: u64,
    active: Option<Session>,
}

static SESSIONS: Mutex<Sessions> = Mutex::new(Sessions {
    last_id: 0,
    active: None,
});
static INGRESS: AtomicWaker = AtomicWaker::new();

fn sessions() -> MutexGuard<'static, Sessions> {
    SESSIONS.lock().unwrap_or_else(|error| error.into_inner())
}

impl Sessions {
    fn get(&mut self, id: u64) -> Result<&mut Session, i32> {
        self.active.as_mut().filter(|s| s.id == id).ok_or(STATE)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_get_abi_version() -> u32 {
    1
}

/// # Safety
/// The ID must be readable and output must be aligned, writable, and disjoint
/// from the input. Callback and context must remain valid until destroy;
/// the callback must not unwind.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmic_create(
    app_id: *const u8,
    len: usize,
    callback: Option<EventFn>,
    context: *mut c_void,
    output: *mut u64,
) -> i32 {
    status(|| {
        if output.is_null() || !output.is_aligned() {
            return Err(INVALID_ARG);
        }
        // SAFETY: writable aligned output is the caller's precondition.
        unsafe { output.write(0) };
        let function = callback.ok_or(INVALID_ARG)?;
        // SAFETY: readable ID buffer is the caller's precondition.
        let second = match unsafe { utf8(app_id, len, 255) }? {
            HELLO_ID => false,
            SECOND_ID => true,
            _ => return Err(INVALID_ARG),
        };
        let mut sessions = sessions();
        if sessions.active.is_some() {
            return Err(STATE);
        }
        let id = sessions.last_id.checked_add(1).ok_or(LIMIT)?;
        sessions.last_id = id;
        sessions.active = Some(Session {
            id,
            second,
            callback: Callback {
                function,
                context: context as usize,
            },
            phase: Phase::Created,
            queue: VecDeque::new(),
            queued_bytes: 0,
            wake: false,
            scheduled: false,
        });
        // SAFETY: writable aligned output is the caller's precondition.
        unsafe { output.write(id) };
        Ok(())
    })
}

/// # Safety
/// The caller supplies a readable buffer of len bytes for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmic_submit(id: u64, data: *const u8, len: usize) -> i32 {
    status(|| {
        if data.is_null() || len == 0 {
            return Err(INVALID_ARG);
        }
        if len > MAX_FRAME_LEN {
            return Err(LIMIT);
        }
        // SAFETY: caller supplies readable memory; len is bounded above.
        let bytes = unsafe { std::slice::from_raw_parts(data, len) };
        check_header(bytes)?;
        let signal = {
            let mut sessions = sessions();
            let session = sessions.get(id)?;
            match session.phase {
                Phase::Created if session.queue.is_empty() => {}
                Phase::Running => {}
                _ => return Err(STATE),
            }
            if session.queue.len() == QUEUE_FRAMES || session.queued_bytes + len > QUEUE_BYTES {
                return Err(QUEUE_FULL);
            }
            session.queue.push_back(bytes.to_vec());
            session.queued_bytes += len;
            session.phase == Phase::Running
        };
        if signal {
            INGRESS.wake();
        }
        Ok(())
    })
}

fn check_header(bytes: &[u8]) -> Result<(), i32> {
    let Some(header) = bytes.first_chunk::<32>() else {
        return Err(PROTOCOL);
    };
    if &header[..4] != b"CSUI" {
        return Err(PROTOCOL);
    }
    if header[4..8] != VERSION_BYTES {
        return Err(VERSION);
    }
    if header[8..12] != [1, 0, 0, 0]
        || u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize != bytes.len() - 32
        || header[16..24] == [0; 8]
    {
        return Err(PROTOCOL);
    }
    Ok(())
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_wake(id: u64) -> i32 {
    status(|| {
        let signal = {
            let mut sessions = sessions();
            let session = sessions.get(id)?;
            if session.phase != Phase::Running {
                return Err(STATE);
            }
            !std::mem::replace(&mut session.wake, true)
        };
        if signal {
            INGRESS.wake();
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_request_stop(id: u64) -> i32 {
    status(|| {
        {
            let mut sessions = sessions();
            let session = sessions.get(id)?;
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
pub extern "C" fn cosmic_destroy(id: u64) -> i32 {
    status(|| {
        let mut sessions = sessions();
        if matches!(sessions.get(id)?.phase, Phase::Running | Phase::Stopping) {
            return Err(STATE);
        }
        sessions.active = None;
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cosmic_run(id: u64) -> i32 {
    status(|| {
        if !is_main_thread() {
            return Err(STATE);
        }
        let (bytes, second, callback) = {
            let mut sessions = sessions();
            let session = sessions.get(id)?;
            if session.phase != Phase::Created || session.queue.is_empty() || !take_run_attempt() {
                return Err(STATE);
            }
            let bytes = session.queue.pop_front().ok_or(STATE)?;
            session.queued_bytes -= bytes.len();
            session.phase = Phase::Running;
            (bytes, session.second, session.callback)
        };
        let result =
            std::panic::catch_unwind(|| run(id, second, callback, &bytes)).unwrap_or(Err(INTERNAL));
        let mut sessions = sessions();
        let session = sessions.get(id)?;
        session.phase = Phase::Stopped;
        session.queue.clear();
        session.queued_bytes = 0;
        result
    })
}

struct Events {
    callback: Callback,
    sequence: u64,
    revision: u64,
}

fn apply(tree: &mut Tree, bytes: &[u8]) -> Result<u64, &'static str> {
    let frame = cosmic_protocol::decode(bytes).map_err(|_| "Malformed batch")?;
    let sequence = frame.sequence;
    tree.apply(frame)?;
    Ok(sequence)
}

fn reject(bytes: &[u8], message: &str) -> Record {
    let sequence = u64::from_le_bytes(bytes[16..24].try_into().unwrap());
    Record::Reject {
        batch_sequence: sequence,
        status: PROTOCOL,
        message: message.into(),
    }
}

fn run(id: u64, second: bool, callback: Callback, bytes: &[u8]) -> Result<(), i32> {
    let mut tree = Tree::default();
    let mut events = Events {
        callback,
        sequence: 0,
        revision: 0,
    };
    if let Err(message) = apply(&mut tree, bytes) {
        send(&Mutex::new(events), reject(bytes, message))?;
        return Err(PROTOCOL);
    }
    events.revision = tree.revision;
    let dimensions = window_size(&tree);
    let settings = Settings::default()
        .size(dimensions)
        .default_mmap_threshold(None);
    let result = Arc::new(AtomicI32::new(OK));
    let events = Arc::new(Mutex::new(events));
    let flags = Flags {
        id,
        tree,
        result: result.clone(),
        events: events.clone(),
    };
    let window = if second {
        cosmic::app::run::<App<true>>(settings, flags)
    } else {
        cosmic::app::run::<App<false>>(settings, flags)
    };
    sessions().get(id)?.phase = Phase::Stopping;
    let status = result.load(Ordering::Relaxed);
    if let Err(error) = window {
        eprintln!("Cosmic.Net libcosmic: {error}");
        return Err(INTERNAL);
    }
    // Closed is sent after the native loop has released the view and subscriptions.
    if status != CALLBACK {
        send(&events, Record::Closed)?;
    }
    if status == OK { Ok(()) } else { Err(status) }
}

fn send(events: &Mutex<Events>, record: Record) -> Result<(), i32> {
    let (callback, bytes) = {
        let mut events = events.lock().map_err(|_| INTERNAL)?;
        events.sequence = events.sequence.checked_add(1).ok_or(LIMIT)?;
        let bytes = cosmic_protocol::encode(&Frame {
            kind: FrameKind::Event,
            sequence: events.sequence,
            revision: events.revision,
            records: vec![record],
        })
        .map_err(|_| INTERNAL)?;
        (events.callback, bytes)
    };
    if callback.emit_bytes(&bytes) == OK {
        Ok(())
    } else {
        Err(CALLBACK)
    }
}

struct Flags {
    id: u64,
    tree: Tree,
    result: Arc<AtomicI32>,
    events: Arc<Mutex<Events>>,
}

struct App<const SECOND: bool> {
    core: Core,
    flags: Flags,
    ready: bool,
    close_notified: bool,
}

#[derive(Clone, Debug)]
enum Message {
    Opened,
    Click(u64),
    TextEdited(u64, String),
    CheckedEdited(u64, bool),
    SliderEdited(u64, f32),
    Ingress,
    Close,
}

fn ingress(id: &u64) -> impl stream::Stream<Item = Message> + use<> {
    let id = *id;
    stream::poll_fn(move |context| {
        INGRESS.register(context.waker());
        let mut sessions = sessions();
        let Ok(session) = sessions.get(id) else {
            return Poll::Ready(None);
        };
        if !matches!(session.phase, Phase::Running | Phase::Stopping) {
            return Poll::Ready(None);
        }
        if session.scheduled
            || (session.phase == Phase::Running && !session.wake && session.queue.is_empty())
        {
            return Poll::Pending;
        }
        session.scheduled = true;
        Poll::Ready(Some(Message::Ingress))
    })
}

impl<const SECOND: bool> App<SECOND> {
    fn fail(&self, status: i32) -> Task<Message> {
        self.flags.result.store(status, Ordering::Relaxed);
        cosmic_request_stop(self.flags.id);
        iced::exit()
    }

    fn emit(&self, record: Record) -> Result<(), i32> {
        send(&self.flags.events, record)
    }

    fn drain(&mut self) -> Result<Task<Message>, i32> {
        let (batch, wake) = {
            let mut sessions = sessions();
            let session = sessions.get(self.flags.id)?;
            if session.phase == Phase::Stopping {
                return Ok(iced::exit());
            }
            session.scheduled = false;
            let batch = session.queue.pop_front();
            if let Some(bytes) = &batch {
                session.queued_bytes -= bytes.len();
            }
            (batch, std::mem::take(&mut session.wake))
        };
        INGRESS.wake();
        let mut tasks = Vec::new();
        if let Some(bytes) = batch {
            let previous_size = window_size(&self.flags.tree);
            let previous_title = window_title(&self.flags.tree).to_owned();
            match apply(&mut self.flags.tree, &bytes) {
                Ok(batch_sequence) => {
                    self.flags.events.lock().map_err(|_| INTERNAL)?.revision =
                        self.flags.tree.revision;
                    self.emit(Record::Ack { batch_sequence })?;
                }
                Err(message) => {
                    self.emit(reject(&bytes, message))?;
                    return Err(PROTOCOL);
                }
            }
            let new_size = window_size(&self.flags.tree);
            if new_size != previous_size {
                tasks.push(iced::window::resize(WINDOW, new_size));
            }
            let title = window_title(&self.flags.tree);
            if title != previous_title {
                tasks.push(self.set_window_title(title.to_owned(), WINDOW));
            }
        }
        if wake {
            self.emit(Record::Wake)?;
        }
        Ok(Task::batch(tasks))
    }
}

impl<const SECOND: bool> Application for App<SECOND> {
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
        let window_title = window_title(&flags.tree).to_owned();
        let mut app = Self {
            core,
            flags,
            ready: false,
            close_notified: false,
        };
        let task = app.set_window_title(window_title, WINDOW);
        (app, task)
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch([
            iced::window::open_events().map(|_| Message::Opened),
            iced::Subscription::run_with(self.flags.id, ingress),
        ])
    }

    fn on_app_exit(&mut self) -> Option<Message> {
        Some(Message::Close)
    }
    fn on_close_requested(&self, _: iced::window::Id) -> Option<Message> {
        Some(Message::Close)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let result =
            match message {
                Message::Opened if !self.ready => {
                    self.ready = true;
                    self.emit(Record::Ack { batch_sequence: 1 })
                        .and_then(|()| self.emit(Record::Ready))
                        .and_then(|()| self.drain())
                }
                Message::Ingress if self.ready => self.drain(),
                Message::Ingress => {
                    // Keep early external work queued until the initial ACK and Ready.
                    Ok(Task::none())
                }
                Message::Click(widget_id)
                    if self.ready
                        && self.flags.tree.node(widget_id).is_some_and(|node| {
                            node.kind == WidgetKind::Button && node.enabled()
                        }) =>
                {
                    self.emit(Record::Click { widget_id })
                        .map(|()| Task::none())
                }
                Message::TextEdited(widget_id, text)
                    if self.ready
                        && !self.close_notified
                        && self.flags.tree.edit_text(widget_id, &text) =>
                {
                    self.emit(Record::TextChanged { widget_id, text })
                        .map(|()| Task::none())
                }
                Message::CheckedEdited(widget_id, is_checked)
                    if self.ready
                        && !self.close_notified
                        && self.flags.tree.edit_checked(widget_id, is_checked) =>
                {
                    self.emit(Record::CheckedChanged {
                        widget_id,
                        is_checked,
                    })
                    .map(|()| Task::none())
                }
                Message::SliderEdited(widget_id, value)
                    if self.ready
                        && !self.close_notified
                        && self.flags.tree.edit_slider(widget_id, value) =>
                {
                    self.emit(Record::SliderChanged { widget_id, value })
                        .map(|()| Task::none())
                }
                Message::Close if !self.close_notified => {
                    self.close_notified = true;
                    cosmic_request_stop(self.flags.id);
                    self.emit(Record::CloseRequested).map(|()| iced::exit())
                }
                _ => Ok(Task::none()),
            };
        result.unwrap_or_else(|status| self.fail(status))
    }

    fn view(&self) -> Element<'_, Message> {
        render(&self.flags.tree, self.flags.tree.root.unwrap())
    }
}

fn window_title(tree: &Tree) -> &str {
    tree.root
        .and_then(|id| tree.node(id))
        .map_or("", |node| node.text(Property::Title))
}

fn window_size(tree: &Tree) -> iced::Size {
    let root = tree.root.and_then(|id| tree.node(id)).unwrap();
    iced::Size::new(
        root.number(Property::Width).unwrap_or(1024.0),
        root.number(Property::Height).unwrap_or(768.0),
    )
}

fn render(tree: &Tree, id: u64) -> Element<'_, Message> {
    let node = tree.node(id).unwrap();
    match node.kind {
        WidgetKind::Window => render(tree, node.children[0]),
        WidgetKind::StackPanel => {
            let children = node.children.iter().map(|&id| {
                let child = render(tree, id);
                if tree.node(id).is_some_and(|child| {
                    matches!(
                        child.kind,
                        WidgetKind::TextBox | WidgetKind::ScrollView | WidgetKind::Slider
                    )
                }) {
                    // An anonymous slot lets Iced reconcile stateful children by name on moves.
                    widget::column([child]).into()
                } else {
                    child
                }
            });
            let spacing = node.number(Property::Spacing).unwrap_or_default();
            let padding = node.number(Property::Padding).unwrap_or_default();
            if node.horizontal() {
                widget::row(children)
                    .padding(padding)
                    .spacing(spacing)
                    .into()
            } else {
                widget::column(children)
                    .padding(padding)
                    .spacing(spacing)
                    .into()
            }
        }
        WidgetKind::TextBlock => {
            let mut text = widget::text(node.text(Property::Text));
            if let Some(size) = node.number(Property::FontSize) {
                text = text.size(size);
            }
            text.into()
        }
        WidgetKind::TextBox => widget::text_input(
            node.text(Property::Placeholder),
            node.text(Property::InitialText),
        )
        .id(iced::widget::Id::new(format!("cosmic-net-textbox-{id}")))
        .on_input(move |text| Message::TextEdited(id, text))
        .into(),
        WidgetKind::CheckBox => widget::checkbox(node.checked())
            .label(node.text(Property::Text))
            .on_toggle(move |value| Message::CheckedEdited(id, value))
            .into(),
        WidgetKind::Toggler => widget::toggler(node.checked())
            .label(node.text(Property::Text).to_owned())
            .on_toggle(move |value| Message::CheckedEdited(id, value))
            .into(),
        WidgetKind::ScrollView => {
            let content = node
                .children
                .first()
                .map_or_else(|| widget::column([]).into(), |&child| render(tree, child));
            let height = node
                .number(Property::Height)
                .map_or(iced::Length::Fill, iced::Length::Fixed);
            widget::scrollable(content)
                .id(iced::widget::Id::new(format!("cosmic-net-scroll-{id}")))
                .height(height)
                .into()
        }
        WidgetKind::Slider => {
            let value = node.number(Property::SliderValue).unwrap_or_default();
            let mut slider = widget::slider(0.0..=1.0, value, move |value| {
                Message::SliderEdited(id, value)
            })
            .step(0.01_f32);
            iced::advanced::Widget::<Message, cosmic::Theme, cosmic::Renderer>::set_id(
                &mut slider,
                iced::widget::Id::new(format!("cosmic-net-slider-{id}")),
            );
            if let Some(width) = node.number(Property::Width) {
                slider = slider.width(width);
            }
            slider.into()
        }
        WidgetKind::ProgressBar => {
            let progress = node.number(Property::Progress).unwrap_or_default();
            let mut bar = widget::progress_bar::determinate_linear(progress);
            if let Some(width) = node.number(Property::Width) {
                bar = bar.width(width);
            }
            if let Some(height) = node.number(Property::Height) {
                bar = bar.girth(height);
            }
            bar.into()
        }
        WidgetKind::Icon => {
            let name = node.text(Property::IconName);
            if name.is_empty() {
                return widget::space()
                    .width(node.number(Property::Width).unwrap_or(16.0))
                    .height(node.number(Property::Height).unwrap_or(16.0))
                    .into();
            }
            let mut icon = widget::icon::from_name(name).icon();
            if let Some(width) = node.number(Property::Width) {
                icon = icon.width(iced::Length::Fixed(width));
            }
            if let Some(height) = node.number(Property::Height) {
                icon = icon.height(iced::Length::Fixed(height));
            }
            icon.into()
        }
        WidgetKind::Image => {
            let width = node.number(Property::Width);
            let height = node.number(Property::Height);
            let source = node.text(Property::ImageSource);
            if source.is_empty() {
                return widget::space()
                    .width(width.unwrap_or_default())
                    .height(height.unwrap_or_default())
                    .into();
            }
            let mut image = widget::image(widget::image::Handle::from_path(source));
            if let Some(width) = width {
                image = image.width(width);
            }
            if let Some(height) = height {
                image = image.height(height);
            }
            image.into()
        }
        WidgetKind::Button => {
            let button = widget::button::standard(node.text(Property::Text));
            if node.enabled() {
                button.on_press(Message::Click(id)).into()
            } else {
                button.into()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn event(_: *mut c_void, _: *const u8, _: usize) -> i32 {
        CALLBACK
    }

    fn submit(id: u64, bytes: &[u8]) -> i32 {
        // SAFETY: slice keeps the buffer readable through the invocation.
        unsafe { cosmic_submit(id, bytes.as_ptr(), bytes.len()) }
    }

    fn batch() -> Vec<u8> {
        cosmic_protocol::encode(&Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records: vec![Record::SetRoot { id: 1 }],
        })
        .unwrap()
    }

    #[test]
    fn textbox_keeps_ime_and_selection_after_stack_panel_move() {
        use cosmic_protocol::Value;
        use iced::core::widget::operation::{focusable, text_input};
        use iced::core::{Event, clipboard, input_method, mouse};
        use iced::runtime::{UserInterface, user_interface::Cache};

        for orientation in [0, 1] {
            let mut tree = Tree::default();
            tree.apply(Frame {
                kind: FrameKind::Batch,
                sequence: 1,
                revision: 0,
                records: vec![
                    Record::Create {
                        id: 1,
                        widget: WidgetKind::Window,
                    },
                    Record::Create {
                        id: 2,
                        widget: WidgetKind::StackPanel,
                    },
                    Record::Create {
                        id: 3,
                        widget: WidgetKind::TextBox,
                    },
                    Record::Create {
                        id: 4,
                        widget: WidgetKind::TextBox,
                    },
                    Record::Set {
                        id: 2,
                        property: Property::Orientation,
                        value: Value::Enum16(orientation),
                    },
                    Record::Set {
                        id: 3,
                        property: Property::InitialText,
                        value: Value::String("Olá".into()),
                    },
                    Record::Insert {
                        parent: 1,
                        child: 2,
                        index: 0,
                    },
                    Record::Insert {
                        parent: 2,
                        child: 3,
                        index: 0,
                    },
                    Record::Insert {
                        parent: 2,
                        child: 4,
                        index: 1,
                    },
                    Record::SetRoot { id: 1 },
                ],
            })
            .unwrap();

            let size = iced::Size::new(500.0, 300.0);
            let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
            let mut ui = UserInterface::build(render(&tree, 1), size, Cache::new(), &mut renderer);
            let id = iced::widget::Id::new("cosmic-net-textbox-3");
            ui.operate(&renderer, &mut focusable::focus(id.clone()));
            ui.operate(&renderer, &mut text_input::select_all(id));
            let mut messages = Vec::new();
            ui.update(
                &[Event::InputMethod(input_method::Event::Preedit(
                    "に".into(),
                    None,
                ))],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            assert!(messages.is_empty());

            let cache = ui.into_cache();
            tree.apply(Frame {
                kind: FrameKind::Batch,
                sequence: 2,
                revision: 1,
                records: vec![Record::Move { child: 3, index: 1 }],
            })
            .unwrap();
            let mut ui = UserInterface::build(render(&tree, 1), size, cache, &mut renderer);
            ui.update(
                &[Event::InputMethod(input_method::Event::Commit(
                    "日本".into(),
                ))],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            drop(ui);
            let [Message::TextEdited(widget_id, text)] = messages.as_slice() else {
                panic!("expected exactly one committed edit, got {messages:?}");
            };
            assert_eq!((*widget_id, text.as_str()), (3, "日本"));
            assert!(tree.edit_text(*widget_id, text));
            assert!(!tree.edit_text(*widget_id, text));
            assert!(!tree.edit_text(*widget_id, &"a".repeat(cosmic_protocol::MAX_STRING_LEN + 1)));
            assert!(!tree.edit_text(999, text));
            assert_eq!(tree.revision, 2);
            assert!(
                tree.apply(Frame {
                    kind: FrameKind::Batch,
                    sequence: 3,
                    revision: 2,
                    records: vec![Record::Set {
                        id: 3,
                        property: Property::InitialText,
                        value: Value::String("stale".into()),
                    }],
                })
                .is_err()
            );
            assert_eq!(tree.node(3).unwrap().text(Property::InitialText), "日本");
        }
    }

    #[test]
    fn display_controls_render_and_slider_routes_input_after_a_move() {
        use cosmic_protocol::Value;
        use iced::core::{Event, Point, clipboard, mouse};
        use iced::runtime::{UserInterface, user_interface::Cache};

        let mut tree = Tree::default();
        let mut records = [
            WidgetKind::Window,
            WidgetKind::StackPanel,
            WidgetKind::Slider,
            WidgetKind::ProgressBar,
            WidgetKind::Icon,
            WidgetKind::Image,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, widget)| Record::Create {
            id: index as u64 + 1,
            widget,
        })
        .collect::<Vec<_>>();
        for (parent, child, index) in [(1, 2, 0), (2, 3, 0), (2, 4, 1), (2, 5, 2), (2, 6, 3)] {
            records.push(Record::Insert {
                parent,
                child,
                index,
            });
        }
        for (id, property, value) in [
            (3, Property::Width, Value::Float32(100.0)),
            (4, Property::Progress, Value::Float32(0.5)),
            (4, Property::Width, Value::Float32(100.0)),
            (4, Property::Height, Value::Float32(8.0)),
            (
                5,
                Property::IconName,
                Value::String("folder-symbolic".into()),
            ),
            (5, Property::Height, Value::Float32(24.0)),
            (
                6,
                Property::ImageSource,
                Value::String("missing-image.png".into()),
            ),
        ] {
            records.push(Record::Set {
                id,
                property,
                value,
            });
        }
        records.push(Record::SetRoot { id: 1 });
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records,
        })
        .unwrap();

        let size = iced::Size::new(500.0, 300.0);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(render(&tree, 1), size, Cache::new(), &mut renderer);
        let mut messages = Vec::new();
        ui.update(
            &[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(Point::new(25.0, 5.0)),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        let cache = ui.into_cache();
        let [Message::SliderEdited(3, first)] = messages.as_slice() else {
            panic!("expected slider input, got {messages:?}");
        };
        assert!((0.0..0.5).contains(first));
        assert!(tree.edit_slider(3, *first));
        assert!(!tree.edit_slider(3, *first));
        assert!(!tree.edit_slider(3, f32::NAN));
        assert!(!tree.edit_slider(4, *first));
        messages.clear();

        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Move { child: 3, index: 1 }],
        })
        .unwrap();
        let mut ui = UserInterface::build(render(&tree, 1), size, cache, &mut renderer);
        let position = Point::new(75.0, 13.0);
        ui.update(
            &[Event::Mouse(mouse::Event::CursorMoved { position })],
            mouse::Cursor::Available(position),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        let [Message::SliderEdited(3, value)] = messages.as_slice() else {
            panic!("expected the drag to survive the move, got {messages:?}");
        };
        assert!((0.5..1.0).contains(value));
    }

    #[test]
    fn pilot_renderer_routes_toggles_and_retains_native_scroll_position() {
        use cosmic_protocol::Value;
        use iced::core::widget::operation::scrollable::{AbsoluteOffset, Scrollable, scroll_to};
        use iced::core::{Event, Rectangle, Vector, clipboard, mouse, widget::Operation};
        use iced::runtime::{UserInterface, user_interface::Cache};

        #[derive(Default)]
        struct ScrollPosition(Option<f32>);

        impl Operation for ScrollPosition {
            fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
                visit(self);
            }

            fn scrollable(
                &mut self,
                id: Option<&iced::widget::Id>,
                _: Rectangle,
                _: Rectangle,
                translation: Vector,
                _: &mut dyn Scrollable,
            ) {
                if id == Some(&iced::widget::Id::new("cosmic-net-scroll-3")) {
                    self.0 = Some(translation.y);
                }
            }
        }

        let mut tree = Tree::default();
        let mut records = [
            WidgetKind::Window,
            WidgetKind::StackPanel,
            WidgetKind::ScrollView,
            WidgetKind::StackPanel,
            WidgetKind::CheckBox,
            WidgetKind::Toggler,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, widget)| Record::Create {
            id: index as u64 + 1,
            widget,
        })
        .collect::<Vec<_>>();

        for (parent, child, index) in [(1, 2, 0), (2, 3, 0), (3, 4, 0), (4, 5, 0), (4, 6, 1)] {
            records.push(Record::Insert {
                parent,
                child,
                index,
            });
        }
        records.push(Record::Set {
            id: 3,
            property: Property::Height,
            value: Value::Float32(100.0),
        });
        for id in 7..12 {
            records.extend([
                Record::Create {
                    id,
                    widget: WidgetKind::TextBlock,
                },
                Record::Set {
                    id,
                    property: Property::Text,
                    value: Value::String("Row".into()),
                },
                Record::Set {
                    id,
                    property: Property::FontSize,
                    value: Value::Float32(60.0),
                },
                Record::Insert {
                    parent: 4,
                    child: id,
                    index: id as u32 - 5,
                },
            ]);
        }
        records.push(Record::SetRoot { id: 1 });
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records,
        })
        .unwrap();

        let size = iced::Size::new(200.0, 120.0);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(render(&tree, 1), size, Cache::new(), &mut renderer);
        let pointer = mouse::Cursor::Available(iced::Point::new(5.0, 5.0));
        let click = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        let mut messages = Vec::new();
        ui.update(
            &click,
            pointer,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(matches!(
            messages.as_slice(),
            [Message::CheckedEdited(5, true)]
        ));
        ui.operate(
            &renderer,
            &mut scroll_to(
                iced::widget::Id::new("cosmic-net-scroll-3"),
                AbsoluteOffset {
                    x: None,
                    y: Some(48.0),
                },
            ),
        );
        let mut before = ScrollPosition::default();
        ui.operate(&renderer, &mut before);
        assert_eq!(before.0, Some(48.0));

        let cache = ui.into_cache();
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Move {
                child: 11,
                index: 2,
            }],
        })
        .unwrap();
        let mut ui = UserInterface::build(render(&tree, 1), size, cache, &mut renderer);
        let mut after = ScrollPosition::default();
        ui.operate(&renderer, &mut after);
        assert_eq!(after.0, before.0);
    }

    #[test]
    fn abi_queue_owns_input_and_enforces_lifecycle_and_backpressure() {
        let mut id = 0;
        // SAFETY: fixture ID and output are valid; no loop uses the context.
        let created = unsafe {
            cosmic_create(
                HELLO_ID.as_ptr(),
                HELLO_ID.len(),
                Some(event),
                std::ptr::null_mut(),
                &mut id,
            )
        };
        assert_eq!(created, OK);
        assert_eq!(cosmic_wake(id), STATE);
        assert_eq!(submit(id, b"invalid"), PROTOCOL);
        let original = batch();
        let mut source = original.clone();
        source[6] = 1;
        assert_eq!(submit(id, &source), VERSION);
        source[6..8].copy_from_slice(&VERSION_BYTES[2..]);
        assert_eq!(submit(id, &source), OK);
        assert_eq!(submit(id, &source), STATE);
        source.fill(0);
        {
            let mut sessions = sessions();
            let session = sessions.get(id).unwrap();
            assert_eq!(session.queue.front(), Some(&original));
            session.phase = Phase::Running;
        }
        assert_eq!(cosmic_destroy(id), STATE);
        for _ in 1..QUEUE_FRAMES {
            assert_eq!(submit(id, &original), OK);
        }
        assert_eq!(submit(id, &original), QUEUE_FULL);
        assert_eq!(cosmic_wake(id), OK);
        assert_eq!(cosmic_wake(id), OK);
        assert_eq!(cosmic_request_stop(id), OK);
        assert_eq!(cosmic_request_stop(id), OK);
        assert_eq!(submit(id, &original), STATE);
        assert_eq!(cosmic_wake(id), STATE);
        sessions().get(id).unwrap().phase = Phase::Stopped;
        assert_eq!(cosmic_destroy(id), OK);
        assert_eq!(cosmic_destroy(id), STATE);
    }
}
