use super::{Element, Message, Property, iced, widget};
use crate::model::Node;
use std::collections::HashMap;

pub(super) fn render(node: &Node, id: u64) -> Element<'_, Message> {
    let (selected_id, items) = node.selection();
    let selected = items.iter().position(|item| item.id == selected_id);
    let item_ids: Vec<_> = items.iter().map(|item| item.id).collect();
    let labels: Vec<_> = items.iter().map(|item| item.text.clone()).collect();
    let mut dropdown = widget::dropdown(labels, selected, move |index| {
        Message::SelectionEdited(id, item_ids.get(index).copied().unwrap_or_default())
    })
    .id(iced::widget::Id::new(format!("cosmic-net-dropdown-{id}")))
    .placeholder(node.text(Property::Placeholder));
    if let Some(width) = node.number(Property::Width) {
        dropdown = dropdown.width(iced::Length::Fixed(width));
    }
    widget::id_container(
        dropdown,
        iced::widget::Id::new(format!("cosmic-net-dropdown-{id}")),
    )
    .into()
}

pub(super) fn render_radio_group(node: &Node, id: u64) -> Element<'_, Message> {
    let (selected_id, items) = node.selection();
    let selected = (selected_id != 0).then_some(selected_id);
    let radios = items.iter().map(|item| {
        widget::radio(
            widget::text(&item.text),
            item.id,
            selected,
            move |item_id| Message::SelectionEdited(id, item_id),
        )
        .into()
    });
    let mut column =
        widget::column(radios).spacing(node.number(Property::Spacing).unwrap_or_default());
    if let Some(width) = node.number(Property::Width) {
        column = column.width(iced::Length::Fixed(width));
    }
    column.into()
}

pub(super) fn render_combo_box(node: &Node, id: u64) -> Element<'_, Message> {
    let state = node
        .combo_box_state()
        .expect("ComboBox node has native state");
    let (selected_id, _) = node.selection();
    let selected = state.options().iter().find(|item| item.id == selected_id);
    let mut combo = widget::combo_box(
        state,
        node.text(Property::Placeholder),
        selected,
        move |item| Message::SelectionEdited(id, item.id),
    );
    if let Some(width) = node.number(Property::Width) {
        combo = combo.width(iced::Length::Fixed(width));
    }
    widget::id_container(
        combo,
        iced::widget::Id::new(format!("cosmic-net-combo-{id}")),
    )
    .into()
}

pub(super) fn render_segmented_button(node: &Node, id: u64) -> Element<'_, Message> {
    use widget::segmented_button;

    let model = node
        .segmented_model()
        .expect("SegmentedButton node has a model");
    let on_activate = activate_segment(model, id);
    let native_id = segmented_button::Id::new(format!("cosmic-net-segmented-{id}"));
    let width = node
        .number(Property::Width)
        .map_or(iced::Length::Shrink, iced::Length::Fixed);
    if node.segmented_vertical() {
        segmented_button::vertical(model)
            .id(native_id)
            .width(width)
            .on_activate(on_activate)
            .into()
    } else {
        segmented_button::horizontal(model)
            .id(native_id)
            .width(width)
            .on_activate(on_activate)
            .into()
    }
}

pub(super) fn render_nav_bar(node: &Node, id: u64) -> Element<'_, Message> {
    use widget::segmented_button::Entity;

    let model = node.segmented_model().expect("NavBar node has a model");
    let mut nav_bar = widget::nav_bar(model, std::convert::identity::<Entity>).into_container();
    if let Some(width) = node.number(Property::Width) {
        nav_bar = nav_bar.width(iced::Length::Fixed(width));
    }
    let element: Element<'_, Entity> = nav_bar.into();
    widget::id_container(
        element.map(activate_segment(model, id)),
        iced::widget::Id::new(format!("cosmic-net-nav-bar-{id}")),
    )
    .into()
}

