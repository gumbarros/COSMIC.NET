use super::{Node, Property, Tree, Value};
use cosmic::widget::text_editor::{Action, Content, Edit};
use cosmic_protocol::MAX_STRING_LEN;
use std::rc::Rc;

pub(super) type EditorContent = Content<cosmic::Renderer>;

impl Node {
    pub(crate) fn editor_content(&self) -> Option<&Content<cosmic::Renderer>> {
        self.editor.as_deref()
    }
}

impl Tree {
    pub(crate) fn edit_document(&mut self, id: u64, action: Action) -> Option<String> {
        let node = self.nodes.get_mut(&id)?;
        if matches!(&action, Action::Edit(Edit::Paste(text)) if text.len() > MAX_STRING_LEN || text.contains('\0'))
            || matches!(&action, Action::Edit(Edit::Insert('\0')))
        {
            return None;
        }

        let editable = action.is_edit();
        let content = Rc::make_mut(node.editor.as_mut()?);
        if !editable {
            content.perform(action);
            return None;
        }

        let cursor = content.cursor();
        content.perform(action);
        let text = content.text();
        let previous = node.text(Property::EditorText);
        if text == previous {
            return None;
        }
        if text.len() > MAX_STRING_LEN || text.contains('\0') {
            let mut restored = EditorContent::with_text(previous);
            restored.move_to(cursor);
            node.editor = Some(Rc::new(restored));
            return None;
        }

        node.store_property(Property::EditorText, Value::String(text.clone()));
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic::widget::text_editor::Motion;
    use cosmic_protocol::{Frame, FrameKind, Record, WidgetKind};
    use std::sync::Arc;

    #[test]
    fn document_edits_are_multiline_and_obey_the_wire_limit() {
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
                    widget: WidgetKind::TextEditor,
                },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
                Record::SetRoot { id: 1 },
            ],
        })
        .unwrap();
        assert_eq!(
            tree.edit_document(
                2,
                Action::Edit(Edit::Paste(Arc::new("first\nsecond".into())))
            ),
            Some("first\nsecond".into())
        );
        assert_eq!(
            tree.edit_document(2, Action::Move(Motion::DocumentEnd)),
            None
        );
        let overflow = Action::Edit(Edit::Paste(Arc::new("x".repeat(MAX_STRING_LEN))));
        assert_eq!(tree.edit_document(2, overflow), None);
        assert_eq!(
            tree.edit_document(2, Action::Edit(Edit::Insert('!'))),
            Some("first\nsecond!".into())
        );
        assert_eq!(
            tree.node(2).unwrap().text(Property::EditorText),
            "first\nsecond!"
        );
        assert_eq!(tree.edit_document(1, Action::Edit(Edit::Insert('!'))), None);
        assert_eq!(tree.revision, 1);
    }
}
