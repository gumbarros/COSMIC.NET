use super::{App, Element, Message, Property, Task, Tree, WINDOW, iced, render, widget};
use cosmic::ApplicationExt;
use cosmic::cctk::wayland_protocols::xdg::shell::client::xdg_positioner::{Anchor, Gravity};
use cosmic::surface::Action;
use iced::runtime::platform_specific::wayland::popup::{SctkPopupSettings, SctkPositioner};
use iced::window::Id;

#[derive(Clone, Copy)]
pub(super) struct ActiveTooltip {
    owner: u64,
    popup: Id,
    anchor: u64,
}

pub(super) fn tooltip(tree: &Tree, owner: u64) -> Element<'_, Message> {
    let node = tree.node(owner).expect("tooltip must be attached");
    let Some(&child) = node.children.first() else {
        return widget::space().into();
    };
    let anchor = render(tree, child);
    let text = node.text(Property::Text);
    if text.is_empty() {
        return anchor;
    }

    let text = text.to_owned();
    let popup = node
        .tooltip_popup()
        .expect("tooltips have popup identities");
    let label_key = iced::widget::Id::new(format!("cosmic-net-tooltip-label-{popup}"));
    widget::wayland::tooltip::widget::Tooltip::new(
        anchor,
        Some(move |bounds| tooltip_settings(popup, bounds)),
        move || {
            widget::autosize::autosize(
                widget::layer_container(widget::text(text.clone()))
                    .layer(cosmic::cosmic_theme::Layer::Background)
                    .padding(4),
                label_key.clone(),
            )
            .into()
        },
        Message::TooltipLeave(owner, popup),
        move |action| Message::TooltipSurface(owner, popup, action),
    )
    .id(iced::widget::Id::new(format!("cosmic-net-tooltip-{popup}")))
    .into()
}

fn tooltip_settings(id: Id, bounds: iced::Rectangle) -> SctkPopupSettings {
    SctkPopupSettings {
        parent: WINDOW,
        id,
        grab: false,
        input_zone: Some(Vec::new()),
        parent_size: None,
        close_with_children: true,
        positioner: SctkPositioner {
            anchor_rect: iced::Rectangle {
                x: bounds.x.round() as i32,
                y: bounds.y.round() as i32,
                width: (bounds.width.round() as i32).max(1),
                height: (bounds.height.round() as i32).max(1),
            },
            anchor: Anchor::Top,
            gravity: Gravity::Top,
            ..Default::default()
        },
    }
}

pub(super) fn drawer(tree: &Tree) -> widget::ContextDrawer<'_, Message> {
    let Some((id, node)) = tree.context_drawer() else {
        return widget::context_drawer_disabled();
    };
    let content = node
        .children
        .first()
        .map_or_else(|| widget::space().into(), |&child| render(tree, child));
    widget::context_drawer(content, Message::CheckedEdited(id, false))
        .title(node.text(Property::Title))
}

impl<const SECOND: bool> App<SECOND> {
    pub(super) fn sync_context_drawer(&mut self) {
        let open = self
            .flags
            .tree
            .context_drawer()
            .is_some_and(|(_, node)| node.checked());
        if self.core.show_context() != open {
            self.set_show_context(open);
        }
    }

    pub(super) fn show_tooltip(
        &mut self,
        owner: u64,
        popup: Id,
        action: Action<Message>,
    ) -> Task<Message> {
        if !matches!(action, Action::Popup(..)) {
            return Task::none();
        }
        let Some(node) = self.flags.tree.node(owner) else {
            return Task::none();
        };
        let Some(&anchor) = node.children.first() else {
            return Task::none();
        };
        if node.tooltip_popup() != Some(popup)
            || node.text(Property::Text).is_empty()
            || self
                .active_tooltip
                .is_some_and(|active| active.popup == popup)
        {
            return Task::none();
        }
        let destroy = self.destroy_tooltip();
        self.active_tooltip = Some(ActiveTooltip {
            owner,
            popup,
            anchor,
        });
        destroy.chain(cosmic::task::message(cosmic::Action::Surface(action)))
    }

    pub(super) fn leave_tooltip(&mut self, owner: u64, popup: Id) -> Task<Message> {
        if self
            .active_tooltip
            .is_some_and(|active| active.owner == owner && active.popup == popup)
        {
            self.destroy_tooltip()
        } else {
            Task::none()
        }
    }

    pub(super) fn prune_tooltip(&mut self) -> Task<Message> {
        if self.active_tooltip.is_some_and(|active| {
            self.flags.tree.node(active.owner).is_none_or(|node| {
                node.tooltip_popup() != Some(active.popup)
                    || node.children.first() != Some(&active.anchor)
            })
        }) {
            self.destroy_tooltip()
        } else {
            Task::none()
        }
    }

    pub(super) fn note_closed_popup(&mut self, popup: Id) {
        if let Some(active) = self.active_tooltip.filter(|active| active.popup == popup) {
            self.active_tooltip = None;
            self.flags.tree.renew_tooltip_popup(active.owner, popup);
        }
    }

