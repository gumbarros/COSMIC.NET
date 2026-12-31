use super::{Message, render, render_ordered_child};
use crate::model::{Node, Tree};
use cosmic::{
    Element,
    cosmic_theme::Layer,
    iced::{Length, widget::Id},
    widget,
};
use cosmic_protocol::{Property, WidgetKind};

pub(super) fn render_layout<'a>(tree: &'a Tree, id: u64, node: &'a Node) -> Element<'a, Message> {
    let width = node.number(Property::Width).map(Length::Fixed);
    let height = node.number(Property::Height).map(Length::Fixed);
    let padding = node.number(Property::Padding).unwrap_or_default();

    match node.kind {
        WidgetKind::Space => super::composition_controls::space(node),
        WidgetKind::Rule => {
            let mut rule = if node.horizontal_or(true) {
                widget::divider::horizontal::default()
            } else {
                widget::divider::vertical::default()
            };
            if let Some(width) = width {
                rule = rule.width(width);
            }
            if let Some(height) = height {
                rule = rule.height(height);
            }
            rule.into()
        }
        WidgetKind::Container => {
            let mut container = widget::container(render_content(tree, node)).padding(padding);
            if let Some(width) = width {
                container = container.width(width);
            }
            if let Some(height) = height {
                container = container.height(height);
            }
            container.into()
        }
        WidgetKind::AspectRatio => {
            let ratio = node.number(Property::AspectRatio).unwrap_or(1.0);
            let mut container =
                widget::aspect_ratio::aspect_ratio_container(render_content(tree, node), ratio)
                    .padding(padding);
            if let Some(width) = width {
                container = container.width(width);
            }
            if let Some(height) = height {
                container = container.height(height);
            }
            container.into()
        }
        WidgetKind::WrapPanel => {
            let spacing = node.number(Property::Spacing).unwrap_or_default();
            let children = node
                .children
                .iter()
                .map(|&id| render_ordered_child(tree, id));
            if node.horizontal_or(true) {
                let mut row = widget::row(children).spacing(spacing).padding(padding);
                if let Some(width) = width {
                    row = row.width(width);
                }
                if let Some(height) = height {
                    row = row.height(height);
                }
                row.wrap().into()
            } else {
                let mut column = widget::column(children).spacing(spacing).padding(padding);
                if let Some(width) = width {
                    column = column.width(width);
                }
                if let Some(height) = height {
                    column = column.height(height);
                }
                column.wrap().into()
            }
        }
        WidgetKind::Grid => {
            let columns = usize::from(node.enum16(Property::GridColumns).unwrap_or(1));
            let mut grid = widget::grid::grid().padding(padding.into());
            if let Some(width) = width {
                grid = grid.width(width);
            }
            if let Some(height) = height {
                grid = grid.height(height);
            }
            for (index, &id) in node.children.iter().enumerate() {
                if index != 0 && index % columns == 0 {
                    grid = grid.insert_row();
                }
                grid = grid.push(render_ordered_child(tree, id));
            }
            grid.into()
        }
        WidgetKind::MenuColumn => {
            let children = node
                .children
                .iter()
                .map(|&id| render_ordered_child(tree, id));
            let mut column = widget::menu::menu_column::MenuColumn::with_children(children)
                .padding(padding)
                .spacing(node.number(Property::Spacing).unwrap_or_default());
            if let Some(width) = width {
                column = column.width(width);
            }
            if let Some(height) = height {
                column = column.height(height);
            }
            column.into()
        }
        WidgetKind::FlexRow => {
            let children = node
                .children
                .iter()
                .map(|&id| render_ordered_child(tree, id));
            let mut row = widget::flex_row::flex_row(children.collect()).padding(padding);
            if let Some(width) = width {
                row = row.width(width);
            }
            row.into()
        }
        WidgetKind::LayerContainer => {
            let layer = match node.enum16(Property::ThemeLayer) {
                Some(1) => Layer::Primary,
                Some(2) => Layer::Secondary,
                _ => Layer::Background,
            };
            let mut container = widget::layer_container(render_content(tree, node))
                .padding(padding)
                .layer(layer);
            if let Some(width) = width {
                container = container.width(width);
            }
            if let Some(height) = height {
                container = container.height(height);
            }
            container.into()
        }
        WidgetKind::Responsive => {
            let [compact, wide] = node.children.as_slice() else {
                unreachable!("responsive controls have exactly two children");
            };
            let (compact, wide) = (*compact, *wide);
            let breakpoint = node.number(Property::Breakpoint).unwrap_or(600.0);
            let mut responsive = widget::responsive(move |size| {
                let child = if size.width < breakpoint {
                    compact
                } else {
                    wide
                };
                render_ordered_child(tree, child)
            });
            if let Some(width) = width {
                responsive = responsive.width(width);
            }
            if let Some(height) = height {
                responsive = responsive.height(height);
            }
            responsive.into()
        }
        WidgetKind::Autosize => {
            let width = node.number(Property::MaxWidth).unwrap_or(32768.0);
            let height = node.number(Property::MaxHeight).unwrap_or(32768.0);
            widget::autosize::autosize(
                render_content(tree, node),
                Id::new(format!("cosmic-net-autosize-{id}")),
            )
            .max_width(width)
            .max_height(height)
            .into()
        }
        WidgetKind::Cards => {
            let children = node
                .children
                .iter()
                .map(|&id| render_ordered_child(tree, id));
            let mut cards = widget::cards(
                Id::new(format!("cosmic-net-cards-{id}")),
                children.collect(),
                Message::Click(id),
                Some(move |expanded| Message::CheckedEdited(id, expanded)),
                None::<fn(usize) -> Message>,
                label(node, Property::ShowMoreText, "Show more"),
                label(node, Property::ShowLessText, "Show less"),
                label(node, Property::ClearAllText, "Clear all"),
                None,
                node.checked(),
            );
            if let Some(width) = width {
                cards = cards.width(width);
            }
            cards.into()
        }
        _ => unreachable!("expected a layout control"),
    }
}

