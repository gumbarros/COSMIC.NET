use cosmic::app::{Core, Settings, Task};
use cosmic::iced::widget::Id;
use cosmic::{Application, ApplicationExt, Element, iced, widget};

fn main() -> iced::Result {
    cosmic::app::run::<TextBoxSpike>(Settings::default().size(iced::Size::new(500.0, 300.0)), ())
}

struct Field {
    id: u64,
    value: String,
}

impl Field {
    fn widget_id(&self) -> Id {
        Id::new(format!("textbox-{}", self.id))
    }

    fn view(&self) -> Element<'_, Message> {
        let id = self.id;
        widget::text_input("Digite aqui", self.value.as_str())
            .label(format!("Campo {id}"))
            .id(self.widget_id())
            .on_input(move |value| Message::Edited(id, value))
            .on_submit(move |_| Message::Submitted(id))
            .into()
    }
}

fn fields(slots: [&Field; 2]) -> Element<'_, Message> {
    // Keep the layout slots anonymous so each named input is reconciled on its own.
    widget::column(slots.map(|field| widget::column([field.view()]).into()))
        .spacing(8)
        .into()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Message {
    Edited(u64, String),
    Submitted(u64),
    Swap,
    ReplaceSecond,
    FocusFirst,
    ClearFirst,
}

struct TextBoxSpike {
    core: Core,
    slots: [Field; 2],
    last_id: u64,
    status: String,
}

