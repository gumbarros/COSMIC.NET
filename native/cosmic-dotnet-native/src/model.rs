use cosmic_protocol::{Frame, FrameKind, Property, Record, Value, WidgetKind};
use std::collections::HashMap;

#[derive(Clone)]
pub(crate) struct Node {
    pub kind: WidgetKind,
    pub children: Vec<u64>,
    pub parent: Option<u64>,
    properties: Vec<(Property, Value)>,
}

impl Node {
    fn new(kind: WidgetKind) -> Self {
        Self {
            kind,
            children: Vec::new(),
            parent: None,
            properties: Vec::new(),
        }
    }

    pub fn text(&self, property: Property) -> &str {
        match self.value(property) {
            Some(Value::String(text)) => text,
            _ => "",
        }
    }

    pub fn number(&self, property: Property) -> Option<f32> {
        match self.value(property) {
            Some(Value::Float32(value)) => Some(*value),
            _ => None,
        }
    }

    pub fn enabled(&self) -> bool {
        !matches!(self.value(Property::IsEnabled), Some(Value::Bool(false)))
    }

    pub fn checked(&self) -> bool {
        matches!(self.value(Property::IsChecked), Some(Value::Bool(true)))
    }

    pub fn horizontal(&self) -> bool {
        matches!(self.value(Property::Orientation), Some(Value::Enum16(1)))
    }

    fn value(&self, property: Property) -> Option<&Value> {
        self.properties
            .iter()
            .find(|(id, _)| *id == property)
            .map(|(_, value)| value)
    }

    fn set(&mut self, property: Property, value: Value) -> Result<(), &'static str> {
        use Property::*;
        let supported = match self.kind {
            WidgetKind::Window => matches!(property, Title | Width | Height),
            WidgetKind::StackPanel => matches!(property, Spacing | Padding | Orientation),
            WidgetKind::TextBlock => matches!(property, Text | FontSize),
            WidgetKind::Button => matches!(property, Text | IsEnabled),
            WidgetKind::TextBox => matches!(property, InitialText | Placeholder),
            WidgetKind::CheckBox | WidgetKind::Toggler => matches!(property, Text | IsChecked),
            WidgetKind::ScrollView => property == Height,
            WidgetKind::ProgressBar => matches!(property, Progress | Width | Height),
            WidgetKind::Icon => matches!(property, IconName | Width | Height),
            WidgetKind::Slider => matches!(property, SliderValue | Width),
            WidgetKind::Image => matches!(property, ImageSource | Width | Height),
        };
        if !supported {
            return Err("Property does not apply to widget");
        }
        if let Some((_, current)) = self.properties.iter_mut().find(|(id, _)| *id == property) {
            *current = value;
        } else {
            self.properties.push((property, value));
        }
        Ok(())
    }
}

#[derive(Clone, Default)]
pub(crate) struct Tree {
    nodes: HashMap<u64, Node>,
    pub root: Option<u64>,
    pub revision: u64,
    sequence: u64,
    highest_id: u64,
}

impl Tree {
    pub fn node(&self, id: u64) -> Option<&Node> {
        self.nodes.get(&id)
    }

