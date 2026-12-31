use super::{Node, Property, Value};
use cosmic::iced::Length;
use cosmic::widget::{Icon, table};
use cosmic_protocol::{TableColumn, TableRow, TableValue};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(crate) struct ColumnCategory {
    index: usize,
    width: f32,
    title_len: usize,
    // The pinned table trait requires a Copy category. Keep bounded heading bytes inline.
    title: [u8; TableColumn::MAX_TITLE_BYTES],
}

impl ColumnCategory {
    fn new(index: usize, column: &TableColumn) -> Self {
        let mut result = Self {
            index,
            width: column.width,
            title_len: column.title.len(),
            title: [0; TableColumn::MAX_TITLE_BYTES],
        };
        result.title[..result.title_len].copy_from_slice(column.title.as_bytes());
        result
    }
}

impl Default for ColumnCategory {
    fn default() -> Self {
        Self {
            index: 0,
            width: 0.0,
            title_len: 0,
            title: [0; TableColumn::MAX_TITLE_BYTES],
        }
    }
}

impl PartialEq for ColumnCategory {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

impl Eq for ColumnCategory {}

impl Hash for ColumnCategory {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
    }
}

impl fmt::Display for ColumnCategory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .write_str(std::str::from_utf8(&self.title[..self.title_len]).map_err(|_| fmt::Error)?)
    }
}

impl table::ItemCategory for ColumnCategory {
    fn width(&self) -> Length {
        if self.width == 0.0 {
            Length::Shrink
        } else {
            Length::Fixed(self.width)
        }
    }
}

pub(crate) struct TableItem(TableRow);

impl table::ItemInterface<ColumnCategory> for TableItem {
    fn get_icon(&self, _category: ColumnCategory) -> Option<Icon> {
        None
    }

    fn get_text(&self, category: ColumnCategory) -> Cow<'static, str> {
        Cow::Owned(self.0.cells[category.index].clone())
    }

    fn compare(&self, other: &Self, category: ColumnCategory) -> Ordering {
        self.0.cells[category.index].cmp(&other.0.cells[category.index])
    }
}

pub(super) struct TableReplica {
    layout: TableValue,
    native: table::SingleSelectModel<TableItem, ColumnCategory>,
    ids: Arc<HashMap<table::Entity, u64>>,
}

impl Default for TableReplica {
    fn default() -> Self {
        Self::new(TableValue::default())
    }
}

impl TableReplica {
    fn new(value: TableValue) -> Self {
        let columns = value
            .data
            .columns
            .iter()
            .enumerate()
            .map(|(index, column)| ColumnCategory::new(index, column))
            .collect();
        let mut native = table::SingleSelectModel::new(columns);
        let mut ids = HashMap::with_capacity(value.data.rows.len());
        for row in &value.data.rows {
            let entity = native.insert(TableItem(row.clone())).id();
            ids.insert(entity, row.id);
            if row.id == value.selected_id {
                native.activate(entity);
            }
        }
        Self {
            layout: value,
            native,
            ids: Arc::new(ids),
        }
    }

    fn select(&mut self, selected_id: u64) {
        if let Some((&entity, _)) = self.ids.iter().find(|(_, id)| **id == selected_id) {
            self.native.activate(entity);
        } else {
            self.native.deactivate();
        }
        self.layout.selected_id = selected_id;
    }
}

impl Node {
    pub(crate) fn table_model(
        &self,
    ) -> Option<&table::SingleSelectModel<TableItem, ColumnCategory>> {
        self.table.as_ref().map(|replica| &replica.native)
    }

    pub(crate) fn table_row_ids(&self) -> Option<Arc<HashMap<table::Entity, u64>>> {
        self.table.as_ref().map(|replica| Arc::clone(&replica.ids))
    }

    pub(super) fn sync_table(&mut self) {
        let Some(replica) = &self.table else { return };
        let Some(Value::Table(value)) = self.value(Property::TableState) else {
            return;
        };
        if replica.layout == *value {
            return;
        }

        let data_unchanged = replica.layout.data == value.data;
        let value = value.clone();
        if data_unchanged && let Some(replica) = self.table.as_mut().and_then(Rc::get_mut) {
            replica.select(value.selected_id);
        } else {
            self.table = Some(Rc::new(TableReplica::new(value)));
        }
    }

    pub(super) fn select_table_row(&mut self, id: u64) -> bool {
        let Some((_, Value::Table(value))) = self
            .properties
            .iter_mut()
            .find(|(property, _)| *property == Property::TableState)
        else {
            return false;
        };
        if id == 0 || id == value.selected_id || !value.data.rows.iter().any(|row| row.id == id) {
            return false;
        }
        value.selected_id = id;
        self.sync_table();
        true
    }
}