fn activate_segment(
    model: &widget::segmented_button::SingleSelectModel,
    node_id: u64,
) -> impl Fn(widget::segmented_button::Entity) -> Message + 'static + use<> {
    let item_ids: HashMap<_, _> = model
        .iter()
        .filter_map(|entity| model.data::<u64>(entity).map(|&id| (entity, id)))
        .collect();
    move |entity| {
        Message::SelectionEdited(node_id, item_ids.get(&entity).copied().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Frame, FrameKind, Record, Tree, WidgetKind, render};
    use super::*;
    use cosmic_protocol::{SelectionGroup, SelectionItem, Value};
    use iced::core::{Event, Point, clipboard, keyboard, mouse};
    use iced::runtime::{UserInterface, user_interface::Cache};

    fn selection_options(ids: &[u64], selected_id: u64) -> Value {
        Value::Selection {
            selected_id,
            items: ids
                .iter()
                .map(|&id| SelectionItem {
                    id,
                    text: "Same label".into(),
                })
                .collect(),
        }
    }

    fn initial(widget: WidgetKind) -> Tree {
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
                Record::Create { id: 2, widget },
                Record::SetRoot { id: 1 },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
                Record::Set {
                    id: 2,
                    property: Property::Width,
                    value: Value::Float32(150.0),
                },
                Record::Set {
                    id: 2,
                    property: Property::SelectionState,
                    value: selection_options(&[10, 20], 10),
                },
            ],
        })
        .unwrap();
        tree
    }

    #[test]
    fn grouped_dropdown_commits_partition_and_keeps_native_selection_by_id() {
        let mut tree = Tree::default();
        let patch = |sequence, records| Frame {
            kind: FrameKind::Batch,
            sequence,
            revision: sequence - 1,
            records,
        };
        tree.apply(patch(
            1,
            vec![
                Record::Create {
                    id: 1,
                    widget: WidgetKind::Window,
                },
                Record::Create {
                    id: 2,
                    widget: WidgetKind::GroupedDropdown,
                },
                Record::SetRoot { id: 1 },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
            ],
        ))
        .unwrap();
        let options = |ids: &[u64]| Record::Set {
            id: 2,
            property: Property::SelectionState,
            value: selection_options(ids, 10),
        };
        let group = |title: &str| SelectionGroup {
            item_count: 1,
            title: title.into(),
        };
        let groups = Record::Set {
            id: 2,
            property: Property::SelectionGroups,
            value: Value::SelectionGroups(vec![group("A"), group("B")]),
        };
        assert!(tree.apply(patch(2, vec![options(&[10, 20])])).is_err());
        tree.apply(patch(2, vec![groups, options(&[10, 20])]))
            .unwrap();
        let input = click_or_scroll(
            &tree,
            &[
                Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL)),
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
                }),
            ],
            Point::new(10.0, 10.0),
        );
        assert!(
            matches!(input.as_slice(), [Message::SelectionEdited(2, 20)]),
            "{input:?}"
        );
        assert!(tree.edit_selection(2, 20));
        let (model, generation) = tree.node(2).unwrap().grouped_model().unwrap();
        assert_eq!((model.selected, generation), (Some(20), 2));
        tree.apply(patch(3, vec![options(&[20, 10])])).unwrap();
        let (model, generation) = tree.node(2).unwrap().grouped_model().unwrap();
        assert_eq!((model.lists[0].options[0].1, generation), (20, 3));
    }

    fn click_or_scroll(tree: &Tree, events: &[Event], position: Point) -> Vec<Message> {
        let size = iced::Size::new(400.0, 300.0);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(render(tree, 1), size, Cache::new(), &mut renderer);
        let mut messages = Vec::new();
        ui.update(
            events,
            mouse::Cursor::Available(position),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        messages
    }

    #[test]
    fn dropdown_resolves_identical_labels_to_stable_ids() {
        let mut tree = initial(WidgetKind::Dropdown);
        let messages = click_or_scroll(
            &tree,
            &[
                Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL)),
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
                }),
            ],
            Point::new(10.0, 10.0),
        );
        assert!(
            matches!(messages.as_slice(), [Message::SelectionEdited(2, 20)]),
            "{messages:?}"
        );

        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 2,
                property: Property::SelectionState,
                value: selection_options(&[20, 10], 10),
            }],
        })
        .unwrap();
        assert!(tree.edit_selection(2, 20));
        assert_eq!(tree.node(2).unwrap().selection().0, 20);
        assert!(!tree.edit_selection(2, 20));
        assert!(!tree.edit_selection(2, 30));
        assert_eq!(tree.revision, 2);
    }

    #[test]
    fn radio_click_names_the_selected_option() {
        let tree = initial(WidgetKind::RadioGroup);
        let messages = click_or_scroll(
            &tree,
            &[Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left,
            ))],
            Point::new(6.0, 28.0),
        );
        assert!(
            matches!(messages.as_slice(), [Message::SelectionEdited(2, 20)]),
            "{messages:?}"
        );
    }

    #[test]
    fn combo_box_keyboard_selection_keeps_duplicate_labels_distinct() {
        fn press(key: keyboard::key::Named) -> Event {
            let key = keyboard::Key::Named(key);
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat: false,
            })
        }

        let tree = initial(WidgetKind::ComboBox);
        let messages = click_or_scroll(
            &tree,
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                press(keyboard::key::Named::ArrowDown),
                press(keyboard::key::Named::Enter),
            ],
            Point::new(10.0, 10.0),
        );
        assert!(
            matches!(messages.as_slice(), [Message::SelectionEdited(2, 20)]),
            "{messages:?}"
        );
    }

    #[test]
    fn combo_box_reuses_state_until_its_ordered_options_change() {
        let mut tree = initial(WidgetKind::ComboBox);
        let previous_tree = tree.clone();
        let before = previous_tree.node(2).unwrap().combo_box_state().unwrap();
        assert!(tree.edit_selection(2, 20));
        let current = tree.node(2).unwrap().combo_box_state().unwrap();
        assert!(std::ptr::eq(before, current));
        let rejected = tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![
                Record::Set {
                    id: 2,
                    property: Property::SelectionState,
                    value: selection_options(&[20], 20),
                },
                Record::DeleteSubtree { id: 1 },
            ],
        });
        assert!(rejected.is_err());
        assert!(std::ptr::eq(
            before,
            tree.node(2).unwrap().combo_box_state().unwrap()
        ));
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 2,
                property: Property::SelectionState,
                value: selection_options(&[20], 20),
            }],
        })
        .unwrap();
        let current = tree.node(2).unwrap().combo_box_state().unwrap();
        assert!(!std::ptr::eq(before, current));
        assert_eq!(current.options()[0].id, 20);
        assert!(click_or_scroll(&tree, &[], Point::ORIGIN).is_empty());
    }

    #[test]
    fn segmented_button_keeps_native_entities_when_items_move() {
        let mut tree = initial(WidgetKind::SegmentedButton);
        let model = tree.node(2).unwrap().segmented_model().unwrap();
        let initial: Vec<_> = model.iter().collect();
        assert_eq!(model.active(), initial[0]);
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 2,
                property: Property::SelectionState,
                value: selection_options(&[20, 10], 10),
            }],
        })
        .unwrap();
        let model = tree.node(2).unwrap().segmented_model().unwrap();
        assert!(model.iter().eq(initial.iter().copied().rev()));
        assert_eq!(model.active(), initial[0]);

        assert!(tree.edit_selection(2, 20));
        let model = tree.node(2).unwrap().segmented_model().unwrap();
        assert_eq!(model.active(), initial[1]);
        assert!(click_or_scroll(&tree, &[], Point::ORIGIN).is_empty());
    }

    #[test]
    fn nav_bar_routes_pointer_activation_through_the_native_entity() {
        let tree = initial(WidgetKind::NavBar);
        let messages = click_or_scroll(
            &tree,
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            Point::new(25.0, 50.0),
        );
        assert!(
            matches!(messages.as_slice(), [Message::SelectionEdited(2, 20)]),
            "{messages:?}"
        );
    }
}
