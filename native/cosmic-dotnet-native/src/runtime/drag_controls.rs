use super::{Message, render};
use crate::model::{Node, Tree};
use cosmic::iced::clipboard::{dnd::DndAction, mime::AsMimeTypes};
use cosmic::{Element, widget};
use cosmic_protocol::{MAX_STRING_LEN, Property};
use std::borrow::Cow;

const TEXT_MIMES: &[&str] = &["text/plain;charset=utf-8", "text/plain", "UTF8_STRING"];

#[derive(Clone)]
struct DragText(String);

impl AsMimeTypes for DragText {
    fn available(&self) -> Cow<'static, [String]> {
        Cow::Owned(TEXT_MIMES.iter().map(|mime| (*mime).into()).collect())
    }

    fn as_bytes(&self, mime: &str) -> Option<Cow<'static, [u8]>> {
        TEXT_MIMES
            .contains(&mime)
            .then(|| Cow::Owned(self.0.as_bytes().to_vec()))
    }
}

fn content<'a>(tree: &'a Tree, node: &Node) -> Element<'a, Message> {
    node.children
        .first()
        .map_or_else(|| widget::space().into(), |&id| render(tree, id))
}

pub(super) fn source<'a>(tree: &'a Tree, id: u64, node: &Node) -> Element<'a, Message> {
    let content = content(tree, node);
    let text = node.text(Property::DragText);
    let widget_id = widget::Id::new(format!("cosmic-net-dnd-source-{id}"));
    let data = DragText(text.to_owned());
    widget::DndSource::with_id(content, widget_id)
        .action(DndAction::Copy)
        .drag_content(move || data.clone())
        .on_start(Some(Message::DragStateChanged(id, 1)))
        .on_cancel(Some(Message::DragStateChanged(id, 2)))
        .on_finish(Some(Message::DragStateChanged(id, 3)))
        .into()
}

pub(super) fn destination<'a>(tree: &'a Tree, node: &Node, id: u64) -> Element<'a, Message> {
    widget::DndDestination::with_id(
        content(tree, node),
        node.drag_destination
            .clone()
            .expect("DndDestination has a native ID"),
        TEXT_MIMES.iter().map(|mime| Cow::Borrowed(*mime)).collect(),
    )
    .action(DndAction::Copy)
    .preferred_action(DndAction::Copy)
    .on_finish(move |mime, bytes, action, _, _| {
        Message::TextDropped(id, accept_text(&mime, bytes, action))
    })
    .into()
}

fn accept_text(mime: &str, bytes: Vec<u8>, action: DndAction) -> Option<String> {
    if action != DndAction::Copy
        || !TEXT_MIMES.contains(&mime)
        || bytes.len() > MAX_STRING_LEN
        || bytes.contains(&0)
    {
        return None;
    }
    String::from_utf8(bytes).ok()
}

