use super::{CodecError, Cursor, put_string, put_u16, put_u64, valid_input_text};
use std::collections::HashSet;

const MAX_ITEMS: usize = 128;
const MAX_DEPTH: usize = 8;
const MAX_LABEL: usize = 256;
const ITEM_HEADER: usize = 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItemKind {
    Command = 1,
    Folder = 2,
    Separator = 3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub id: u64,
    pub parent_id: u64,
    pub kind: MenuItemKind,
    pub enabled: bool,
    pub label: String,
}

pub(super) fn valid(items: &[MenuItem]) -> bool {
    if items.len() > MAX_ITEMS {
        return false;
    }

    let mut ids = HashSet::new();
    let mut empty_folders = HashSet::new();
    let mut ancestors = vec![0];
    for item in items {
        let Some(parent) = ancestors.iter().rposition(|id| *id == item.parent_id) else {
            return false;
        };
        ancestors.truncate(parent + 1);
        if ancestors.len() > MAX_DEPTH
            || item.id == 0
            || !ids.insert(item.id)
            || item.label.len() > MAX_LABEL
            || !valid_input_text(&item.label)
        {
            return false;
        }
        empty_folders.remove(&item.parent_id);

        match item.kind {
            MenuItemKind::Command if !item.label.is_empty() => {}
            MenuItemKind::Folder if item.enabled && !item.label.is_empty() => {
                empty_folders.insert(item.id);
                ancestors.push(item.id);
            }
            MenuItemKind::Separator if !item.enabled && item.label.is_empty() => {}
            _ => return false,
        }
    }
    empty_folders.is_empty()
}

pub(super) fn encode(items: &[MenuItem], out: &mut Vec<u8>) -> Result<(), CodecError> {
    put_u16(out, items.len() as u16);
    for item in items {
        put_u64(out, item.id);
        put_u64(out, item.parent_id);
        out.push(item.kind as u8);
        out.push(u8::from(item.enabled));
        put_string(out, &item.label)?;
    }
    Ok(())
}

pub(super) fn decode(cursor: &mut Cursor<'_>) -> Result<Vec<MenuItem>, CodecError> {
    let count = cursor.u16()? as usize;
    if count > MAX_ITEMS || count > cursor.remaining() / ITEM_HEADER {
        return Err(CodecError::InvalidValue);
    }
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cursor.u64()?;
        let parent_id = cursor.u64()?;
        let kind = match cursor.u8()? {
            1 => MenuItemKind::Command,
            2 => MenuItemKind::Folder,
            3 => MenuItemKind::Separator,
            _ => return Err(CodecError::InvalidValue),
        };
        let enabled = cursor.boolean()?;
        let label = cursor.string()?;
        if label.len() > MAX_LABEL {
            return Err(CodecError::InvalidValue);
        }
        items.push(MenuItem {
            id,
            parent_id,
            kind,
            enabled,
            label,
        });
    }
    Ok(items)
}