    fn destroy_tooltip(&mut self) -> Task<Message> {
        let Some(active) = self.active_tooltip.take() else {
            return Task::none();
        };
        self.flags
            .tree
            .renew_tooltip_popup(active.owner, active.popup);
        cosmic::task::message(cosmic::Action::Surface(Action::DestroyPopup(active.popup)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Record, Value, WidgetKind};
    use iced::core::{Event, clipboard, mouse};
    use iced::runtime::{UserInterface, user_interface::Cache};

    fn batch(sequence: u64, records: Vec<Record>) -> Frame {
        Frame {
            kind: FrameKind::Batch,
            sequence,
            revision: sequence - 1,
            records,
        }
    }

    #[test]
    fn wayland_tooltip_hover_publishes_native_popup_and_matching_leave() {
        let mut tree = Tree::default();
        tree.apply(batch(
            1,
            vec![
                Record::Create {
                    id: 1,
                    widget: WidgetKind::Window,
                },
                Record::Create {
                    id: 2,
                    widget: WidgetKind::WaylandTooltip,
                },
                Record::Create {
                    id: 3,
                    widget: WidgetKind::Space,
                },
                Record::Set {
                    id: 2,
                    property: Property::Text,
                    value: Value::String("A tooltip".into()),
                },
                Record::Set {
                    id: 3,
                    property: Property::Width,
                    value: Value::Float32(40.0),
                },
                Record::Set {
                    id: 3,
                    property: Property::Height,
                    value: Value::Float32(30.0),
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
                Record::SetRoot { id: 1 },
            ],
        ))
        .unwrap();
        let popup = tree.node(2).unwrap().tooltip_popup().unwrap();
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut ui = UserInterface::build(
            render(&tree, 1),
            iced::Size::new(300.0, 200.0),
            Cache::new(),
            &mut renderer,
        );
        let mut output = Vec::new();
        let position = iced::Point::new(5.0, 5.0);
        ui.update(
            &[Event::Mouse(mouse::Event::CursorMoved { position })],
            mouse::Cursor::Available(position),
            &mut renderer,
            &mut clipboard::Null,
            &mut output,
        );
        let [Message::TooltipSurface(2, id, Action::Popup(settings, _, Some(view)))] =
            output.as_slice()
        else {
            panic!("expected a native popup request, got {output:?}");
        };
        assert_eq!(*id, popup);
        let make_settings = settings
            .downcast_ref::<Box<dyn Fn() -> SctkPopupSettings + Send + Sync>>()
            .unwrap();
        let settings = make_settings();
        assert_eq!(settings.id, popup);
        assert_eq!(settings.parent, WINDOW);
        assert_eq!(settings.positioner.anchor_rect.width, 40);
        assert_eq!(settings.positioner.anchor_rect.height, 30);
        assert!(!settings.grab);
        let _content = view();

        output.clear();
        ui.update(
            &[Event::Mouse(mouse::Event::CursorLeft)],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut output,
        );
        assert!(matches!(output.as_slice(), [Message::TooltipLeave(2, id)] if *id == popup));
        drop(ui);

        tree.apply(batch(
            2,
            vec![Record::Set {
                id: 2,
                property: Property::Text,
                value: Value::String("New label".into()),
            }],
        ))
        .unwrap();
        let current = tree.node(2).unwrap().tooltip_popup().unwrap();
        assert_ne!(current, popup);
        tree.renew_tooltip_popup(2, popup);
        assert_eq!(tree.node(2).unwrap().tooltip_popup(), Some(current));
        tree.renew_tooltip_popup(2, current);
        assert_ne!(tree.node(2).unwrap().tooltip_popup(), Some(current));
    }

    #[test]
    fn context_drawer_is_an_optional_window_slot_and_closes_through_checked_edit() {
        let mut tree = Tree::default();
        tree.apply(batch(
            1,
            vec![
                Record::Create {
                    id: 1,
                    widget: WidgetKind::Window,
                },
                Record::Create {
                    id: 2,
                    widget: WidgetKind::Space,
                },
                Record::Create {
                    id: 3,
                    widget: WidgetKind::ContextDrawer,
                },
                Record::Set {
                    id: 3,
                    property: Property::IsChecked,
                    value: Value::Bool(true),
                },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
                Record::Insert {
                    parent: 1,
                    child: 3,
                    index: 1,
                },
                Record::SetRoot { id: 1 },
            ],
        ))
        .unwrap();
        assert!(drawer(&tree).is_enabled());
        assert!(
            tree.context_drawer()
                .is_some_and(|(id, node)| id == 3 && node.checked())
        );
        assert!(
            tree.apply(batch(2, vec![Record::Move { child: 3, index: 0 }]))
                .is_err()
        );
        assert!(tree.edit_checked(3, false));
        assert!(!tree.edit_checked(3, false));
        assert!(
            tree.context_drawer()
                .is_some_and(|(id, node)| id == 3 && !node.checked())
        );
        tree.apply(batch(2, vec![Record::DeleteSubtree { id: 3 }]))
            .unwrap();
        assert!(!drawer(&tree).is_enabled());
    }
}
