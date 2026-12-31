use super::{Element, Message, widget};
use crate::model::Node;

pub(super) fn render(node: &Node, id: u64) -> Element<'_, Message> {
    let (model, generation) = node.picker_model().expect("ColorPicker has a native model");
    let swatch = model
        .picker_button(
            move |input| Message::ColorEdited(id, generation, input),
            None,
        )
        .width(cosmic::iced::Length::Fixed(44.0));
    let mut content = widget::column([swatch.into()]).spacing(8);
    if model.get_is_active() {
        let picker: Element<'_, widget::color_picker::ColorPickerUpdate> = model
            .builder(std::convert::identity)
            .reset_label("Reset")
            .save_label("Apply")
            .cancel_label("Cancel")
            .build("Recent colors", "Copy color", "Copied")
            .into();
        content =
            content.push(picker.map(move |input| Message::ColorEdited(id, generation, input)));
    }
    content.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Tree;
    use cosmic::iced::{
        self,
        runtime::{UserInterface, user_interface::Cache},
    };
    use cosmic_protocol::{Frame, FrameKind, Record, WidgetKind};

    #[test]
    fn expanded_picker_lays_out_inside_a_panel() {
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
                    widget: WidgetKind::ColorPicker,
                },
                Record::SetRoot { id: 1 },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
            ],
        })
        .unwrap();
        let (_, applied) = tree.edit_picker(
            2,
            0,
            widget::color_picker::ColorPickerUpdate::ToggleColorPicker,
        );
        assert_eq!(applied, None);
        let picker = render(tree.node(2).unwrap(), 2);
        let mut renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let _ui = UserInterface::build(
            widget::column([picker]),
            iced::Size::new(500.0, 600.0),
            Cache::new(),
            &mut renderer,
        );
    }
}
