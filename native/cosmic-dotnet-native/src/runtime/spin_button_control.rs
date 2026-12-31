use super::{Element, Message, widget};
use crate::model::Node;
use cosmic_protocol::Property;

const STEP: f32 = 0.01;

pub(super) fn render(id: u64, node: &Node) -> Element<'_, Message> {
    let value = node.number(Property::SliderValue).unwrap_or_default();
    let label = format!("{value:.2}");
    let change = move |value: f32| {
        let hundredth = (value * 100.0).round() / 100.0;
        // Normalize arithmetic error around an exact hundredth so the UI can reach both endpoints.
        let value = if (value - hundredth).abs() <= f32::EPSILON {
            hundredth
        } else {
            value
        };
        Message::SliderEdited(id, value)
    };
    if node.horizontal_or(true) {
        widget::spin_button::spin_button(label, "Value", value, STEP, 0.0, 1.0, change).into()
    } else {
        widget::spin_button::vertical(label, "Value", value, STEP, 0.0, 1.0, change).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{Tree, iced};
    use cosmic_protocol::{Frame, FrameKind, Record, Value, WidgetKind};
    use iced::core::{Event, clipboard, mouse};
    use iced::runtime::{UserInterface, user_interface::Cache};

    #[test]
    fn native_spin_buttons_increment_and_disable_input_at_the_bounds() {
        for (orientation, start, expected) in
            [(1, 0.99, Some(1.0)), (0, 0.5, Some(0.51)), (1, 1.0, None)]
        {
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
                        widget: WidgetKind::SpinButton,
                    },
                    Record::Set {
                        id: 2,
                        property: Property::Orientation,
                        value: Value::Enum16(orientation),
                    },
                    Record::Set {
                        id: 2,
                        property: Property::SliderValue,
                        value: Value::Float32(start),
                    },
                    Record::Insert {
                        parent: 1,
                        child: 2,
                        index: 0,
                    },
                    Record::SetRoot { id: 1 },
                ],
            })
            .unwrap();

            let mut view = crate::runtime::render(&tree, 1);
            let mut widget_state = iced::advanced::widget::Tree::new(view.as_widget());
            let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
            let max = iced::Size::new(240.0, 240.0);
            let limits = iced::advanced::layout::Limits::new(iced::Size::ZERO, max);
            let size = view
                .as_widget_mut()
                .layout(&mut widget_state, &renderer, &limits)
                .size();
            let point = if orientation == 1 {
                iced::Point::new(size.width - 10.0, size.height * 0.5)
            } else {
                iced::Point::new(size.width * 0.5, 10.0)
            };
            let mut ui = UserInterface::build(view, max, Cache::new(), &mut renderer);
            let mut messages = Vec::new();
            ui.update(
                &[
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ],
                mouse::Cursor::Available(point),
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            if let Some(value) = expected {
                assert!(
                    matches!(messages.as_slice(), [Message::SliderEdited(2, actual)] if *actual == value)
                );
            } else {
                assert!(messages.is_empty());
            }
        }
    }
}
