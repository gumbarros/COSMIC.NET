use super::{Message, iced};
use cosmic::iced_accessibility::{
    A11yId, A11yTree,
    accesskit::{Action, ActionData, Node, NodeId, Rect, Role, Toggled},
};
use cosmic::{Element, Renderer, Theme};
use iced::core::renderer::{Quad, Renderer as _, Style};
use iced::core::widget::{Operation, Tree, Widget, operation::Focusable, tree};
use iced::core::{
    Clipboard, Event, Layout, Length, Rectangle, Shell, Size, keyboard, layout, mouse,
};
use iced::widget::Id;

pub(super) const SLIDER_STEP: f32 = 0.01;

pub(super) enum Value<'a> {
    Toggle {
        role: Role,
        label: &'a str,
        checked: bool,
    },
    Slider(f32),
}

pub(super) fn interactive<'a>(
    child: Element<'a, Message>,
    id: u64,
    value: Value<'a>,
) -> Element<'a, Message> {
    Element::new(PilotInput {
        child,
        id: Id::new(format!("cosmic-net-input-{id}")),
        control: id,
        value,
    })
}

struct PilotInput<'a> {
    child: Element<'a, Message>,
    id: Id,
    control: u64,
    value: Value<'a>,
}

struct Focus {
    // Iced can recreate a named widget with a different numeric ID on rebuild.
    // Keep the published ID with the reconciled state.
    id: Id,
    focused: bool,
}

impl Focus {
    fn node_id(&self) -> NodeId {
        A11yId::from(self.id.clone()).into()
    }
}

impl Focusable for Focus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl PilotInput<'_> {
    fn edit(&self, action: Action, data: Option<&ActionData>) -> Option<Message> {
        match self.value {
            Value::Toggle { checked, .. } if action == Action::Click => {
                Some(Message::CheckedEdited(self.control, !checked))
            }
            Value::Slider(current) => {
                let value = match (action, data) {
                    (Action::Increment, _) => current + SLIDER_STEP,
                    (Action::Decrement, _) => current - SLIDER_STEP,
                    (Action::SetValue, Some(ActionData::NumericValue(value)))
                        if value.is_finite() =>
                    {
                        value.clamp(0.0, 1.0) as f32
                    }
                    _ => return None,
                }
                .clamp(0.0, 1.0);
                (value != current).then_some(Message::SliderEdited(self.control, value))
            }
            _ => None,
        }
    }
}

impl Widget<Message, Theme, Renderer> for PilotInput<'_> {
    fn id(&self) -> Option<Id> {
        Some(self.id.clone())
    }

    fn set_id(&mut self, id: Id) {
        self.id = id;
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Focus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Focus {
            id: self.id.clone(),
            focused: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.child.as_widget())]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.children[0].diff(self.child.as_widget_mut());
    }

    fn size(&self) -> Size<Length> {
        self.child.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.child.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.child
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let focus = tree.state.downcast_mut::<Focus>();
        let id = focus.id.clone();
        operation.focusable(Some(&id), layout.bounds(), focus);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        use keyboard::{Event::KeyPressed, Key::Named, key::Named::*};

        let focus = tree.state.downcast_ref::<Focus>();
        let input = match event {
            Event::A11y(_, request) if request.target_node == focus.node_id() => {
                if request.action == Action::Focus {
                    shell.publish(Message::FocusPilot(focus.id.clone()));
                    shell.capture_event();
                    return;
                }
                Some((request.action, request.data.as_ref()))
            }
            Event::Keyboard(KeyPressed { key, modifiers, .. })
                if focus.is_focused() && modifiers.is_empty() =>
            {
                match (&self.value, key) {
                    (Value::Toggle { .. }, Named(Enter)) => Some((Action::Click, None)),
                    (Value::Toggle { .. }, keyboard::Key::Character(text)) if text == " " => {
                        Some((Action::Click, None))
                    }
                    (Value::Slider(_), Named(ArrowRight | ArrowUp)) => {
                        Some((Action::Increment, None))
                    }
                    (Value::Slider(_), Named(ArrowLeft | ArrowDown)) => {
                        Some((Action::Decrement, None))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some((action, data)) = input {
            if let Some(message) = self.edit(action, data) {
                shell.publish(message);
            }
            shell.capture_event();
            return;
        }
        // Route accessibility input only through the node advertised by this wrapper.
        if matches!(event, Event::A11y(..)) {
            return;
        }
        self.child.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.child.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        if tree.state.downcast_ref::<Focus>().is_focused() {
            renderer.fill_quad(
                Quad {
                    bounds: layout.bounds(),
                    border: iced::Border::default()
                        .color(style.text_color)
                        .width(1)
                        .rounded(4),
                    ..Quad::default()
                },
                iced::Color::TRANSPARENT,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.child.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn a11y_nodes(&self, layout: Layout<'_>, tree: &Tree, _: mouse::Cursor) -> A11yTree {
        let mut node = match self.value {
            Value::Toggle {
                role,
                label,
                checked,
            } => {
                let mut node = Node::new(role);
                node.set_label(label);
                node.set_toggled(if checked {
                    Toggled::True
                } else {
                    Toggled::False
                });
                node.add_action(Action::Click);
                node
            }
            Value::Slider(value) => {
                let mut node = Node::new(Role::Slider);
                node.set_min_numeric_value(0.0);
                node.set_max_numeric_value(1.0);
                node.set_numeric_value(f64::from(value));
                node.set_numeric_value_step(0.01);
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
                node.add_action(Action::SetValue);
                node
            }
        };
        let bounds = layout.bounds();
        node.set_bounds(Rect::new(
            f64::from(bounds.x),
            f64::from(bounds.y),
            f64::from(bounds.x + bounds.width),
            f64::from(bounds.y + bounds.height),
        ));
        node.add_action(Action::Focus);
        A11yTree::leaf(node, tree.state.downcast_ref::<Focus>().id.clone())
    }
}