impl Application for TextBoxSpike {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "org.example.CosmicNetTextBoxSpike";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let mut app = Self {
            core,
            slots: [
                Field {
                    id: 1,
                    value: "Olá".into(),
                },
                Field {
                    id: 2,
                    value: "COSMIC".into(),
                },
            ],
            last_id: 2,
            status: String::from("Digite, cole texto ou confirme com Enter"),
        };
        let title =
            app.set_window_title("Cosmic.Net M2 — TextBox".into(), iced::window::Id::RESERVED);
        (app, title)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Edited(id, value) => {
                if let Some(field) = self.slots.iter_mut().find(|field| field.id == id) {
                    field.value = value;
                    self.status = format!("Edição confirmada no campo {id}");
                }
            }
            Message::Submitted(id) => self.status = format!("Enter no campo {id}"),
            Message::Swap => self.slots.swap(0, 1),
            Message::ReplaceSecond => {
                if let Some(id) = self.last_id.checked_add(1) {
                    self.last_id = id;
                    self.slots[1] = Field {
                        id,
                        value: String::new(),
                    };
                }
            }
            Message::FocusFirst => {
                let id = self.slots[0].widget_id();
                return widget::text_input::focus(id.clone())
                    .chain(widget::text_input::select_all(id));
            }
            Message::ClearFirst => self.slots[0].value.clear(),
        }
        Task::none()
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        use iced::keyboard::{Event, Key, key::Named};

        iced::event::listen_with(|event, _, _| match event {
            iced::Event::Keyboard(Event::KeyPressed {
                key: Key::Named(key),
                repeat: false,
                ..
            }) => match key {
                Named::F6 => Some(Message::Swap),
                Named::F7 => Some(Message::ReplaceSecond),
                Named::F8 => Some(Message::ClearFirst),
                _ => None,
            },
            _ => None,
        })
    }

    fn view(&self) -> Element<'_, Message> {
        widget::column([])
            .padding(16)
            .spacing(12)
            .push(fields(self.slots.each_ref()))
            .push(
                widget::row([])
                    .spacing(8)
                    .push(widget::button::standard("Inverter (F6)").on_press(Message::Swap))
                    .push(
                        widget::button::standard("Trocar segundo (F7)")
                            .on_press(Message::ReplaceSecond),
                    ),
            )
            .push(
                widget::row([])
                    .spacing(8)
                    .push(
                        widget::button::standard("Selecionar primeiro")
                            .on_press(Message::FocusFirst),
                    )
                    .push(
                        widget::button::standard("Limpar primeiro (F8)")
                            .on_press(Message::ClearFirst),
                    ),
            )
            .push(widget::text(self.status.as_str()))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::core::input_method;
    use iced::core::widget::operation::{focusable, text_input};
    use iced::core::{Event, clipboard, mouse};
    use iced::runtime::{
        UserInterface,
        user_interface::{Cache, State},
    };

    #[test]
    fn ime_commit_replaces_selected_range_after_redraw() {
        check_ime_after_rebuild([0, 1], None, "O日本á");
    }

    #[test]
    fn replacing_the_other_field_keeps_selection() {
        check_ime_after_rebuild([0, 2], None, "O日本á");
    }

    #[test]
    fn swapping_fields_does_not_move_focus_to_the_other_id() {
        check_ime_after_rebuild([1, 0], None, "O日本á");
    }

    #[test]
    fn clearing_the_value_keeps_preedit_and_commit_inserts_into_empty_text() {
        check_ime_after_rebuild([0, 1], Some(""), "日本");
    }

    #[test]
    fn replacing_the_value_keeps_selection_offsets_for_the_pending_commit() {
        check_ime_after_rebuild([0, 1], Some("XYZ"), "X日本Z");
    }

    #[test]
    fn clipboard_shortcuts_copy_selection_and_publish_pasted_text() {
        use iced::keyboard::{Event as KeyEvent, Key, Location, Modifiers, key};

        #[derive(Default)]
        struct TestClipboard(String);

        impl iced::core::Clipboard for TestClipboard {
            fn read(&self, _: clipboard::Kind) -> Option<String> {
                Some(self.0.clone())
            }

            fn write(&mut self, _: clipboard::Kind, contents: String) {
                self.0 = contents;
            }
        }

        let shortcut = |character: &str, code| {
            let key = Key::Character(character.into());
            Event::Keyboard(KeyEvent::KeyPressed {
                modified_key: key.clone(),
                key,
                physical_key: key::Physical::Code(code),
                location: Location::Standard,
                modifiers: Modifiers::COMMAND,
                text: None,
                repeat: false,
            })
        };

        let field = Field {
            id: 1,
            value: "Olá".into(),
        };
        let bounds = iced::Size::new(500.0, 300.0);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut clipboard = TestClipboard::default();
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(field.view(), bounds, Cache::new(), &mut renderer);
        ui.operate(&renderer, &mut focusable::focus(field.widget_id()));
        ui.operate(&renderer, &mut text_input::select_all(field.widget_id()));
        ui.update(
            &[shortcut("c", key::Code::KeyC)],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert_eq!(clipboard.0, "Olá");
        assert!(messages.is_empty());

        clipboard.0 = "日本".into();
        ui.update(
            &[shortcut("v", key::Code::KeyV)],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert_eq!(messages, [Message::Edited(1, "日本".into())]);
    }

    fn check_ime_after_rebuild(order: [usize; 2], new_value: Option<&str>, expected: &str) {
        let mut entries = [
            Field {
                id: 1,
                value: "Olá".into(),
            },
            Field {
                id: 2,
                value: "COSMIC".into(),
            },
            Field {
                id: 3,
                value: String::new(),
            },
        ];
        let id = entries[0].widget_id();
        let bounds = iced::Size::new(500.0, 300.0);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut clipboard = clipboard::Null;
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(
            fields([&entries[0], &entries[1]]),
            bounds,
            Cache::new(),
            &mut renderer,
        );
        ui.operate(&renderer, &mut focusable::focus(id.clone()));
        ui.operate(&renderer, &mut text_input::select_range(id, 1, 2));
        ui.update(
            &[Event::InputMethod(input_method::Event::Preedit(
                "に".into(),
                None,
            ))],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(messages.is_empty(), "preedit does not publish an edit");

        let cache = ui.into_cache();
        if let Some(new_value) = new_value {
            entries[0].value = new_value.into();
        }
        let mut ui = UserInterface::build(
            fields(order.map(|index| &entries[index])),
            bounds,
            cache,
            &mut renderer,
        );
        let (state, _) = ui.update(
            &[Event::Window(iced::window::Event::RedrawRequested(
                iced::time::Instant::now(),
            ))],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        let State::Updated {
            input_method:
                input_method::InputMethod::Enabled {
                    preedit: Some(preedit),
                    ..
                },
            ..
        } = state
        else {
            panic!("the focused field lost its preedit during reconciliation");
        };
        assert_eq!(preedit.content, "に");

        ui.update(
            &[Event::InputMethod(input_method::Event::Commit(
                "日本".into(),
            ))],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert_eq!(messages, [Message::Edited(1, expected.into())]);
    }
}
