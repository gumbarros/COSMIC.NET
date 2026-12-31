use super::{CodecError, Cursor, MAX_SELECTION_ITEMS, put_string, put_u16, valid_input_text};

const MAX_GROUPS: usize = 64;
const MAX_PAYLOAD: usize = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionGroup {
    pub item_count: u16,
    pub title: String,
}

pub(super) fn valid(groups: &[SelectionGroup]) -> bool {
    if groups.len() > MAX_GROUPS {
        return false;
    }
    let mut item_count = 0;
    let mut size = 2;
    for group in groups {
        if group.item_count == 0 || !valid_input_text(&group.title) {
            return false;
        }
        item_count += group.item_count as usize;
        size += 6 + group.title.len();
        if item_count > MAX_SELECTION_ITEMS || size > MAX_PAYLOAD {
            return false;
        }
    }
    true
}

pub(super) fn encode(groups: &[SelectionGroup], out: &mut Vec<u8>) -> Result<(), CodecError> {
    put_u16(out, groups.len() as u16);
    for group in groups {
        put_u16(out, group.item_count);
        put_string(out, &group.title)?;
    }
    Ok(())
}

pub(super) fn decode(cursor: &mut Cursor<'_>) -> Result<Vec<SelectionGroup>, CodecError> {
    if cursor.remaining() > MAX_PAYLOAD {
        return Err(CodecError::InvalidValue);
    }
    let count = cursor.u16()? as usize;
    if count > MAX_GROUPS || count > cursor.remaining() / 6 {
        return Err(CodecError::InvalidValue);
    }
    let mut groups = Vec::with_capacity(count);
    for _ in 0..count {
        groups.push(SelectionGroup {
            item_count: cursor.u16()?,
            title: cursor.string()?,
        });
    }
    Ok(groups)
}
