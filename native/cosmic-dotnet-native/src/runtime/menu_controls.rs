use super::{Element, Message, Tree, iced, render, widget};
use cosmic_protocol::{MenuItem, MenuItemKind, WidgetKind};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Invoke {
    widget_id: u64,
    generation: u64,
    command_id: u64,
}

impl widget::menu::Action for Invoke {
    type Message = Message;

    fn message(&self) -> Message {
        Message::MenuInvoked(self.widget_id, self.generation, self.command_id)
    }
}

fn entries(
    items: &[MenuItem],
    parent_id: u64,
    widget_id: u64,
    generation: u64,
) -> Vec<widget::menu::Item<Invoke, String>> {
    items
        .iter()
        .filter(|item| item.parent_id == parent_id)
        .map(|item| {
            let action = Invoke {
                widget_id,
                generation,
                command_id: item.id,
            };
            match item.kind {
                MenuItemKind::Command if item.enabled => {
                    widget::menu::Item::Button(item.label.clone(), None, action)
                }
                MenuItemKind::Command => {
                    widget::menu::Item::ButtonDisabled(item.label.clone(), None, action)
                }
                MenuItemKind::Folder => widget::menu::Item::Folder(
                    item.label.clone(),
                    entries(items, item.id, widget_id, generation),
                ),
                MenuItemKind::Separator => widget::menu::Item::Divider,
            }
        })
        .collect()
}

