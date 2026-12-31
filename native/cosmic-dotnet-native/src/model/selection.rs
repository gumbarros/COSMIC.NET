use super::{Node, Property, Tree, Value, WidgetKind};
use cosmic::widget::{combo_box, segmented_button};
use cosmic_protocol::SelectionItem;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct ComboBoxOption {
    pub id: u64,
    text: String,
}

impl fmt::Display for ComboBoxOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[derive(Clone, Default)]
pub(super) struct ComboBoxState(Rc<combo_box::State<ComboBoxOption>>);

impl ComboBoxState {
    pub(super) fn set_options(&mut self, items: &[SelectionItem]) {
        let options = self.0.options();
        if options.len() == items.len()
            && options
                .iter()
                .zip(items)
                .all(|(option, item)| option.id == item.id && option.text == item.text)
        {
            return;
        }

        // Replace the handle on the staged node. The old view state stays intact if the batch rejects.
        self.0 = Rc::new(combo_box::State::new(
            items
                .iter()
                .map(|item| ComboBoxOption {
                    id: item.id,
                    text: item.text.clone(),
                })
                .collect(),
        ));
    }
}

#[derive(Default)]
pub(super) struct SegmentedButtonState {
    model: segmented_button::SingleSelectModel,
    entities: HashMap<u64, segmented_button::Entity>,
}

impl SegmentedButtonState {
    fn matches(&self, selected_id: u64, items: &[SelectionItem]) -> bool {
        self.model.active_data::<u64>().copied().unwrap_or_default() == selected_id
            && self.model.len() == items.len()
            && self.model.iter().zip(items).all(|(entity, item)| {
                self.entities.get(&item.id) == Some(&entity)
                    && self.model.text(entity) == Some(item.text.as_str())
            })
    }

    fn update(&mut self, selected_id: u64, items: &[SelectionItem]) {
        let retained: HashSet<_> = items.iter().map(|item| item.id).collect();
        self.entities.retain(|id, entity| {
            if retained.contains(id) {
                true
            } else {
                self.model.remove(*entity);
                false
            }
        });

        for (index, item) in items.iter().enumerate() {
            let entity = *self
                .entities
                .entry(item.id)
                .or_insert_with(|| self.model.insert().data(item.id).id());
            if self.model.text(entity) != Some(item.text.as_str()) {
                self.model.text_set(entity, item.text.clone());
            }
            self.model.position_set(entity, index as u16);
        }

        if let Some(&active) = self.entities.get(&selected_id) {
            self.model.activate(active);
        } else {
            let active = self.model.active();
            segmented_button::Selectable::deactivate(&mut self.model, active);
        }
    }
}

fn selection_value(value: Option<&Value>) -> (u64, &[SelectionItem]) {
    match value {
        Some(Value::Selection { selected_id, items }) => (*selected_id, items),
        _ => (0, &[]),
    }
}

impl Node {
    pub fn selection(&self) -> (u64, &[SelectionItem]) {
        selection_value(self.value(Property::SelectionState))
    }

    pub fn combo_box_state(&self) -> Option<&combo_box::State<ComboBoxOption>> {
        self.combo_box.as_ref().map(|state| state.0.as_ref())
    }

    pub fn segmented_model(&self) -> Option<&segmented_button::SingleSelectModel> {
        self.segmented_button.as_ref().map(|state| &state.model)
    }

    pub fn segmented_vertical(&self) -> bool {
        matches!(self.value(Property::Orientation), Some(Value::Enum16(0)))
    }

    pub fn sync_segmented_button(&mut self) {
        let Some(cache) = &mut self.segmented_button else {
            return;
        };
        let value = self
            .properties
            .iter()
            .find_map(|(property, value)| (*property == Property::SelectionState).then_some(value));
        let (selected_id, items) = selection_value(value);
        if cache.matches(selected_id, items) {
            return;
        }

        // Ordinary updates have exclusive access after the staged tree replaces the old tree.
        // If a snapshot still shares the cache, rebuild without mutating that snapshot.
        if Rc::get_mut(cache).is_none() {
            *cache = Rc::default();
        }
        Rc::get_mut(cache).unwrap().update(selected_id, items);
    }
}

impl Tree {
    pub fn edit_selection(&mut self, widget_id: u64, item_id: u64) -> bool {
        let Some(node) = self.nodes.get_mut(&widget_id) else {
            return false;
        };
        if matches!(
            node.kind,
            WidgetKind::TableView | WidgetKind::CompactTableView
        ) {
            return node.select_table_row(item_id);
        }
        if !matches!(
            node.kind,
            WidgetKind::Dropdown
                | WidgetKind::RadioGroup
                | WidgetKind::ComboBox
                | WidgetKind::SegmentedButton
                | WidgetKind::NavBar
                | WidgetKind::GroupedDropdown
        ) || item_id == 0
        {
            return false;
        }
        let Some((_, Value::Selection { selected_id, items })) = node
            .properties
            .iter_mut()
            .find(|(property, _)| *property == Property::SelectionState)
        else {
            return false;
        };
        if *selected_id == item_id || !items.iter().any(|item| item.id == item_id) {
            return false;
        }
        *selected_id = item_id;
        node.sync_segmented_button();
        node.sync_grouped_dropdown(self.revision);
        true
    }
}
