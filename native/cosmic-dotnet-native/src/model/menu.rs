use super::{Node, Property, Tree, Value, WidgetKind};
use cosmic::iced::{Limits, Size};
use cosmic_protocol::{MenuItem, MenuItemKind};

impl Node {
    pub(crate) fn menu_items(&self) -> &[MenuItem] {
        match self.value(Property::MenuItems) {
            Some(Value::Menu(items)) => items,
            _ => &[],
        }
    }

    pub(crate) fn menu_generation(&self) -> u64 {
        self.menu_generation
    }

    pub(crate) fn menu_measurement(&self) -> Option<(Limits, Size)> {
        self.menu_measurement
    }

    pub(super) fn set_menu_generation(&mut self, value: &Value) -> Result<(), &'static str> {
        if let Value::Menu(items) = value
            && self.menu_items() != items.as_ref()
        {
            self.menu_generation = self
                .menu_generation
                .checked_add(1)
                .ok_or("Menu generation exhausted")?;
            self.menu_measurement = None;
        }
        Ok(())
    }

    pub(super) fn validate_menu(&self) -> Result<(), &'static str> {
        if matches!(
            self.kind,
            WidgetKind::MenuBar | WidgetKind::ResponsiveMenuBar
        ) && self
            .menu_items()
            .iter()
            .any(|item| item.parent_id == 0 && item.kind != MenuItemKind::Folder)
        {
            return Err("Menu bar roots must be folders");
        }
        Ok(())
    }
}

impl Tree {
    pub(crate) fn can_invoke_menu(&self, widget_id: u64, generation: u64, command_id: u64) -> bool {
        self.node(widget_id).is_some_and(|node| {
            node.menu_generation == generation
                && node.menu_items().iter().any(|item| {
                    item.id == command_id && item.kind == MenuItemKind::Command && item.enabled
                })
        })
    }

    pub(crate) fn measure_menu(&mut self, id: u64, generation: u64, limits: Limits, size: Size) {
        if let Some(node) = self.nodes.get_mut(&id)
            && node.kind == WidgetKind::ResponsiveMenuBar
            && node.menu_generation == generation
        {
            node.menu_measurement = Some((limits, size));
        }
    }
}
