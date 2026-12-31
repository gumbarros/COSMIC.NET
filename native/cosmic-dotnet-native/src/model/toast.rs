use super::{Node, Property, Tree, Value};
use crate::runtime::Message;
use cosmic::{
    iced::{Task, task::Handle},
    widget::toaster::{Toast, Toasts},
};
use std::rc::Rc;

pub(super) struct ToastState {
    id: u64,
    toasts: Toasts<Message>,
    _expiration: Option<Handle>,
}

impl Default for ToastState {
    fn default() -> Self {
        Self {
            id: 0,
            toasts: Toasts::new(|_| Message::NativeToastClose),
            _expiration: None,
        }
    }
}

impl Node {
    pub(super) fn validate_toast(&mut self, id: u64, text: &str) -> Result<(), &'static str> {
        if id == 0 {
            return Ok(());
        }
        if id <= self.latest_toast {
            let same_toast = matches!(self.value(Property::ToastState),
                Some(Value::Toast { id: active, text: prior }) if *active == id && prior == text);
            return same_toast
                .then_some(())
                .ok_or("Toast ID must increase for each new toast");
        }
        self.latest_toast = id;
        Ok(())
    }

    pub(crate) fn native_toasts(&self) -> Option<(u64, &Toasts<Message>)> {
        self.toast.as_ref().map(|state| (state.id, &state.toasts))
    }

    fn sync_toast(&mut self) -> Option<(u64, Task<Message>)> {
        let state = self.toast.as_ref()?;
        let (id, text) = match self.value(Property::ToastState) {
            Some(Value::Toast { id, text }) => (*id, text.as_str()),
            _ => (0, ""),
        };
        if state.id == id {
            return None;
        }
        let mut next = ToastState::default();
        if id == 0 {
            self.toast = Some(Rc::new(next));
            return None;
        }
        let (task, expiration) = next.toasts.push(Toast::new(text)).abortable();
        next.id = id;
        next._expiration = Some(expiration.abort_on_drop());
        self.toast = Some(Rc::new(next));
        Some((id, task))
    }
}

impl Tree {
    pub(crate) fn sync_toasts(&mut self) -> impl Iterator<Item = (u64, u64, Task<Message>)> + '_ {
        self.nodes.iter_mut().filter_map(|(&widget_id, node)| {
            node.sync_toast().map(|(id, task)| (widget_id, id, task))
        })
    }

    pub(crate) fn dismiss_toast(&mut self, widget_id: u64, toast_id: u64) -> bool {
        let Some(node) = self.nodes.get_mut(&widget_id) else {
            return false;
        };
        if toast_id == 0
            || !matches!(node.value(Property::ToastState), Some(Value::Toast { id, .. }) if *id == toast_id)
        {
            return false;
        }
        node.store_property(
            Property::ToastState,
            Value::Toast {
                id: 0,
                text: String::new(),
            },
        );
        node.toast = Some(Rc::default());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Record, WidgetKind};

    #[test]
    fn replacing_a_toast_invalidates_its_old_dismissal_and_timer() {
        let write = |id| Record::Set {
            id: 2,
            property: Property::ToastState,
            value: Value::Toast {
                id,
                text: format!("Toast {id}"),
            },
        };
        let batch = |sequence, records| Frame {
            kind: FrameKind::Batch,
            sequence,
            revision: sequence - 1,
            records,
        };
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
                    widget: WidgetKind::Toaster,
                },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
                Record::SetRoot { id: 1 },
                write(1),
            ],
        ))
        .unwrap();
        assert_eq!(
            tree.sync_toasts().map(|(_, id, _)| id).collect::<Vec<_>>(),
            [1]
        );
        assert_eq!(tree.sync_toasts().count(), 0);
        tree.apply(batch(2, vec![write(2)])).unwrap();
        assert_eq!(
            tree.sync_toasts().map(|(_, id, _)| id).collect::<Vec<_>>(),
            [2]
        );
        assert!(!tree.dismiss_toast(2, 1));
        assert!(tree.dismiss_toast(2, 2));
        assert!(!tree.dismiss_toast(2, 2));
        assert!(tree.apply(batch(3, vec![write(2)])).is_err());
        assert_eq!(tree.revision, 2);
    }
}
