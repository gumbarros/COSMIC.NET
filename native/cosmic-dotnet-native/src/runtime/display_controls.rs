use super::{Element, Message, Tree, iced, widget};
use crate::model::Node;
use cosmic_protocol::{Property, WidgetKind};

mod canvas;

pub(super) fn render<'a>(tree: &'a Tree, id: u64, node: &'a Node) -> Element<'a, Message> {
    match node.kind {
        WidgetKind::Svg => {
            let source = node.text(Property::ImageSource);
            if source.is_empty() {
                return empty_image(node);
            }
            let mut svg = widget::svg(iced::widget::svg::Handle::from_path(source));
            if let Some(width) = node.number(Property::Width) {
                svg = svg.width(width);
            }
            if let Some(height) = node.number(Property::Height) {
                svg = svg.height(height);
            }
            svg.into()
        }
        WidgetKind::CircularProgress => {
            let progress = node.number(Property::Progress).unwrap_or_default();
            let mut circle = widget::progress_bar::determinate_circular(progress);
            if let Some(diameter) = node.number(Property::Width) {
                circle = circle.size(diameter);
            }
            circle.into()
        }
        WidgetKind::ImageViewer => {
            let source = node.text(Property::ImageSource);
            if source.is_empty() {
                return empty_image(node);
            }
            let handle = widget::image::Handle::from_path(source);
            let view_id =
                iced::widget::Id::new(format!("cosmic-net-image-viewer-{id}-{:?}", handle.id()));
            let mut viewer = widget::image::viewer(handle);
            if let Some(width) = node.number(Property::Width) {
                viewer = viewer.width(width);
            }
            if let Some(height) = node.number(Property::Height) {
                viewer = viewer.height(height);
            }
            widget::container(viewer).id(view_id).into()
        }
        WidgetKind::SelectableText => {
            let mut text = widget::selectable_text(node.text(Property::Text));
            if let Some(width) = node.number(Property::Width) {
                text = text.width(width);
            }
            if let Some(height) = node.number(Property::Height) {
                text = text.height(height);
            }
            if let Some(size) = node.number(Property::FontSize) {
                text = text.size(size);
            }
            // SelectableText forwards its ID to its inner Text, which is also
            // a separate tree node when the native context menu is enabled.
            widget::id_container(
                text,
                iced::widget::Id::new(format!("cosmic-net-selectable-text-{id}")),
            )
            .into()
        }
        WidgetKind::Tooltip => {
            let Some(&child) = node.children.first() else {
                return widget::space().into();
            };
            let content = super::render(tree, child);
            let text = node.text(Property::Text);
            if text.is_empty() {
                return content;
            }
            widget::container(widget::tooltip(
                content,
                widget::text(text),
                widget::tooltip::Position::Top,
            ))
            .id(iced::widget::Id::new(format!("cosmic-net-tooltip-{id}")))
            .into()
        }
        WidgetKind::Warning => widget::warning(node.text(Property::Text))
            .on_close(Message::Click(id))
            .into(),
        WidgetKind::Canvas => canvas::render(node),
        _ => unreachable!("only display controls use this renderer"),
    }
}

