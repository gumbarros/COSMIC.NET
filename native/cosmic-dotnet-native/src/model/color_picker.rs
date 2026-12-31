use super::{Node, Property, Tree, Value};
use cosmic::{
    iced::{Color, Task},
    widget::color_picker::{ColorPickerUpdate, Model},
};
use std::rc::Rc;

#[derive(Clone)]
pub(super) struct PickerState {
    model: Rc<Model>,
    generation: u64,
}

fn model_for(color: [u8; 3]) -> Model {
    let [red, green, blue] = color;
    Model::new(
        "Hex",
        "RGB",
        Some(Color::BLACK),
        Some(Color::from_rgb8(red, green, blue)),
    )
}

impl Default for PickerState {
    fn default() -> Self {
        Self {
            model: Rc::new(model_for([0; 3])),
            generation: 0,
        }
    }
}

impl Node {
    fn selected_color(&self) -> [u8; 3] {
        match self.value(Property::Color) {
            Some(Value::RgbColor(color)) => *color,
            _ => [0; 3],
        }
    }

    pub(super) fn update_managed_color(&mut self, color: [u8; 3]) -> Result<(), &'static str> {
        if self.selected_color() == color {
            return Ok(());
        }
        let picker = self
            .color_picker
            .as_mut()
            .ok_or("Missing native color model")?;
        let mut model = model_for(color);
        model.set_recent_colors(picker.model.recent_colors().iter().copied());
        picker.generation = picker
            .generation
            .checked_add(1)
            .ok_or("Color model generation exhausted")?;
        picker.model = Rc::new(model);
        Ok(())
    }

    pub(crate) fn picker_model(&self) -> Option<(&Model, u64)> {
        self.color_picker
            .as_ref()
            .map(|picker| (picker.model.as_ref(), picker.generation))
    }
}

impl Tree {
    pub(crate) fn edit_picker(
        &mut self,
        id: u64,
        generation: u64,
        change: ColorPickerUpdate,
    ) -> (Task<crate::runtime::Message>, Option<[u8; 3]>) {
        let Some(node) = self.nodes.get_mut(&id) else {
            return (Task::none(), None);
        };
        let previous = node.selected_color();
        let Some(picker) = &mut node.color_picker else {
            return (Task::none(), None);
        };
        if picker.generation != generation {
            return (Task::none(), None);
        }
        let Some(model) = Rc::get_mut(&mut picker.model) else {
            return (Task::none(), None);
        };
        if matches!(&change, ColorPickerUpdate::Input(text) if text.len() > 128 || text.contains('\0'))
        {
            return (Task::none(), None);
        }
        let task = model.update(change);
        let [red, green, blue, _] = model
            .get_applied_color()
            .unwrap_or(Color::BLACK)
            .into_rgba8();
        let color = [red, green, blue];
        if color == previous {
            return (task, None);
        }
        node.store_property(Property::Color, Value::RgbColor(color));
        (task, Some(color))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::WidgetKind;

    #[test]
    fn edit_applies_rgb_and_ignores_messages_from_a_replaced_model() {
        let mut tree = Tree::default();
        tree.nodes.insert(1, Node::new(WidgetKind::ColorPicker));
        assert_eq!(
            tree.edit_picker(1, 0, ColorPickerUpdate::ToggleColorPicker)
                .1,
            None
        );
        assert_eq!(
            tree.edit_picker(1, 0, ColorPickerUpdate::Input("#336699".into()))
                .1,
            None
        );
        assert_eq!(
            tree.edit_picker(1, 0, ColorPickerUpdate::AppliedColor).1,
            Some([51, 102, 153])
        );

        tree.nodes
            .get_mut(&1)
            .unwrap()
            .set(Property::Color, Value::RgbColor([0, 128, 255]))
            .unwrap();
        assert_eq!(tree.edit_picker(1, 0, ColorPickerUpdate::Reset).1, None);
        assert_eq!(tree.node(1).unwrap().selected_color(), [0, 128, 255]);
        assert_eq!(
            tree.edit_picker(1, 1, ColorPickerUpdate::Reset).1,
            Some([0; 3])
        );
    }
}
