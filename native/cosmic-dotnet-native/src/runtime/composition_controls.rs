use super::{Element, Message, iced, widget};
use crate::model::{Node, Tree};
use cosmic_protocol::{Property, WidgetKind};
use std::{
    borrow::Cow,
    hash::{Hash, Hasher},
};

pub(super) fn render<'a>(tree: &'a Tree, id: u64, node: &Node) -> Element<'a, Message> {
    let content = OwnedContent {
        tree,
        root: node.children.first().copied(),
    };
    let element: Element<'a, Message> = if node.kind == WidgetKind::Lazy {
        widget::Lazy::new(content, OwnedContent::render).into()
    } else {
        widget::RcElementWrapper::new(content.render()).into()
    };
    widget::id_container(
        // Container answers early size queries before Iced initializes Lazy's tree state.
        widget::container(element),
        iced::widget::Id::new(format!("cosmic-net-composition-{id}")),
    )
    .into()
}

struct OwnedContent<'a> {
    tree: &'a Tree,
    root: Option<u64>,
}

impl OwnedContent<'_> {
    fn render(&self) -> Element<'static, Message> {
        self.root
            .map_or_else(|| widget::column([]).into(), |id| self.render_node(id))
    }

    fn render_node(&self, id: u64) -> Element<'static, Message> {
        let node = self
            .tree
            .node(id)
            .expect("validated native composition child");
        match node.kind {
            WidgetKind::StackPanel => stack(
                node,
                node.children.iter().map(|&child| self.render_node(child)),
            ),
            WidgetKind::TextBlock => text(node.text(Property::Text).to_owned(), node),
            WidgetKind::Button => button(node.text(Property::Text).to_owned(), node, id),
            WidgetKind::Space => space(node),
            _ => unreachable!("native composition accepts owned elements"),
        }
    }
}

impl Hash for OwnedContent<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.root.hash(state);
        if let Some(id) = self.root {
            self.hash_node(id, state);
        }
    }
}

impl OwnedContent<'_> {
    fn hash_node<H: Hasher>(&self, id: u64, state: &mut H) {
        let node = self
            .tree
            .node(id)
            .expect("validated native composition child");
        (node.kind as u16).hash(state);
        node.children.hash(state);
        match node.kind {
            WidgetKind::StackPanel => {
                node.horizontal().hash(state);
                hash_number(node, Property::Padding, state);
                hash_number(node, Property::Spacing, state);
            }
            WidgetKind::TextBlock => {
                node.text(Property::Text).hash(state);
                hash_number(node, Property::FontSize, state);
            }
            WidgetKind::Button => {
                node.text(Property::Text).hash(state);
                node.enabled().hash(state);
            }
            WidgetKind::Space => {
                hash_number(node, Property::Width, state);
                hash_number(node, Property::Height, state);
            }
            _ => unreachable!("native composition accepts owned elements"),
        }
        for &child in &node.children {
            self.hash_node(child, state);
        }
    }
}

fn hash_number<H: Hasher>(node: &Node, property: Property, state: &mut H) {
    node.number(property).map(f32::to_bits).hash(state);
}

pub(super) fn stack<'a>(
    node: &Node,
    children: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let spacing = node.number(Property::Spacing).unwrap_or_default();
    let padding = node.number(Property::Padding).unwrap_or_default();
    if node.horizontal() {
        widget::row(children)
            .spacing(spacing)
            .padding(padding)
            .into()
    } else {
        widget::column(children)
            .spacing(spacing)
            .padding(padding)
            .into()
    }
}

pub(super) fn text<'a>(label: impl Into<Cow<'a, str>> + 'a, node: &Node) -> Element<'a, Message> {
    let mut text = widget::text(label);
    if let Some(size) = node.number(Property::FontSize) {
        text = text.size(size);
    }
    text.into()
}

pub(super) fn button<'a>(
    label: impl Into<Cow<'a, str>>,
    node: &Node,
    id: u64,
) -> Element<'a, Message> {
    let button = widget::button::standard(label);
    if node.enabled() {
        button.on_press(Message::Click(id)).into()
    } else {
        button.into()
    }
}

pub(super) fn space<'a>(node: &Node) -> Element<'a, Message> {
    widget::space()
        .width(
            node.number(Property::Width)
                .map_or(iced::Length::Shrink, iced::Length::Fixed),
        )
        .height(
            node.number(Property::Height)
                .map_or(iced::Length::Shrink, iced::Length::Fixed),
        )
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Record, Value};
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

    #[test]
    fn owned_content_tracks_descendant_edits_and_rejects_borrowing_widgets() {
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
                    widget: WidgetKind::Lazy,
                },
                Record::Create {
                    id: 3,
                    widget: WidgetKind::TextBlock,
                },
                Record::SetRoot { id: 1 },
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
            ],
        })
        .unwrap();
        let hash = |tree: &Tree| {
            BuildHasherDefault::<DefaultHasher>::default().hash_one(OwnedContent {
                tree,
                root: Some(3),
            })
        };
        let _: Element<'_, Message> =
            widget::column([render(&tree, 2, tree.node(2).unwrap())]).into();
        let before = hash(&tree);
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 3,
                property: Property::Text,
                value: Value::String("changed".into()),
            }],
        })
        .unwrap();
        assert_ne!(hash(&tree), before);
        let result = tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 3,
            revision: 2,
            records: vec![
                Record::DeleteSubtree { id: 3 },
                Record::Create {
                    id: 4,
                    widget: WidgetKind::TextBox,
                },
                Record::Insert {
                    parent: 2,
                    child: 4,
                    index: 0,
                },
            ],
        });
        assert_eq!(result, Err("Unsupported native composition descendant"));
        assert!(tree.node(3).is_some());
        assert_eq!(tree.revision, 2);
    }
}
