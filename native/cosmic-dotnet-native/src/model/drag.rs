use super::{Tree, WidgetKind};
use std::collections::HashSet;

impl Tree {
    pub fn can_reorder(&self, id: u64, revision: u64, order: &[u64]) -> bool {
        if revision != self.revision {
            return false;
        }
        let Some(node) = self.node(id) else {
            return false;
        };
        if node.kind != WidgetKind::ReorderableFlexRow
            || order.len() < 2
            || order.len() != node.children.len()
            || order == node.children
        {
            return false;
        }
        let mut children: HashSet<u64> = node.children.iter().copied().collect();
        order.iter().all(|child| children.remove(child))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Node;

    #[test]
    fn reorder_requires_a_current_permutation_of_the_same_children() {
        let mut tree = Tree::default();
        let mut row = Node::new(WidgetKind::ReorderableFlexRow);
        row.children = vec![2, 3, 4];
        tree.nodes.insert(1, row);
        tree.revision = 1;
        assert!(tree.can_reorder(1, 1, &[2, 4, 3]));
        assert!(!tree.can_reorder(1, 0, &[2, 4, 3]));
        assert!(!tree.can_reorder(1, 1, &[2, 4, 2]));
        assert!(!tree.can_reorder(1, 1, &[2, 4, 7]));
        assert!(!tree.can_reorder(1, 1, &[2, 4]));
        assert!(!tree.can_reorder(1, 1, &[2, 3, 4]));
        assert_eq!(tree.node(1).unwrap().children, [2, 3, 4]);
    }
}