pub(super) fn render_menu(tree: &Tree, id: u64) -> Element<'_, Message> {
    let node = tree.node(id).unwrap();
    let items = node.menu_items();
    let generation = node.menu_generation();
    let keys = HashMap::new();
    let menu: Element<'_, Message> = if node.kind == WidgetKind::ContextMenu {
        let content = node
            .children
            .first()
            .map_or_else(|| widget::space().into(), |&child| render(tree, child));
        let roots = (!items.is_empty())
            .then(|| widget::menu::items(&keys, entries(items, 0, id, generation)));
        widget::context_menu(content, roots).into()
    } else {
        let folders = items
            .iter()
            .filter(|item| item.parent_id == 0)
            .map(|item| (item.label.clone(), entries(items, item.id, id, generation)));
        if node.kind == WidgetKind::ResponsiveMenuBar {
            widget::responsive_menu_bar().into_element_with_measurement(
                node.menu_measurement(),
                Some(iced::window::Id::NONE),
                &keys,
                iced::widget::Id::new(format!("cosmic-net-responsive-menu-{id}")),
                move |action| Message::MenuSurface(id, generation, action),
                folders.collect(),
            )
        } else {
            let roots = folders
                .map(|(label, children)| {
                    let label: Element<'static, Message> = widget::menu::root(label).into();
                    widget::menu::Tree::with_children(label, widget::menu::items(&keys, children))
                })
                .collect();
            widget::menu::bar(roots).into()
        }
    };

    // Close an open overlay on a new definition so it cannot keep obsolete item slots.
    let native_id = iced::widget::Id::new(format!("cosmic-net-menu-{id}-{generation}"));
    widget::id_container(menu, native_id).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Property, Record, Value};
    use iced::core::{
        Clipboard, Event, Layout, Point, Rectangle, Shell, Size, Vector, clipboard, layout, mouse,
    };

    fn menu_tree(kind: WidgetKind) -> Tree {
        let mut tree = Tree::default();
        let context = kind == WidgetKind::ContextMenu;
        let parent_id = if context { 0 } else { 10 };
        let mut items = vec![];
        if !context {
            items.extend([
                MenuItem {
                    id: 30,
                    parent_id: 0,
                    kind: MenuItemKind::Folder,
                    enabled: true,
                    label: "Application menu".into(),
                },
                MenuItem {
                    id: 31,
                    parent_id: 30,
                    kind: MenuItemKind::Separator,
                    enabled: false,
                    label: "".into(),
                },
            ]);
            items.push(MenuItem {
                id: parent_id,
                parent_id: 0,
                kind: MenuItemKind::Folder,
                enabled: true,
                label: "File".into(),
            });
        }
        items.extend(
            [false, true]
                .into_iter()
                .enumerate()
                .map(|(index, enabled)| MenuItem {
                    id: 20 + index as u64,
                    parent_id,
                    kind: MenuItemKind::Command,
                    enabled,
                    label: "Open".into(),
                }),
        );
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
            Record::Set {
                id: 2,
                property: Property::MenuItems,
                value: Value::Menu(items.into()),
            },
        ];
        if context {
            records.extend([
                Record::Create {
                    id: 3,
                    widget: WidgetKind::Space,
                },
                Record::Set {
                    id: 3,
                    property: Property::Width,
                    value: Value::Float32(150.0),
                },
                Record::Set {
                    id: 3,
                    property: Property::Height,
                    value: Value::Float32(130.0),
                },
                Record::Insert {
                    parent: 2,
                    child: 3,
                    index: 0,
                },
            ]);
        }
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records,
        })
        .unwrap();
        tree
    }

    fn click_events(button: mouse::Button) -> [Event; 2] {
        [
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            Event::Mouse(mouse::Event::ButtonReleased(button)),
        ]
    }

    #[test]
    fn native_menu_overlay_invokes_only_enabled_commands() {
        for kind in [
            WidgetKind::MenuBar,
            WidgetKind::ContextMenu,
            WidgetKind::ResponsiveMenuBar,
        ] {
            let tree = menu_tree(kind);
            let generation = tree.node(2).unwrap().menu_generation();
            assert!(tree.can_invoke_menu(2, generation, 21));
            assert!(!tree.can_invoke_menu(2, generation, 20));
            assert!(!tree.can_invoke_menu(2, generation, 10));

            for index in [0, 1] {
                let renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
                let mut view = render(&tree, 1);
                let view = view.as_widget_mut();
                let mut state = iced::advanced::widget::Tree::new(&*view);
                let viewport = Rectangle::with_size(Size::new(500.0, 300.0));
                let base = view.layout(
                    &mut state,
                    &renderer,
                    &layout::Limits::new(Size::ZERO, viewport.size()),
                );
                let mut messages = Vec::new();
                let mut clipboard = clipboard::Null;
                let origin = if kind == WidgetKind::ContextMenu {
                    Point::new(8.0, 8.0)
                } else {
                    let mut bar = Layout::new(&base);
                    while bar.children().count() == 1 {
                        bar = bar.children().next().unwrap();
                    }
                    bar.children()
                        .nth(1)
                        .expect("second menu root")
                        .bounds()
                        .center()
                };
                let button = if kind == WidgetKind::ContextMenu {
                    mouse::Button::Right
                } else {
                    mouse::Button::Left
                };
                for event in click_events(button) {
                    view.update(
                        &mut state,
                        &event,
                        Layout::new(&base),
                        mouse::Cursor::Available(origin),
                        &renderer,
                        &mut clipboard,
                        &mut Shell::new(&mut messages),
                        &viewport,
                    );
                }
                assert!(messages.is_empty());

                let mut overlay = view
                    .overlay(
                        &mut state,
                        Layout::new(&base),
                        &renderer,
                        &viewport,
                        Vector::ZERO,
                    )
                    .expect("click opens the native overlay");
                let layout = overlay.as_overlay_mut().layout(&renderer, viewport.size());
                drive_overlay(
                    &mut overlay,
                    &Event::Mouse(mouse::Event::CursorMoved { position: origin }),
                    &layout,
                    origin,
                    &renderer,
                    &mut clipboard,
                    &mut messages,
                );
                let layout = overlay.as_overlay_mut().layout(&renderer, viewport.size());
                let menu = Layout::new(&layout)
                    .children()
                    .next()
                    .expect("native menu items were laid out");
                let point = menu
                    .children()
                    .nth(index)
                    .expect("native command")
                    .bounds()
                    .center();
                drive_overlay(
                    &mut overlay,
                    &Event::Mouse(mouse::Event::CursorMoved { position: point }),
                    &layout,
                    point,
                    &renderer,
                    &mut clipboard,
                    &mut messages,
                );
                for event in click_events(mouse::Button::Left) {
                    drive_overlay(
                        &mut overlay,
                        &event,
                        &layout,
                        point,
                        &renderer,
                        &mut clipboard,
                        &mut messages,
                    );
                }
                if index == 0 {
                    assert!(messages.is_empty(), "{kind:?} dispatched a disabled item");
                } else {
                    assert!(
                        matches!(messages.as_slice(), [Message::MenuInvoked(2, current, 21)] if *current == generation),
                        "{kind:?}: {messages:?}"
                    );
                }
            }
        }
    }

    fn drive_overlay(
        overlay: &mut iced::core::overlay::Element<'_, Message, cosmic::Theme, cosmic::Renderer>,
        event: &Event,
        layout: &layout::Node,
        point: Point,
        renderer: &cosmic::Renderer,
        clipboard: &mut dyn Clipboard,
        messages: &mut Vec<Message>,
    ) {
        overlay.as_overlay_mut().update(
            event,
            Layout::new(layout),
            mouse::Cursor::Available(point),
            renderer,
            clipboard,
            &mut Shell::new(messages),
        );
    }

    #[test]
    fn menu_bar_rejects_top_level_commands_and_preserves_last_accepted_definition() {
        let mut tree = menu_tree(WidgetKind::MenuBar);
        let initial = tree.node(2).unwrap().menu_generation();
        let failure = tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 2,
                property: Property::MenuItems,
                value: Value::Menu(
                    vec![MenuItem {
                        id: 99,
                        parent_id: 0,
                        kind: MenuItemKind::Command,
                        enabled: true,
                        label: "Invalid root".into(),
                    }]
                    .into(),
                ),
            }],
        });
        assert!(failure.is_err());
        assert_eq!(tree.node(2).unwrap().menu_generation(), initial);
        assert!(tree.can_invoke_menu(2, initial, 21));
    }

    #[test]
    fn responsive_menu_collapses_and_reexpands_from_native_measurements() {
        let mut tree = menu_tree(WidgetKind::ResponsiveMenuBar);
        let renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let generation = tree.node(2).unwrap().menu_generation();
        let measure = |tree: &Tree, width: f32| {
            let mut view = render(tree, 1);
            let view = view.as_widget_mut();
            let mut state = iced::advanced::widget::Tree::new(&*view);
            let viewport = Rectangle::with_size(Size::new(width, 300.0));
            let layout = view.layout(
                &mut state,
                &renderer,
                &layout::Limits::new(Size::ZERO, viewport.size()),
            );
            let mut messages = Vec::new();
            view.update(
                &mut state,
                &Event::Mouse(mouse::Event::CursorLeft),
                Layout::new(&layout),
                mouse::Cursor::Unavailable,
                &renderer,
                &mut clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
            assert!(matches!(
                messages.as_slice(),
                [Message::MenuSurface(2, current, _)] if *current == generation
            ));
            let Message::MenuSurface(
                _,
                _,
                cosmic::surface::Action::ResponsiveMenuBar { limits, size, .. },
            ) = messages.remove(0)
            else {
                panic!("expected native responsive menu measurement");
            };
            (limits, size)
        };
        let (limits, expanded_size) = measure(&tree, 10.0);
        assert!(limits.max().width < expanded_size.width);
        tree.measure_menu(2, generation, limits, expanded_size);

        let (limits, size) = measure(&tree, 500.0);
        assert!(limits.max().width >= expanded_size.width);
        assert_eq!(size, expanded_size);
        tree.measure_menu(2, generation, limits, size);
        assert_eq!(
            tree.node(2).unwrap().menu_measurement(),
            Some((limits, size))
        );

        let mut replacement = tree.node(2).unwrap().menu_items().to_vec();
        replacement[0].label = "Renamed".into();
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 2,
                property: Property::MenuItems,
                value: Value::Menu(replacement.into()),
            }],
        })
        .unwrap();
        tree.measure_menu(2, generation, limits, size);
        assert_eq!(tree.node(2).unwrap().menu_measurement(), None);
        assert!(!tree.can_invoke_menu(2, generation, 21));
    }
}
