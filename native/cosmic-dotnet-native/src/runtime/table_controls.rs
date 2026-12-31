use super::{Element, Message, iced, widget};
use crate::model::Node;
use cosmic_protocol::{Property, WidgetKind};

pub(super) fn render(id: u64, node: &Node) -> Element<'_, Message> {
    let model = node
        .table_model()
        .expect("table node must have a native model");
    let ids = node
        .table_row_ids()
        .expect("table node must have row identities");
    let select =
        move |entity| Message::SelectionEdited(id, ids.get(&entity).copied().unwrap_or_default());
    if node.kind == WidgetKind::CompactTableView {
        widget::compact_table(model)
            .on_item_left_click(select)
            .into()
    } else {
        let mut view = widget::table(model).on_item_left_click(select);
        if let Some(width) = node.number(Property::Width) {
            view = view.width(iced::Length::Fixed(width));
        }
        if let Some(height) = node.number(Property::Height) {
            view = view.height(iced::Length::Fixed(height));
        }
        view.into()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Frame, FrameKind, Record, Tree, render as render_tree};
    use super::*;
    use cosmic_protocol::{TableColumn, TableData, TableRow, TableValue, Value};
    use iced::core::{Event, clipboard, mouse};
    use iced::runtime::{UserInterface, user_interface::Cache};

    fn state(rows: &[u64], selected_id: u64) -> Record {
        Record::Set {
            id: 2,
            property: Property::TableState,
            value: Value::Table(TableValue {
                selected_id,
                data: TableData {
                    columns: vec![TableColumn {
                        id: 1,
                        title: "Name".into(),
                        width: 150.0,
                    }],
                    rows: rows
                        .iter()
                        .map(|&id| TableRow {
                            id,
                            cells: vec!["Same label".into()],
                        })
                        .collect(),
                }
                .into(),
            }),
        }
    }

    fn apply(tree: &mut Tree, records: Vec<Record>) {
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: tree.revision + 1,
            revision: tree.revision,
            records,
        })
        .unwrap();
    }

    #[test]
    fn native_tables_report_the_displayed_row_id_after_reordering() {
        for kind in [WidgetKind::TableView, WidgetKind::CompactTableView] {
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
                        widget: kind,
                    },
                    Record::Insert {
                        parent: 1,
                        child: 2,
                        index: 0,
                    },
                    Record::SetRoot { id: 1 },
                    state(&[10, 20], 10),
                ],
            );
            apply(&mut tree, vec![state(&[20, 10], 10)]);
            let bounds = iced::Size::new(320.0, 240.0);
            let input = {
                let mut native = render_tree(&tree, 1);
                let mut state = iced::advanced::widget::Tree::new(&native);
                let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
                let layout = native.as_widget_mut().layout(
                    &mut state,
                    &renderer,
                    &iced::advanced::layout::Limits::new(iced::Size::ZERO, bounds),
                );
                let row = if kind == WidgetKind::CompactTableView {
                    layout.children()[0].children()[1].bounds()
                } else {
                    layout.children()[2].bounds()
                };
                let mut ui = UserInterface::build(native, bounds, Cache::new(), &mut renderer);
                let mut input = Vec::new();
                ui.update(
                    &[
                        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                    ],
                    mouse::Cursor::Available(row.center()),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut input,
                );
                input
            };
            assert!(
                matches!(input.as_slice(), [Message::SelectionEdited(2, 20)]),
                "{kind:?}: {input:?}"
            );
            assert!(tree.edit_selection(2, 20));
            let model = tree.node(2).unwrap().table_model().unwrap();
            assert_eq!(model.iter().next(), Some(model.active()));
            assert!(!tree.edit_selection(2, 20));
            apply(&mut tree, vec![state(&[10], 0)]);
            assert!(!tree.edit_selection(2, 20));
        }
    }
}