pub(super) fn row<'a>(tree: &'a Tree, id: u64, node: &Node) -> Element<'a, Message> {
    let revision = tree.revision;
    let mut row =
        widget::reorderable_flex_row(move |order| Message::ReorderRequested(id, revision, order))
            .padding(node.number(Property::Padding).unwrap_or_default())
            .spacing(node.number(Property::Spacing).unwrap_or_default());
    if let Some(width) = node.number(Property::Width) {
        row = row.width(width);
    }
    if let Some(height) = node.number(Property::Height) {
        row = row.height(height);
    }
    for &child in &node.children {
        row = row.push(child, widget::container(render(tree, child)));
    }
    widget::id_container(row, widget::Id::new(format!("cosmic-net-reorder-row-{id}"))).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic::iced;
    use cosmic::iced::clipboard::dnd::{DndEvent, OfferEvent, SourceEvent};
    use cosmic::iced::core::{Event, clipboard, mouse};
    use cosmic::iced::runtime::{UserInterface, user_interface::Cache};
    use cosmic_protocol::{Frame, FrameKind, Record, Value, WidgetKind};

    #[test]
    fn drop_accepts_only_bounded_utf8_copy_offers() {
        assert_eq!(
            accept_text("text/plain", "α\nβ".as_bytes().to_vec(), DndAction::Copy).as_deref(),
            Some("α\nβ")
        );
        assert!(accept_text("image/png", vec![], DndAction::Copy).is_none());
        assert!(accept_text("text/plain", vec![0], DndAction::Copy).is_none());
        assert!(accept_text("text/plain", vec![0xff], DndAction::Copy).is_none());
        assert!(
            accept_text(
                "text/plain",
                vec![b'a'; MAX_STRING_LEN + 1],
                DndAction::Copy
            )
            .is_none()
        );
        assert!(accept_text("text/plain", vec![], DndAction::Move).is_none());
    }

    #[test]
    fn native_drag_source_and_destination_emit_the_expected_messages() {
        let tree = tree_with(WidgetKind::DndSource, 1);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let bounds = iced::Size::new(230.0, 90.0);
        let start = iced::Point::new(5.0, 5.0);
        let moved = iced::Point::new(25.0, 5.0);
        let mut messages = Vec::new();
        let mut source =
            UserInterface::build(render(&tree, 2), bounds, Cache::new(), &mut renderer);
        source.update(
            &[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(start),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(messages.is_empty());
        source.update(
            &[
                Event::Mouse(mouse::Event::CursorMoved { position: moved }),
                Event::Dnd(DndEvent::Source(SourceEvent::Cancelled)),
            ],
            mouse::Cursor::Available(moved),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(matches!(
            messages.as_slice(),
            [
                Message::DragStateChanged(2, 1),
                Message::DragStateChanged(2, 2)
            ]
        ));

        let tree = tree_with(WidgetKind::DndDestination, 1);
        let id = widget::DndDestination::<Message>::with_id(
            widget::space(),
            tree.node(2).unwrap().drag_destination.clone().unwrap(),
            TEXT_MIMES.iter().map(|mime| Cow::Borrowed(*mime)).collect(),
        )
        .get_drag_id();
        let mut target =
            UserInterface::build(render(&tree, 2), bounds, Cache::new(), &mut renderer);
        messages.clear();
        let offer = |event| Event::Dnd(DndEvent::Offer(Some(id), event));
        target.update(
            &[
                offer(OfferEvent::Motion { x: 6.0, y: 5.0 }),
                offer(OfferEvent::SelectedAction(DndAction::Copy)),
                offer(OfferEvent::Drop),
                offer(OfferEvent::Data {
                    data: b"native".to_vec(),
                    mime_type: "text/plain".into(),
                }),
            ],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(
            matches!(messages.as_slice(), [Message::TextDropped(2, Some(text))] if text == "native")
        );
    }

    #[test]
    fn dragging_a_native_row_item_proposes_child_ids_without_reordering_the_replica() {
        let tree = tree_with(WidgetKind::ReorderableFlexRow, 3);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(
            render(&tree, 2),
            iced::Size::new(300.0, 100.0),
            Cache::new(),
            &mut renderer,
        );
        let start = iced::Point::new(6.0, 6.0);
        let moved = iced::Point::new(145.0, 6.0);
        let mut messages = Vec::new();
        ui.update(
            &[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(start),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        ui.update(
            &[
                Event::Mouse(mouse::Event::CursorMoved { position: moved }),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(moved),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(
            matches!(messages.as_slice(), [Message::ReorderRequested(2, 1, order)] if order == &[4, 5, 3]),
            "messages: {messages:?}"
        );
        assert_eq!(tree.node(2).unwrap().children, [3, 4, 5]);
    }

    fn tree_with(kind: WidgetKind, children: usize) -> Tree {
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
        for index in 0..children {
            let id = index as u64 + 3;
            records.extend([
                Record::Create {
                    id,
                    widget: WidgetKind::Space,
                },
                Record::Set {
                    id,
                    property: Property::Width,
                    value: Value::Float32(50.0),
                },
                Record::Set {
                    id,
                    property: Property::Height,
                    value: Value::Float32(24.0),
                },
                Record::Insert {
                    parent: 2,
                    child: id,
                    index: index as u32,
                },
            ]);
        }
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
}
