use cosmic::app::{Core, Settings, Task};
use cosmic::{Application, ApplicationExt, Element, iced, widget};

fn main() -> iced::Result {
    cosmic::app::run::<NativeWindow>(Settings::default().size(iced::Size::new(460.0, 240.0)), ())
}

struct NativeWindow {
    core: Core,
    clicked: bool,
}

#[derive(Clone, Debug)]
enum Message {
    Click,
}

impl Application for NativeWindow {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "org.example.CosmicNetNative";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let mut app = Self {
            core,
            clicked: false,
        };
        let title = app.set_window_title("Cosmic.Net M0 — Rust".into(), iced::window::Id::RESERVED);
        (app, title)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Click => self.clicked = true,
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let label = if self.clicked {
            "Clicked in Rust"
        } else {
            "Hello from Rust"
        };
        widget::column([])
            .padding(24)
            .spacing(12)
            .push(widget::text(label))
            .push(widget::button::standard("Update label").on_press(Message::Click))
            .into()
    }
}
