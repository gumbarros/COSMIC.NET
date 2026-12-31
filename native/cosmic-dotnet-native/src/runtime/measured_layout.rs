use super::{
    App, AtomicWaker, Element, Message, Ordering, Poll, Record, Tree, iced, render, stream, widget,
};
use crate::model::Node;
use cosmic_protocol::{Property, RectangleBounds};
use std::sync::atomic::AtomicBool;

static DIRTY: AtomicBool = AtomicBool::new(false);
static WAKE: AtomicWaker = AtomicWaker::new();
const RECTANGLE_REPORT_LIMIT: usize = 64;

pub(super) fn notify_rectangles() {
    if !DIRTY.swap(true, Ordering::AcqRel) {
        WAKE.wake();
    }
}

pub(super) fn rectangle_reports() -> impl stream::Stream<Item = Message> {
    stream::poll_fn(|context| {
        WAKE.register(context.waker());
        if DIRTY.swap(false, Ordering::AcqRel) {
            Poll::Ready(Some(Message::RectanglesReady))
        } else {
            Poll::Pending
        }
    })
}

impl<const SECOND: bool> App<SECOND> {
    pub(super) fn publish_rectangles(&mut self) -> Result<(), i32> {
        let reports = self
            .flags
            .tree
            .collect_rectangles(self.last_rectangle_report, RECTANGLE_REPORT_LIMIT);
        if reports.len() == RECTANGLE_REPORT_LIMIT {
            notify_rectangles();
        }
        for (widget_id, bounds) in reports {
            self.last_rectangle_report = widget_id;
            self.emit(Record::RectangleChanged { widget_id, bounds })?;
        }
        Ok(())
    }
}

pub(super) fn rectangle<'a>(tree: &'a Tree, node: &'a Node) -> Element<'a, Message> {
    let content: Element<'_, Message> = node
        .children
        .first()
        .map_or_else(|| widget::space().into(), |&id| render(tree, id));
    let mut tracker = widget::rectangle_tracker::rectangle_tracking_container_with_report(
        content,
        (),
        |(), bounds| {
            let bounds = RectangleBounds {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: bounds.height,
            };
            if node.report_bounds(bounds) {
                notify_rectangles();
            }
        },
    )
    .padding(node.number(Property::Padding).unwrap_or(0.0));
    if let Some(width) = node.number(Property::Width) {
        tracker = tracker.width(iced::Length::Fixed(width));
    }
    if let Some(height) = node.number(Property::Height) {
        tracker = tracker.height(iced::Length::Fixed(height));
    }
    tracker.into()
}

pub(super) fn panes<'a>(tree: &'a Tree, id: u64, node: &'a Node) -> Element<'a, Message> {
    let state = node
        .pane_state()
        .expect("PaneGrid node must have a native layout");
    let mut grid = widget::pane_grid(state, move |_, &slot, _| {
        widget::pane_grid::Content::new(render(tree, node.children[slot]))
    })
    .min_size(0)
    .on_resize(6, move |event| Message::PaneResized(id, event.ratio));
    if let Some(width) = node.number(Property::Width) {
        grid = grid.width(iced::Length::Fixed(width));
    }
    if let Some(height) = node.number(Property::Height) {
        grid = grid.height(iced::Length::Fixed(height));
    }
    grid.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Value, WidgetKind};
    use iced::core::{Event, Point, Size, clipboard, mouse, renderer};
    use iced::runtime::{UserInterface, user_interface::Cache};

    fn apply(tree: &mut Tree, records: Vec<Record>) -> Result<(), &'static str> {
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: tree.revision + 1,
            revision: tree.revision,
            records,
        })
    }

    #[test]
    fn native_panes_resize_and_keep_the_last_committed_layout_after_a_reject() {
        let mut tree = Tree::default();
        apply(
            &mut tree,
            vec![
                Record::Create {
                    id: 1,
                    widget: WidgetKind::Window,
                },
                Record::Create {
                    id: 2,
                    widget: WidgetKind::PaneGrid,
                },
                Record::Create {
                    id: 3,
                    widget: WidgetKind::Space,
                },
                Record::Create {
                    id: 4,
                    widget: WidgetKind::Space,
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
        )
        .unwrap();
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut messages = Vec::new();
        {
            let mut ui = UserInterface::build(
                render(&tree, 1),
                Size::new(200.0, 100.0),
                Cache::new(),
                &mut renderer,
            );
            let middle = Point::new(100.0, 50.0);
            let target = Point::new(150.0, 50.0);
            for (event, cursor) in [
                (mouse::Event::ButtonPressed(mouse::Button::Left), middle),
                (mouse::Event::CursorMoved { position: target }, target),
            ] {
                ui.update(
                    &[Event::Mouse(event)],
                    mouse::Cursor::Available(cursor),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
            }
        }
        let [Message::PaneResized(2, ratio)] = messages.as_slice() else {
            panic!("expected a native divider resize, got {messages:?}");
        };
        assert_eq!(*ratio, 0.75);
        assert!(tree.resize_panes(2, *ratio));
        assert!(!tree.resize_panes(2, *ratio));
        assert!(!tree.resize_panes(2, f32::NAN));
        let reject = apply(
            &mut tree,
            vec![
                Record::Set {
                    id: 2,
                    property: Property::PaneRatio,
                    value: Value::Float32(0.2),
                },
                Record::DeleteSubtree { id: 4 },
            ],
        );
        assert_eq!(reject, Err("PaneGrid requires exactly two panes"));
        assert_eq!(
            tree.node(2).unwrap().number(Property::PaneRatio),
            Some(0.75)
        );
    }

    #[test]
    fn native_rectangle_reports_after_draw_and_coalesces_unchanged_bounds() {
        let mut tree = Tree::default();
        apply(
            &mut tree,
            vec![
                Record::Create {
                    id: 1,
                    widget: WidgetKind::Window,
                },
                Record::Create {
                    id: 2,
                    widget: WidgetKind::RectangleTrackingContainer,
                },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
                Record::SetRoot { id: 1 },
                Record::Set {
                    id: 2,
                    property: Property::Width,
                    value: Value::Float32(60.0),
                },
                Record::Set {
                    id: 2,
                    property: Property::Height,
                    value: Value::Float32(40.0),
                },
            ],
        )
        .unwrap();
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(
            render(&tree, 1),
            Size::new(200.0, 100.0),
            Cache::new(),
            &mut renderer,
        );
        assert!(
            tree.collect_rectangles(0, RECTANGLE_REPORT_LIMIT)
                .is_empty()
        );
        let theme = cosmic::Theme::default();
        ui.draw(
            &mut renderer,
            &theme,
            &renderer::Style::default(),
            mouse::Cursor::Unavailable,
        );
        assert_eq!(
            tree.collect_rectangles(0, RECTANGLE_REPORT_LIMIT),
            [(
                2,
                RectangleBounds {
                    x: 0.0,
                    y: 0.0,
                    width: 60.0,
                    height: 40.0,
                }
            )]
        );
        ui.draw(
            &mut renderer,
            &theme,
            &renderer::Style::default(),
            mouse::Cursor::Unavailable,
        );
        assert!(
            tree.collect_rectangles(2, RECTANGLE_REPORT_LIMIT)
                .is_empty()
        );
    }
}
