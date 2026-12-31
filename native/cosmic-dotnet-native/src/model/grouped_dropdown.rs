use super::{Node, Property, Value};
use cosmic::widget::dropdown::multi;
use cosmic_protocol::{SelectionGroup, SelectionItem};
use std::rc::Rc;

pub(super) struct GroupedDropdownState {
    model: multi::Model<String, u64>,
    generation: u64,
}

impl Default for GroupedDropdownState {
    fn default() -> Self {
        Self {
            model: multi::model(),
            generation: 0,
        }
    }
}

impl Node {
    fn group_layout(&self) -> &[SelectionGroup] {
        match self.value(Property::SelectionGroups) {
            Some(Value::SelectionGroups(groups)) => groups,
            _ => &[],
        }
    }

    pub(super) fn groups_partition_options(&self) -> bool {
        self.group_layout()
            .iter()
            .map(|group| usize::from(group.item_count))
            .sum::<usize>()
            == self.selection().1.len()
    }

    pub(crate) fn grouped_model(&self) -> Option<(&multi::Model<String, u64>, u64)> {
        self.grouped_dropdown
            .as_ref()
            .map(|cache| (&cache.model, cache.generation))
    }

    pub(super) fn sync_grouped_dropdown(&mut self, revision: u64) {
        let Some(cache) = self.grouped_dropdown.as_ref() else {
            return;
        };
        let (selected, options) = self.selection();
        let selected = (selected != 0).then_some(selected);
        let groups = self.group_layout();
        let unchanged = cache.model.lists.len() == groups.len()
            && cache.model.lists.iter().zip(groups).all(|(list, group)| {
                list.options.len() == usize::from(group.item_count)
                    && list.description.as_deref().unwrap_or_default() == group.title
            })
            && cache
                .model
                .lists
                .iter()
                .flat_map(|list| &list.options)
                .zip(options)
                .all(|((label, id), item)| *id == item.id && *label == item.text);
        if unchanged && selected == cache.model.selected {
            return;
        }

        let generation = if unchanged {
            cache.generation
        } else {
            revision
        };
        if unchanged && let Some(cache) = self.grouped_dropdown.as_mut().and_then(Rc::get_mut) {
            cache.model.selected = selected;
            return;
        }

        let mut model = multi::model();
        model.selected = selected;
        let mut start = 0;
        for group in self.group_layout() {
            let end = start + usize::from(group.item_count);
            let list = self.selection().1[start..end]
                .iter()
                .map(|SelectionItem { id, text }| (text.clone(), *id))
                .collect();
            let title = (!group.title.is_empty()).then(|| group.title.clone());
            model.insert(multi::list(title, list));
            start = end;
        }
        self.grouped_dropdown = Some(Rc::new(GroupedDropdownState { model, generation }));
    }
}