fn render_content<'a>(tree: &'a Tree, node: &Node) -> Element<'a, Message> {
    node.children
        .first()
        .map_or_else(|| widget::space().into(), |&id| render(tree, id))
}

fn label<'a>(node: &'a Node, property: Property, default: &'a str) -> &'a str {
    let value = node.text(property);
    if value.is_empty() { default } else { value }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic::iced::{
        Font, Pixels, Point, Size,
        core::{layout, widget::Tree as WidgetTree},
    };
    use cosmic_protocol::{Frame, FrameKind, Record, Value};

    fn apply(tree: &mut Tree, records: Vec<Record>) -> Result<(), &'static str> {
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: tree.revision + 1,
            revision: tree.revision,
            records,
        })
    }

    fn replica(
        widgets: &[WidgetKind],
        children: &[(u64, &[u64])],
        properties: impl IntoIterator<Item = Record>,
    ) -> Tree {
        let mut records = std::iter::once(WidgetKind::Window)
            .chain(widgets.iter().copied())
            .enumerate()
            .map(|(index, widget)| Record::Create {
                id: index as u64 + 1,
                widget,
            })
            .collect::<Vec<_>>();
        records.extend(properties);
        records.extend(children.iter().flat_map(|&(parent, children)| {
            children
                .iter()
                .enumerate()
                .map(move |(index, &child)| Record::Insert {
                    parent,
                    child,
                    index: index as u32,
                })
        }));
        records.push(Record::SetRoot { id: 1 });
        let mut tree = Tree::default();
        apply(&mut tree, records).unwrap();
        tree
    }

    fn set(id: u64, property: Property, value: Value) -> Record {
        Record::Set {
            id,
            property,
            value,
        }
    }

    fn number(id: u64, property: Property, value: f32) -> Record {
        set(id, property, Value::Float32(value))
    }

    fn bounds(id: u64, width: f32, height: f32) -> [Record; 2] {
        [
            number(id, Property::Width, width),
            number(id, Property::Height, height),
        ]
    }

    fn layout(tree: &Tree, max: Size) -> layout::Node {
        let mut element = render(tree, 1);
        let mut widget_tree = WidgetTree::new(&element);
        element.as_widget_mut().layout(
            &mut widget_tree,
            &cosmic::Renderer::new(Font::DEFAULT, Pixels(16.0)),
            &layout::Limits::new(Size::ZERO, max),
        )
    }

    #[test]
    fn wrapping_panel_overflows_on_both_axes() {
        let mut properties = vec![
            number(2, Property::Padding, 2.0),
            number(2, Property::Spacing, 5.0),
        ];
        properties.extend(bounds(3, 30.0, 30.0));
        properties.extend(bounds(4, 30.0, 30.0));
        let mut tree = replica(
            &[WidgetKind::WrapPanel, WidgetKind::Space, WidgetKind::Space],
            &[(1, &[2]), (2, &[3, 4])],
            properties,
        );

        let horizontal = layout(&tree, Size::new(50.0, 100.0));
        assert_eq!(
            horizontal.children()[0].bounds().position(),
            Point::new(2.0, 2.0)
        );
        assert_eq!(
            horizontal.children()[1].bounds().position(),
            Point::new(2.0, 37.0)
        );
        assert_eq!(horizontal.children()[0].size(), Size::new(30.0, 30.0));

        apply(
            &mut tree,
            vec![set(2, Property::Orientation, Value::Enum16(0))],
        )
        .unwrap();
        let vertical = layout(&tree, Size::new(100.0, 50.0));
        assert_eq!(
            vertical.children()[1].bounds().position(),
            Point::new(37.0, 2.0)
        );
    }

    #[test]
    fn content_slots_enforce_arity_and_apply_native_layout_constraints() {
        let mut tree = replica(
            &[
                WidgetKind::AspectRatio,
                WidgetKind::Container,
                WidgetKind::Rule,
            ],
            &[(1, &[2]), (2, &[3]), (3, &[4])],
            [
                number(2, Property::AspectRatio, 2.0),
                number(3, Property::Height, 100.0),
                number(3, Property::Padding, 2.0),
            ],
        );

        let horizontal = layout(&tree, Size::new(100.0, 100.0));
        assert_eq!(horizontal.size(), Size::new(100.0, 50.0));
        assert_eq!(
            horizontal.children()[0].children()[0].size(),
            Size::new(96.0, 1.0)
        );

        apply(
            &mut tree,
            vec![set(4, Property::Orientation, Value::Enum16(0))],
        )
        .unwrap();
        let vertical = layout(&tree, Size::new(100.0, 100.0));
        assert_eq!(
            vertical.children()[0].children()[0].size(),
            Size::new(1.0, 46.0)
        );

        for parent in [2, 3, 4] {
            assert!(
                apply(
                    &mut tree,
                    vec![
                        Record::Create {
                            id: 5,
                            widget: WidgetKind::Space
                        },
                        Record::Insert {
                            parent,
                            child: 5,
                            index: 0
                        },
                    ]
                )
                .is_err()
            );
            assert!(tree.node(5).is_none());
        }
    }

    #[test]
    fn aspect_ratio_preserves_child_widget_state_during_layout() {
        let tree = replica(
            &[WidgetKind::AspectRatio, WidgetKind::TextBox],
            &[(1, &[2]), (2, &[3])],
            [set(3, Property::InitialText, Value::String("seed".into()))],
        );
        let result = layout(&tree, Size::new(100.0, 100.0));
        let child = &result.children()[0];
        assert!(child.size().width > 0.0 && child.size().height > 0.0);
    }

    #[test]
    fn grid_and_flex_row_use_native_layout() {
        let properties = || (3..=5).flat_map(|id| bounds(id, 10.0, 10.0));
        let grid = replica(
            &[
                WidgetKind::Grid,
                WidgetKind::Space,
                WidgetKind::Space,
                WidgetKind::Space,
            ],
            &[(1, &[2]), (2, &[3, 4, 5])],
            properties().chain([set(2, Property::GridColumns, Value::Enum16(2))]),
        );
        let grid = layout(&grid, Size::new(100.0, 100.0));
        assert_eq!(
            grid.children()[1].bounds().position(),
            Point::new(14.0, 0.0)
        );
        assert_eq!(
            grid.children()[2].bounds().position(),
            Point::new(0.0, 14.0)
        );

        let row = replica(
            &[
                WidgetKind::FlexRow,
                WidgetKind::Space,
                WidgetKind::Space,
                WidgetKind::Space,
            ],
            &[(1, &[2]), (2, &[3, 4, 5])],
            properties(),
        );
        let row = layout(&row, Size::new(25.0, 100.0));
        assert_eq!(row.children()[1].bounds().position(), Point::new(14.0, 0.0));
        assert_eq!(row.children()[2].bounds().position(), Point::new(0.0, 14.0));
    }

    #[test]
    fn menu_column_lays_out_ordered_children_with_spacing() {
        let tree = replica(
            &[WidgetKind::MenuColumn, WidgetKind::Space, WidgetKind::Space],
            &[(1, &[2]), (2, &[3, 4])],
            bounds(3, 10.0, 10.0)
                .into_iter()
                .chain(bounds(4, 20.0, 10.0))
                .chain([
                    number(2, Property::Padding, 2.0),
                    number(2, Property::Spacing, 5.0),
                ]),
        );
        let column = layout(&tree, Size::new(100.0, 100.0));
        assert_eq!(column.size(), Size::new(24.0, 29.0));
        assert_eq!(
            column.children()[0].bounds().position(),
            Point::new(2.0, 2.0)
        );
        assert_eq!(
            column.children()[1].bounds().position(),
            Point::new(2.0, 17.0)
        );
    }

    #[test]
    fn responsive_switches_slots_at_the_native_breakpoint() {
        let mut properties = vec![
            number(2, Property::Padding, 2.0),
            set(2, Property::ThemeLayer, Value::Enum16(1)),
            number(3, Property::Breakpoint, 60.0),
            number(4, Property::MaxWidth, 12.0),
            number(4, Property::MaxHeight, 14.0),
        ];
        properties.extend(bounds(5, 30.0, 40.0));
        properties.extend(bounds(6, 20.0, 20.0));
        let mut tree = replica(
            &[
                WidgetKind::LayerContainer,
                WidgetKind::Responsive,
                WidgetKind::Autosize,
                WidgetKind::Space,
                WidgetKind::Space,
            ],
            &[(1, &[2]), (2, &[3]), (3, &[4, 5]), (4, &[6])],
            properties,
        );
        let compact = layout(&tree, Size::new(63.0, 100.0));
        assert_eq!(
            compact.children()[0].children()[0].size(),
            Size::new(12.0, 14.0)
        );
        let wide = layout(&tree, Size::new(64.0, 100.0));
        assert_eq!(
            wide.children()[0].children()[0].size(),
            Size::new(30.0, 40.0)
        );

        assert!(apply(&mut tree, vec![Record::DeleteSubtree { id: 4 }]).is_err());
        assert!(tree.node(4).is_some());
    }

    #[test]
    fn cards_route_expansion_collapse_and_clear_actions() {
        use cosmic::iced::{
            core::{Event, clipboard, mouse},
            runtime::{UserInterface, user_interface::Cache},
        };

        let mut tree = replica(
            &[WidgetKind::Cards, WidgetKind::Space, WidgetKind::Space],
            &[(1, &[2]), (2, &[3, 4])],
            bounds(3, 100.0, 24.0)
                .into_iter()
                .chain(bounds(4, 100.0, 24.0)),
        );
        let click = |tree: &Tree, index: usize| {
            let size = Size::new(400.0, 300.0);
            let position = layout(tree, size).children()[index].bounds().center();
            let mut renderer = cosmic::Renderer::new(Font::DEFAULT, Pixels(16.0));
            let mut ui = UserInterface::build(render(tree, 1), size, Cache::new(), &mut renderer);
            let mut messages = Vec::new();
            ui.update(
                &[
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ],
                mouse::Cursor::Available(position),
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            messages
        };

        assert!(matches!(
            click(&tree, 0).as_slice(),
            [Message::CheckedEdited(2, true)]
        ));
        assert!(tree.edit_checked(2, true));
        assert!(matches!(
            click(&tree, 0).as_slice(),
            [Message::CheckedEdited(2, false)]
        ));
        assert!(matches!(click(&tree, 1).as_slice(), [Message::Click(2)]));
        assert_eq!(tree.node(2).unwrap().children, [3, 4]);
    }
}