fn empty_image(node: &Node) -> Element<'_, Message> {
    widget::space()
        .width(node.number(Property::Width).unwrap_or_default())
        .height(node.number(Property::Height).unwrap_or_default())
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Record, Value};
    use iced::core::{Event, clipboard, mouse};
    use iced::runtime::{UserInterface, user_interface::Cache};

    fn tree(
        kind: WidgetKind,
        properties: impl IntoIterator<Item = (Property, Value)>,
        children: Vec<Record>,
    ) -> Tree {
        let mut records = vec![
            Record::Create {
                id: 1,
                widget: WidgetKind::Window,
            },
            Record::Create {
                id: 2,
                widget: kind,
            },
            Record::Insert {
                parent: 1,
                child: 2,
                index: 0,
            },
            Record::SetRoot { id: 1 },
        ];
        records.extend(properties.into_iter().map(|(property, value)| Record::Set {
            id: 2,
            property,
            value,
        }));
        records.extend(children);
        let mut tree = Tree::default();
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records,
        })
        .unwrap();
        tree
    }

    #[test]
    fn display_controls_apply_managed_dimensions_to_native_widgets() {
        use iced::{Length, Size};

        let circle = tree(
            WidgetKind::CircularProgress,
            [
                (Property::Width, Value::Float32(30.0)),
                (Property::Progress, Value::Float32(0.25)),
            ],
            vec![],
        );
        assert_eq!(
            super::super::render(&circle, 1).as_widget().size(),
            Size::new(Length::Fixed(30.0), Length::Fixed(30.0)),
        );

        for (kind, property, content) in [
            (WidgetKind::Svg, Property::ImageSource, "vector.svg"),
            (WidgetKind::ImageViewer, Property::ImageSource, "photo.png"),
            (
                WidgetKind::SelectableText,
                Property::Text,
                "Selectable text",
            ),
        ] {
            let tree = tree(
                kind,
                [
                    (property, Value::String(content.into())),
                    (Property::Width, Value::Float32(60.0)),
                    (Property::Height, Value::Float32(25.0)),
                ],
                vec![],
            );
            let mut element = super::super::render(&tree, 1);
            let mut tree = iced::advanced::widget::Tree::new(element.as_widget());
            let renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
            let limits = iced::advanced::layout::Limits::new(Size::ZERO, Size::new(200.0, 120.0));
            let layout = element
                .as_widget_mut()
                .layout(&mut tree, &renderer, &limits);
            assert_eq!(layout.size(), Size::new(60.0, 25.0), "{kind:?}");
        }
    }

    #[test]
    fn tooltip_preserves_native_button_input() {
        let tree = tree(
            WidgetKind::Tooltip,
            [(Property::Text, Value::String("Save".into()))],
            vec![
                Record::Create {
                    id: 3,
                    widget: WidgetKind::Button,
                },
                Record::Set {
                    id: 3,
                    property: Property::Text,
                    value: Value::String("Save".into()),
                },
                Record::Insert {
                    parent: 2,
                    child: 3,
                    index: 0,
                },
            ],
        );
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(
            super::super::render(&tree, 1),
            iced::Size::new(200.0, 120.0),
            Cache::new(),
            &mut renderer,
        );
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(iced::Point::new(5.0, 5.0)),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(matches!(messages.as_slice(), [Message::Click(3)]));
    }

    #[test]
    fn selectable_text_rebuilds_with_cached_native_context_menu_state() {
        let tree = tree(
            WidgetKind::SelectableText,
            [(Property::Text, Value::String("Selectable text".into()))],
            vec![],
        );
        let make_view = || super::super::render(&tree, 1);
        let bounds = iced::Size::new(200.0, 120.0);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let ui = UserInterface::build(make_view(), bounds, Cache::new(), &mut renderer);
        let _rebuilt = UserInterface::build(make_view(), bounds, ui.into_cache(), &mut renderer);
    }

    #[test]
    fn warning_only_activates_its_native_dismiss_button() {
        let tree = tree(
            WidgetKind::Warning,
            [(Property::Text, Value::String("Low battery".into()))],
            vec![],
        );
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(
            super::super::render(&tree, 1),
            iced::Size::new(240.0, 100.0),
            Cache::new(),
            &mut renderer,
        );
        let click = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        let mut messages = Vec::new();
        ui.update(
            &click,
            mouse::Cursor::Available(iced::Point::new(24.0, 20.0)),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(messages.is_empty());
        ui.update(
            &click,
            mouse::Cursor::Available(iced::Point::new(216.0, 20.0)),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(matches!(messages.as_slice(), [Message::Click(2)]));
    }
}