    pub fn apply(&mut self, batch: Frame) -> Result<(), &'static str> {
        if batch.kind != FrameKind::Batch
            || self.sequence.checked_add(1) != Some(batch.sequence)
            || batch.revision != self.revision
        {
            return Err("Unexpected batch sequence or revision");
        }
        let mut staged = self.clone();
        for record in batch.records {
            staged.apply_record(record, self.highest_id)?;
        }
        staged.validate()?;
        staged.sequence = batch.sequence;
        staged.revision = self.revision.checked_add(1).ok_or("Revision exhausted")?;
        *self = staged;
        Ok(())
    }

    pub fn edit_text(&mut self, id: u64, text: &str) -> bool {
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        if node.kind != WidgetKind::TextBox
            || node.text(Property::InitialText) == text
            || !cosmic_protocol::valid_input_text(text)
        {
            return false;
        }
        node.set(Property::InitialText, Value::String(text.into()))
            .is_ok()
    }

    pub fn edit_checked(&mut self, id: u64, value: bool) -> bool {
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        matches!(node.kind, WidgetKind::CheckBox | WidgetKind::Toggler)
            && node.checked() != value
            && node.set(Property::IsChecked, Value::Bool(value)).is_ok()
    }

    pub fn edit_slider(&mut self, id: u64, value: f32) -> bool {
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        node.kind == WidgetKind::Slider
            && cosmic_protocol::valid_fraction(value)
            && node.number(Property::SliderValue).unwrap_or_default() != value
            && node
                .set(Property::SliderValue, Value::Float32(value))
                .is_ok()
    }

    fn node_mut(&mut self, id: u64) -> Result<&mut Node, &'static str> {
        self.nodes.get_mut(&id).ok_or("Unknown widget ID")
    }

    fn apply_record(
        &mut self,
        record: Record,
        previous_highest_id: u64,
    ) -> Result<(), &'static str> {
        match record {
            Record::Create { id, widget } => {
                if id <= self.highest_id || self.nodes.len() == cosmic_protocol::MAX_NODES {
                    return Err("Widget ID reused or node limit reached");
                }
                self.nodes.insert(id, Node::new(widget));
                self.highest_id = id;
            }
            Record::Set {
                id,
                property,
                value,
            } => {
                if property == Property::InitialText && id <= previous_highest_id {
                    return Err("InitialText can only be set in the batch that creates a TextBox");
                }
                self.node_mut(id)?.set(property, value)?;
            }
            Record::Insert {
                parent,
                child,
                index,
            } => self.insert(parent, child, index as usize)?,
            Record::DeleteSubtree { id } => self.delete(id)?,
            Record::SetRoot { id } => {
                if self.root.is_some()
                    || self
                        .node(id)
                        .is_none_or(|node| node.kind != WidgetKind::Window)
                {
                    return Err("Root must be set once to a Window");
                }
                self.root = Some(id);
            }
            Record::Move { child, index } => {
                let parent = self
                    .node_mut(child)?
                    .parent
                    .ok_or("Moved node has no parent")?;
                let children = &mut self.node_mut(parent)?.children;
                let index = index as usize;
                if index >= children.len() {
                    return Err("Move index out of range");
                }
                let from = children
                    .iter()
                    .position(|&id| id == child)
                    .ok_or("Invalid parent link")?;
                children.remove(from);
                children.insert(index, child);
            }
            _ => return Err("Event in batch"),
        }
        Ok(())
    }

    fn insert(&mut self, parent: u64, child: u64, index: usize) -> Result<(), &'static str> {
        let child_node = self.node(child).ok_or("Unknown child")?;
        if child_node.parent.is_some() || child_node.kind == WidgetKind::Window {
            return Err("Child is already parented or is a Window");
        }
        let parent_node = self.node(parent).ok_or("Unknown parent")?;
        if index > parent_node.children.len()
            || !matches!(
                parent_node.kind,
                WidgetKind::Window | WidgetKind::StackPanel | WidgetKind::ScrollView
            )
        {
            return Err("Invalid child position or container");
        }
        let mut ancestor = Some(parent);
        while let Some(id) = ancestor {
            if id == child {
                return Err("Cycle in widget tree");
            }
            ancestor = self.node(id).and_then(|node| node.parent);
        }
        self.node_mut(parent)?.children.insert(index, child);
        self.node_mut(child)?.parent = Some(parent);
        Ok(())
    }

    fn delete(&mut self, id: u64) -> Result<(), &'static str> {
        if self.root == Some(id) {
            return Err("Cannot delete window root");
        }
        if let Some(parent) = self.node(id).ok_or("Unknown widget ID")?.parent {
            self.node_mut(parent)?.children.retain(|&child| child != id);
        }
        let mut pending = vec![id];
        while let Some(id) = pending.pop() {
            let node = self.nodes.remove(&id).ok_or("Unknown descendant")?;
            pending.extend(node.children);
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        let root = self.root.ok_or("Batch must leave a Window root")?;
        let window = self.node(root).ok_or("Missing Window root")?;
        if window.children.len() != 1 || window.parent.is_some() {
            return Err("Window must have exactly one child");
        }
        let mut visited = 0;
        let mut pending = vec![(root, 1)];
        while let Some((id, depth)) = pending.pop() {
            let node = self.node(id).ok_or("Missing descendant")?;
            if depth > cosmic_protocol::MAX_DEPTH {
                return Err("Widget tree depth limit reached");
            }
            if node.kind == WidgetKind::ScrollView && node.children.len() > 1 {
                return Err("ScrollView accepts at most one child");
            }
            visited += 1;
            pending.extend(node.children.iter().map(|&child| (child, depth + 1)));
        }
        if visited != self.nodes.len() {
            return Err("Unreachable widgets");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initial() -> Frame {
        Frame {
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
                    widget: WidgetKind::StackPanel,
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
        }
    }

    fn patch(sequence: u64, revision: u64, records: Vec<Record>) -> Frame {
        Frame {
            kind: FrameKind::Batch,
            sequence,
            revision,
            records,
        }
    }

    #[test]
    fn rejects_stale_batches_and_rolls_back_changes_and_ids() {
        let mut tree = Tree::default();
        tree.apply(initial()).unwrap();
        let set = Record::Set {
            id: 3,
            property: Property::Text,
            value: Value::String("new".into()),
        };
        let create = Record::Create {
            id: 4,
            widget: WidgetKind::Button,
        };
        assert!(tree.apply(patch(2, 0, vec![set.clone()])).is_err());
        assert!(
            tree.apply(patch(2, 1, vec![set.clone(), create.clone()]))
                .is_err()
        );
        assert_eq!(tree.revision, 1);
        assert_eq!(tree.node(3).unwrap().text(Property::Text), "");
        assert!(tree.node(4).is_none());
        tree.apply(patch(
            2,
            1,
            vec![
                set,
                create,
                Record::Insert {
                    parent: 2,
                    child: 4,
                    index: 1,
                },
            ],
        ))
        .unwrap();
        assert_eq!(tree.node(3).unwrap().text(Property::Text), "new");
        tree.apply(patch(
            3,
            2,
            vec![
                Record::Move { child: 4, index: 0 },
                Record::DeleteSubtree { id: 3 },
            ],
        ))
        .unwrap();
        assert_eq!(tree.node(2).unwrap().children, [4]);
        assert!(
            tree.apply(patch(
                4,
                3,
                vec![Record::Create {
                    id: 3,
                    widget: WidgetKind::Button
                }]
            ))
            .is_err()
        );
    }

    #[test]
    fn pilot_controls_enforce_cardinality_and_value_ownership() {
        let mut tree = Tree::default();
        tree.apply(initial()).unwrap();
        tree.apply(patch(
            2,
            1,
            vec![
                Record::Create {
                    id: 4,
                    widget: WidgetKind::ScrollView,
                },
                Record::Create {
                    id: 5,
                    widget: WidgetKind::CheckBox,
                },
                Record::Create {
                    id: 6,
                    widget: WidgetKind::Toggler,
                },
                Record::Insert {
                    parent: 2,
                    child: 4,
                    index: 1,
                },
                Record::Insert {
                    parent: 4,
                    child: 5,
                    index: 0,
                },
                Record::Insert {
                    parent: 2,
                    child: 6,
                    index: 2,
                },
            ],
        ))
        .unwrap();
        assert!(!tree.node(5).unwrap().checked());
        assert!(tree.edit_checked(5, true));
        assert!(!tree.edit_checked(5, true));
        assert!(!tree.edit_checked(4, true));
        assert!(!tree.edit_checked(100, true));
        assert_eq!(tree.revision, 2);

        let set = Record::Set {
            id: 6,
            property: Property::IsChecked,
            value: Value::Bool(true),
        };
        assert!(
            tree.apply(patch(
                3,
                2,
                vec![
                    set.clone(),
                    Record::Create {
                        id: 7,
                        widget: WidgetKind::TextBlock
                    },
                    Record::Insert {
                        parent: 4,
                        child: 7,
                        index: 1
                    },
                ]
            ))
            .is_err()
        );
        assert!(!tree.node(6).unwrap().checked());
        assert_eq!(tree.node(4).unwrap().children, [5]);
        tree.apply(patch(3, 2, vec![set, Record::DeleteSubtree { id: 5 }]))
            .unwrap();
        assert!(tree.node(4).unwrap().children.is_empty());
        assert!(!tree.edit_checked(5, false));
        assert!(tree.edit_checked(6, false));
    }

    #[test]
    fn rejects_cycles_and_widget_property_mismatches() {
        let mut tree = Tree::default();
        tree.apply(initial()).unwrap();
        assert!(
            tree.apply(patch(
                2,
                1,
                vec![
                    Record::Create {
                        id: 4,
                        widget: WidgetKind::StackPanel
                    },
                    Record::Insert {
                        parent: 4,
                        child: 4,
                        index: 0
                    },
                ]
            ))
            .is_err()
        );
        assert!(
            tree.apply(patch(
                2,
                1,
                vec![Record::Set {
                    id: 2,
                    property: Property::Text,
                    value: Value::String("invalid".into())
                },]
            ))
            .is_err()
        );
        assert_eq!(tree.revision, 1);
    }
}
