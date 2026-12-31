use super::{Node, Tree, WidgetKind};
use cosmic::iced::window::Id;

impl Node {
    pub(crate) fn tooltip_popup(&self) -> Option<Id> {
        self.tooltip_popup
    }
}

impl Tree {
    pub(crate) fn context_drawer(&self) -> Option<(u64, &Node)> {
        let window = self.node(self.root?)?;
        let &id = window.children.get(1)?;
        let drawer = self.node(id)?;
        (drawer.kind == WidgetKind::ContextDrawer).then_some((id, drawer))
    }

    pub(crate) fn renew_tooltip_popup(&mut self, owner: u64, expected: Id) {
        if let Some(node) = self.nodes.get_mut(&owner)
            && node.tooltip_popup == Some(expected)
        {
            node.tooltip_popup = Some(Id::unique());
        }
    }
}
