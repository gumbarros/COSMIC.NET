use super::{CodecError, Cursor, MAX_STRING_LEN, put_string, put_u16, put_u32, put_u64};
use std::collections::HashSet;
use std::sync::Arc;

const MAX_COLUMNS: usize = 16;
const MAX_ROWS: usize = 256;
const MAX_PAYLOAD: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct TableColumn {
    pub id: u64,
    pub width: f32,
    pub title: String,
}

impl TableColumn {
    pub const MAX_TITLE_BYTES: usize = 128;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub id: u64,
    pub cells: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableData {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableValue {
    pub selected_id: u64,
    pub data: Arc<TableData>,
}

pub(super) fn valid(value: &TableValue) -> bool {
    let TableData { columns, rows } = value.data.as_ref();
    if columns.len() > MAX_COLUMNS
        || rows.len() > MAX_ROWS
        || (columns.is_empty() && !rows.is_empty())
    {
        return false;
    }

    let mut size = 12;
    let mut column_ids = HashSet::new();
    for column in columns {
        if column.id == 0
            || !column_ids.insert(column.id)
            || !(0.0..=32768.0).contains(&column.width)
            || column.title.len() > TableColumn::MAX_TITLE_BYTES
            || column.title.contains(['\0', '\r', '\n'])
        {
            return false;
        }
        size += 16 + column.title.len();
    }

    let mut row_ids = HashSet::new();
    for row in rows {
        if row.id == 0 || !row_ids.insert(row.id) || row.cells.len() != columns.len() {
            return false;
        }
        size += 8;
        for cell in &row.cells {
            if cell.len() > MAX_STRING_LEN || cell.contains('\0') {
                return false;
            }
            size += 4 + cell.len();
            if size > MAX_PAYLOAD {
                return false;
            }
        }
    }
    value.selected_id == 0 || row_ids.contains(&value.selected_id)
}

pub(super) fn encode(value: &TableValue, out: &mut Vec<u8>) -> Result<(), CodecError> {
    let TableData { columns, rows } = value.data.as_ref();
    put_u64(out, value.selected_id);
    put_u16(out, columns.len() as u16);
    put_u16(out, rows.len() as u16);
    for column in columns {
        put_u64(out, column.id);
        put_u32(out, column.width.to_bits());
        put_string(out, &column.title)?;
    }
    for row in rows {
        put_u64(out, row.id);
        for cell in &row.cells {
            put_string(out, cell)?;
        }
    }
    Ok(())
}

pub(super) fn decode(cursor: &mut Cursor<'_>) -> Result<TableValue, CodecError> {
    if cursor.remaining() > MAX_PAYLOAD {
        return Err(CodecError::InvalidValue);
    }
    let selected_id = cursor.u64()?;
    let column_count = usize::from(cursor.u16()?);
    let row_count = usize::from(cursor.u16()?);
    if column_count > MAX_COLUMNS
        || row_count > MAX_ROWS
        || (column_count == 0 && row_count != 0)
        || column_count * 16 + row_count * (8 + column_count * 4) > cursor.remaining()
    {
        return Err(CodecError::InvalidValue);
    }
    let mut columns = Vec::with_capacity(column_count);
    for _ in 0..column_count {
        columns.push(TableColumn {
            id: cursor.u64()?,
            width: f32::from_bits(cursor.u32()?),
            title: cursor.string()?,
        });
    }
    let mut rows = Vec::with_capacity(row_count);
    for _ in 0..row_count {
        let id = cursor.u64()?;
        let mut cells = Vec::with_capacity(column_count);
        for _ in 0..column_count {
            cells.push(cursor.string()?);
        }
        rows.push(TableRow { id, cells });
    }
    Ok(TableValue {
        selected_id,
        data: Arc::new(TableData { columns, rows }),
    })
}
