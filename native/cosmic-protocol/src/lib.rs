#![forbid(unsafe_code)]

//! Dependency-free codec for the Cosmic wire protocol v0.5.

use core::fmt;
use std::collections::HashSet;
use std::sync::Arc;

mod calendar_date;
pub use calendar_date::CalendarDate;
mod control_ids;
pub use control_ids::{Property, WidgetKind};
mod drawing;
pub use drawing::{DrawingGeometry, DrawingShape};
mod menu;
pub use menu::{MenuItem, MenuItemKind};
mod selection_groups;
pub use selection_groups::SelectionGroup;
mod table;
pub use table::{TableColumn, TableData, TableRow, TableValue};

pub const MAGIC: [u8; 4] = *b"CSUI";
pub const VERSION_BYTES: [u8; 4] = [0, 0, 5, 0];
pub const HEADER_LEN: usize = 32;
pub const MAX_FRAME_LEN: usize = 1024 * 1024;
pub const MAX_RECORDS: usize = 4096;
pub const MAX_NODES: usize = 10_000;
pub const MAX_DEPTH: usize = 128;
pub const MAX_STRING_LEN: usize = 16 * 1024;
pub const MAX_SELECTION_ITEMS: usize = 256;
pub const MAX_SELECTION_PAYLOAD: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub kind: FrameKind,
    pub sequence: u64,
    pub revision: u64,
    pub records: Vec<Record>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    Batch,
    Event,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    Create {
        id: u64,
        widget: WidgetKind,
    },
    Set {
        id: u64,
        property: Property,
        value: Value,
    },
    Insert {
        parent: u64,
        child: u64,
        index: u32,
    },
    DeleteSubtree {
        id: u64,
    },
    SetRoot {
        id: u64,
    },
    Move {
        child: u64,
        index: u32,
    },
    Ready,
    Ack {
        batch_sequence: u64,
    },
    Reject {
        batch_sequence: u64,
        status: i32,
        message: String,
    },
    Click {
        widget_id: u64,
    },
    TextChanged {
        widget_id: u64,
        text: String,
    },
    EditorTextChanged {
        widget_id: u64,
        text: String,
    },
    ColorChanged {
        widget_id: u64,
        color: [u8; 3],
    },
    ToastDismissed {
        widget_id: u64,
        toast_id: u64,
    },
    DragStateChanged {
        widget_id: u64,
        phase: u16,
    },
    TextDropped {
        widget_id: u64,
        text: String,
    },
    ReorderRequested {
        widget_id: u64,
        child_order: Vec<u64>,
    },
    SliderChanged {
        widget_id: u64,
        value: f32,
    },
    PaneResized {
        widget_id: u64,
        ratio: f32,
    },
    RectangleChanged {
        widget_id: u64,
        bounds: RectangleBounds,
    },
    SelectionChanged {
        widget_id: u64,
        item_id: u64,
    },
    MenuInvoked {
        widget_id: u64,
        command_id: u64,
    },
    CalendarDateChanged {
        widget_id: u64,
        date: CalendarDate,
    },
    CheckedChanged {
        widget_id: u64,
        is_checked: bool,
    },
    Wake,
    CloseRequested,
    Closed,
    Fatal {
        status: i32,
        message: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectangleBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectangleBounds {
    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.width >= 0.0
            && self.height.is_finite()
            && self.height >= 0.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    String(String),
    Bool(bool),
    Float32(f32),
    Enum16(u16),
    Selection {
        selected_id: u64,
        items: Vec<SelectionItem>,
    },
    Drawing(Arc<[DrawingShape]>),
    Date(CalendarDate),
    Toast {
        id: u64,
        text: String,
    },
    RgbColor([u8; 3]),
    SelectionGroups(Vec<SelectionGroup>),
    Menu(Arc<[MenuItem]>),
    Table(TableValue),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionItem {
    pub id: u64,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecError {
    Truncated,
    BadMagic,
    UnsupportedVersion,
    InvalidKind,
    InvalidFlags,
    LengthMismatch,
    InvalidSequence,
    EmptyRecords,
    TooManyRecords,
    RecordLimit,
    UnknownOpcode,
    InvalidRecordFlags,
    InvalidRecordSize,
    UnknownWidget,
    UnknownProperty,
    UnknownValueType,
    InvalidValue,
    InvalidUtf8,
    StringTooLong,
    TrailingBytes,
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CodecError {}

pub fn encode(frame: &Frame) -> Result<Vec<u8>, CodecError> {
    if frame.sequence == 0 {
        return Err(CodecError::InvalidSequence);
    }
    validate_records(frame.kind, &frame.records)?;
    let mut payload = Vec::new();
    for record in &frame.records {
        let mut encoded = Vec::new();
        encode_record(record, &mut encoded)?;
        if payload.len() + encoded.len() > MAX_FRAME_LEN - HEADER_LEN {
            return Err(CodecError::RecordLimit);
        }
        payload.extend_from_slice(&encoded);
    }
    let len = HEADER_LEN + payload.len();
    let mut out = Vec::with_capacity(len);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION_BYTES);
    put_u16(
        &mut out,
        match frame.kind {
            FrameKind::Batch => 1,
            FrameKind::Event => 2,
        },
    );
    put_u16(&mut out, 0);
    put_u32(&mut out, payload.len() as u32);
    put_u64(&mut out, frame.sequence);
    put_u64(&mut out, frame.revision);
    out.extend_from_slice(&payload);
    Ok(out)
}

pub fn decode(bytes: &[u8]) -> Result<Frame, CodecError> {
    if bytes.len() < HEADER_LEN {
        return Err(CodecError::Truncated);
    }
    if bytes[..4] != MAGIC {
        return Err(CodecError::BadMagic);
    }
    let mut c = Cursor::new(&bytes[4..HEADER_LEN]);
    if c.take(4)? != VERSION_BYTES {
        return Err(CodecError::UnsupportedVersion);
    }
    let kind = match c.u16()? {
        1 => FrameKind::Batch,
        2 => FrameKind::Event,
        _ => return Err(CodecError::InvalidKind),
    };
    if c.u16()? != 0 {
        return Err(CodecError::InvalidFlags);
    }
    let payload_len = c.u32()? as usize;
    let sequence = c.u64()?;
    let revision = c.u64()?;
    if sequence == 0 {
        return Err(CodecError::InvalidSequence);
    }
    if bytes.len()
        != HEADER_LEN
            .checked_add(payload_len)
            .ok_or(CodecError::LengthMismatch)?
    {
        return Err(CodecError::LengthMismatch);
    }
    if bytes.len() > MAX_FRAME_LEN {
        return Err(CodecError::RecordLimit);
    }
    let record_limit = match kind {
        FrameKind::Batch => MAX_RECORDS,
        FrameKind::Event => 1,
    };
    let mut payload = Cursor::new(&bytes[HEADER_LEN..]);
    let mut records = Vec::new();
    while !payload.is_empty() {
        if records.len() == record_limit {
            return Err(CodecError::TooManyRecords);
        }
        let opcode = payload.u16()?;
        let flags = payload.u16()?;
        if flags != 0 {
            return Err(CodecError::InvalidRecordFlags);
        }
        let size = payload.u32()? as usize;
        let body = payload.take(size)?;
        records.push(decode_record(opcode, body)?);
    }
    validate_records(kind, &records)?;
    Ok(Frame {
        kind,
        sequence,
        revision,
        records,
    })
}

fn validate_records(kind: FrameKind, records: &[Record]) -> Result<(), CodecError> {
    if records.is_empty() {
        return Err(CodecError::EmptyRecords);
    }
    if records.len() > MAX_RECORDS {
        return Err(CodecError::TooManyRecords);
    }
    match kind {
        FrameKind::Event if records.len() != 1 || !records[0].is_event() => {
            Err(CodecError::InvalidValue)
        }
        FrameKind::Batch if records.iter().any(Record::is_event) => Err(CodecError::InvalidValue),
        FrameKind::Event => Ok(()),
        FrameKind::Batch => Ok(()),
    }
}

impl Record {
    fn is_event(&self) -> bool {
        matches!(
            self,
            Self::Ready
                | Self::Ack { .. }
                | Self::Reject { .. }
                | Self::Click { .. }
                | Self::TextChanged { .. }
                | Self::EditorTextChanged { .. }
                | Self::ToastDismissed { .. }
                | Self::DragStateChanged { .. }
                | Self::TextDropped { .. }
                | Self::ReorderRequested { .. }
                | Self::ColorChanged { .. }
                | Self::CheckedChanged { .. }
                | Self::SliderChanged { .. }
                | Self::PaneResized { .. }
                | Self::RectangleChanged { .. }
                | Self::SelectionChanged { .. }
                | Self::MenuInvoked { .. }
                | Self::CalendarDateChanged { .. }
                | Self::Wake
                | Self::CloseRequested
                | Self::Closed
                | Self::Fatal { .. }
        )
    }
}

fn encode_record(r: &Record, out: &mut Vec<u8>) -> Result<(), CodecError> {
    let mut b = Vec::new();
    let opcode = match r {
        Record::Create { id, widget } => {
            if *id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *id);
            put_u16(&mut b, *widget as u16);
            1
        }
        Record::Set {
            id,
            property,
            value,
        } => {
            if *id == 0 {
                return Err(CodecError::InvalidValue);
            }
            validate_property_value(*property, value)?;
            put_u64(&mut b, *id);
            put_u16(&mut b, *property as u16);
            encode_value(value, &mut b)?;
            2
        }
        Record::Insert {
            parent,
            child,
            index,
        } => {
            if *parent == 0 || *child == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *parent);
            put_u64(&mut b, *child);
            put_u32(&mut b, *index);
            3
        }
        Record::DeleteSubtree { id } => {
            if *id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *id);
            4
        }
        Record::SetRoot { id } => {
            if *id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *id);
            5
        }
        Record::Move { child, index } => {
            if *child == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *child);
            put_u32(&mut b, *index);
            6
        }
        Record::Ready => 0x100,
        Record::Ack { batch_sequence } => {
            if *batch_sequence == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *batch_sequence);
            0x101
        }
        Record::Reject {
            batch_sequence,
            status,
            message,
        } => {
            if *batch_sequence == 0 || *status >= 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *batch_sequence);
            put_i32(&mut b, *status);
            put_string(&mut b, message)?;
            0x102
        }
        Record::Click { widget_id } => {
            if *widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            0x103
        }
        Record::TextChanged { widget_id, text } => {
            if *widget_id == 0 || !valid_input_text(text) {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_string(&mut b, text)?;
            0x108
        }
        Record::EditorTextChanged { widget_id, text } => {
            if *widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_string(&mut b, text)?;
            0x10E
        }
        Record::ColorChanged { widget_id, color } => {
            if *widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            b.extend_from_slice(color);
            0x110
        }
        Record::ToastDismissed {
            widget_id,
            toast_id,
        } => {
            if *widget_id == 0 || *toast_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u64(&mut b, *toast_id);
            0x10F
        }
        Record::DragStateChanged { widget_id, phase } => {
            if *widget_id == 0 || !(1..=3).contains(phase) {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u16(&mut b, *phase);
            0x11A
        }
        Record::TextDropped { widget_id, text } => {
            if *widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_string(&mut b, text)?;
            0x11B
        }
        Record::ReorderRequested {
            widget_id,
            child_order,
        } => {
            if *widget_id == 0 || !valid_child_order(child_order) {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u16(&mut b, child_order.len() as u16);
            for &id in child_order {
                put_u64(&mut b, id);
            }
            0x11C
        }
        Record::CheckedChanged {
            widget_id,
            is_checked,
        } => {
            if *widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            b.push(u8::from(*is_checked));
            0x109
        }
        Record::SliderChanged { widget_id, value } => {
            if *widget_id == 0 || !valid_fraction(*value) {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u32(&mut b, value.to_bits());
            0x10A
        }
        Record::PaneResized { widget_id, ratio } => {
            if *widget_id == 0 || !valid_fraction(*ratio) {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u32(&mut b, ratio.to_bits());
            0x114
        }
        Record::RectangleChanged { widget_id, bounds } => {
            if *widget_id == 0 || !bounds.is_valid() {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            for coordinate in [bounds.x, bounds.y, bounds.width, bounds.height] {
                put_u32(&mut b, coordinate.to_bits());
            }
            0x115
        }
        Record::SelectionChanged { widget_id, item_id } => {
            if *widget_id == 0 || *item_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u64(&mut b, *item_id);
            0x10B
        }
        Record::MenuInvoked {
            widget_id,
            command_id,
        } => {
            if *widget_id == 0 || *command_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            put_u64(&mut b, *command_id);
            0x10D
        }
        Record::CalendarDateChanged { widget_id, date } => {
            if *widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            put_u64(&mut b, *widget_id);
            calendar_date::encode(&mut b, *date);
            0x10C
        }
        Record::Wake => 0x104,
        Record::CloseRequested => 0x105,
        Record::Closed => 0x106,
        Record::Fatal { status, message } => {
            put_i32(&mut b, *status);
            put_string(&mut b, message)?;
            0x107
        }
    };
    put_u16(out, opcode);
    put_u16(out, 0);
    put_u32(out, b.len() as u32);
    out.extend_from_slice(&b);
    Ok(())
}

fn encode_value(value: &Value, out: &mut Vec<u8>) -> Result<(), CodecError> {
    match value {
        Value::String(s) => {
            put_u16(out, 1);
            put_string(out, s)
        }
        Value::Bool(v) => {
            put_u16(out, 2);
            out.push(u8::from(*v));
            Ok(())
        }
        Value::Float32(v) if v.is_finite() => {
            put_u16(out, 3);
            put_u32(out, v.to_bits());
            Ok(())
        }
        Value::Float32(_) => Err(CodecError::InvalidValue),
        Value::Enum16(v) => {
            put_u16(out, 4);
            put_u16(out, *v);
            Ok(())
        }
        Value::Selection { selected_id, items } => {
            put_u16(out, 5);
            put_u64(out, *selected_id);
            put_u32(out, items.len() as u32);
            for item in items {
                put_u64(out, item.id);
                put_string(out, &item.text)?;
            }
            Ok(())
        }
        Value::Drawing(shapes) => {
            put_u16(out, 6);
            drawing::encode_drawing(out, shapes);
            Ok(())
        }
        Value::Date(date) => {
            put_u16(out, 7);
            calendar_date::encode(out, *date);
            Ok(())
        }
        Value::RgbColor(color) => {
            put_u16(out, 12);
            out.extend_from_slice(color);
            Ok(())
        }
        Value::Toast { id, text } => {
            put_u16(out, 11);
            put_u64(out, *id);
            put_string(out, text)
        }
        Value::SelectionGroups(groups) => {
            put_u16(out, 8);
            selection_groups::encode(groups, out)
        }
        Value::Menu(items) => {
            put_u16(out, 9);
            menu::encode(items, out)
        }
        Value::Table(value) => {
            put_u16(out, 10);
            table::encode(value, out)
        }
    }
}

fn decode_record(op: u16, body: &[u8]) -> Result<Record, CodecError> {
    let mut c = Cursor::new(body);
    let r = match op {
        1 => {
            let id = c.u64()?;
            if id == 0 {
                return Err(CodecError::InvalidValue);
            }
            let widget = WidgetKind::from_wire(c.u16()?)?;
            Record::Create { id, widget }
        }
        2 => {
            let id = c.u64()?;
            if id == 0 {
                return Err(CodecError::InvalidValue);
            }
            let property = Property::from_wire(c.u16()?)?;
            let value = decode_value(&mut c)?;
            validate_property_value(property, &value)?;
            Record::Set {
                id,
                property,
                value,
            }
        }
        3 => {
            let parent = c.u64()?;
            let child = c.u64()?;
            let index = c.u32()?;
            if parent == 0 || child == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::Insert {
                parent,
                child,
                index,
            }
        }
        4 => {
            let id = c.u64()?;
            if id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::DeleteSubtree { id }
        }
        5 => {
            let id = c.u64()?;
            if id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::SetRoot { id }
        }
        6 => {
            let child = c.u64()?;
            let index = c.u32()?;
            if child == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::Move { child, index }
        }
        0x100 => Record::Ready,
        0x101 => {
            let batch_sequence = c.u64()?;
            if batch_sequence == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::Ack { batch_sequence }
        }
        0x102 => {
            let batch_sequence = c.u64()?;
            let status = c.i32()?;
            let message = c.string()?;
            if batch_sequence == 0 || status >= 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::Reject {
                batch_sequence,
                status,
                message,
            }
        }
        0x103 => {
            let widget_id = c.u64()?;
            if widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::Click { widget_id }
        }
        0x108 => {
            let widget_id = c.u64()?;
            let text = c.string()?;
            if widget_id == 0 || !valid_input_text(&text) {
                return Err(CodecError::InvalidValue);
            }
            Record::TextChanged { widget_id, text }
        }
        0x10E => {
            let widget_id = c.u64()?;
            if widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::EditorTextChanged {
                widget_id,
                text: c.string()?,
            }
        }
        0x110 => {
            let widget_id = c.u64()?;
            if widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::ColorChanged {
                widget_id,
                color: [c.u8()?, c.u8()?, c.u8()?],
            }
        }
        0x10F => {
            let widget_id = c.u64()?;
            let toast_id = c.u64()?;
            if widget_id == 0 || toast_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::ToastDismissed {
                widget_id,
                toast_id,
            }
        }
        0x11A => {
            let widget_id = c.u64()?;
            let phase = c.u16()?;
            if widget_id == 0 || !(1..=3).contains(&phase) {
                return Err(CodecError::InvalidValue);
            }
            Record::DragStateChanged { widget_id, phase }
        }
        0x11B => {
            let widget_id = c.u64()?;
            if widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::TextDropped {
                widget_id,
                text: c.string()?,
            }
        }
        0x11C => {
            let widget_id = c.u64()?;
            let count = usize::from(c.u16()?);
            if widget_id == 0 || !(2..=MAX_NODES).contains(&count) {
                return Err(CodecError::InvalidValue);
            }
            let mut ids = Cursor::new(c.take(count * size_of::<u64>())?);
            let child_order = (0..count)
                .map(|_| ids.u64())
                .collect::<Result<Vec<_>, _>>()?;
            if !valid_child_order(&child_order) {
                return Err(CodecError::InvalidValue);
            }
            Record::ReorderRequested {
                widget_id,
                child_order,
            }
        }
        0x109 => {
            let widget_id = c.u64()?;
            if widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::CheckedChanged {
                widget_id,
                is_checked: c.boolean()?,
            }
        }
        0x10A => {
            let widget_id = c.u64()?;
            let value = f32::from_bits(c.u32()?);
            if widget_id == 0 || !valid_fraction(value) {
                return Err(CodecError::InvalidValue);
            }
            Record::SliderChanged { widget_id, value }
        }
        0x114 => {
            let widget_id = c.u64()?;
            let ratio = f32::from_bits(c.u32()?);
            if widget_id == 0 || !valid_fraction(ratio) {
                return Err(CodecError::InvalidValue);
            }
            Record::PaneResized { widget_id, ratio }
        }
        0x115 => {
            let widget_id = c.u64()?;
            let bounds = RectangleBounds {
                x: f32::from_bits(c.u32()?),
                y: f32::from_bits(c.u32()?),
                width: f32::from_bits(c.u32()?),
                height: f32::from_bits(c.u32()?),
            };
            if widget_id == 0 || !bounds.is_valid() {
                return Err(CodecError::InvalidValue);
            }
            Record::RectangleChanged { widget_id, bounds }
        }
        0x10B => {
            let widget_id = c.u64()?;
            let item_id = c.u64()?;
            if widget_id == 0 || item_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::SelectionChanged { widget_id, item_id }
        }
        0x10D => {
            let widget_id = c.u64()?;
            let command_id = c.u64()?;
            if widget_id == 0 || command_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::MenuInvoked {
                widget_id,
                command_id,
            }
        }
        0x10C => {
            let widget_id = c.u64()?;
            if widget_id == 0 {
                return Err(CodecError::InvalidValue);
            }
            Record::CalendarDateChanged {
                widget_id,
                date: calendar_date::decode(&mut c)?,
            }
        }
        0x104 => Record::Wake,
        0x105 => Record::CloseRequested,
        0x106 => Record::Closed,
        0x107 => Record::Fatal {
            status: c.i32()?,
            message: c.string()?,
        },
        _ => return Err(CodecError::UnknownOpcode),
    };
    if !c.is_empty() {
        return Err(CodecError::InvalidRecordSize);
    }
    Ok(r)
}

fn decode_value(c: &mut Cursor<'_>) -> Result<Value, CodecError> {
    match c.u16()? {
        1 => Ok(Value::String(c.string()?)),
        2 => Ok(Value::Bool(c.boolean()?)),
        3 => {
            let v = f32::from_bits(c.u32()?);
            if v.is_finite() {
                Ok(Value::Float32(v))
            } else {
                Err(CodecError::InvalidValue)
            }
        }
        4 => Ok(Value::Enum16(c.u16()?)),
        5 => decode_selection(c),
        6 => drawing::decode_drawing(c),
        7 => Ok(Value::Date(calendar_date::decode(c)?)),
        12 => Ok(Value::RgbColor([c.u8()?, c.u8()?, c.u8()?])),
        11 => Ok(Value::Toast {
            id: c.u64()?,
            text: c.string()?,
        }),
        8 => Ok(Value::SelectionGroups(selection_groups::decode(c)?)),
        9 => Ok(Value::Menu(menu::decode(c)?.into())),
        10 => Ok(Value::Table(table::decode(c)?)),
        _ => Err(CodecError::UnknownValueType),
    }
}

fn decode_selection(c: &mut Cursor<'_>) -> Result<Value, CodecError> {
    if c.remaining() > MAX_SELECTION_PAYLOAD {
        return Err(CodecError::InvalidValue);
    }
    let selected_id = c.u64()?;
    let count = c.u32()? as usize;
    if count > MAX_SELECTION_ITEMS || count > c.remaining() / 12 {
        return Err(CodecError::InvalidValue);
    }
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(SelectionItem {
            id: c.u64()?,
            text: c.string()?,
        });
    }
    Ok(Value::Selection { selected_id, items })
}

pub fn valid_input_text(text: &str) -> bool {
    text.len() <= MAX_STRING_LEN && !text.contains(['\0', '\r', '\n'])
}

pub fn valid_fraction(value: f32) -> bool {
    (0.0..=1.0).contains(&value)
}

fn valid_child_order(order: &[u64]) -> bool {
    if !(2..=MAX_NODES).contains(&order.len()) {
        return false;
    }
    let mut unique = HashSet::with_capacity(order.len());
    order.iter().all(|&id| id != 0 && unique.insert(id))
}

fn validate_property_value(property: Property, value: &Value) -> Result<(), CodecError> {
    let valid = match (property, value) {
        (
            Property::Title
            | Property::Text
            | Property::IconName
            | Property::ImageSource
            | Property::ShowMoreText
            | Property::ShowLessText
            | Property::ClearAllText
            | Property::EditorText
            | Property::DragText,
            Value::String(_),
        ) => true,
        (Property::InitialText | Property::Placeholder, Value::String(text)) => {
            valid_input_text(text)
        }
        (Property::IsEnabled | Property::IsChecked | Property::IsModal, Value::Bool(_)) => true,
        (
            Property::Width
            | Property::Height
            | Property::AspectRatio
            | Property::Breakpoint
            | Property::MaxWidth
            | Property::MaxHeight,
            Value::Float32(v),
        ) => *v > 0.0 && *v <= 32768.0,
        (Property::Spacing | Property::Padding, Value::Float32(v)) => *v >= 0.0 && *v <= 4096.0,
        (Property::Progress | Property::SliderValue | Property::PaneRatio, Value::Float32(v)) => {
            valid_fraction(*v)
        }
        (Property::FontSize, Value::Float32(v)) => *v > 0.0 && *v <= 512.0,
        (Property::Orientation, Value::Enum16(v)) => *v <= 1,
        (Property::GridColumns, Value::Enum16(v)) => (1..=10_000).contains(v),
        (Property::ThemeLayer, Value::Enum16(v)) => *v <= 2,
        (Property::DialogActions, Value::Enum16(v)) => *v <= 3,
        (Property::SelectionState, Value::Selection { selected_id, items }) => {
            valid_selection(*selected_id, items)
        }
        (Property::Drawing, Value::Drawing(shapes)) => drawing::valid_drawing(shapes),
        (Property::CalendarDate, Value::Date(_)) => true,
        (Property::Color, Value::RgbColor(_)) => true,
        (Property::ToastState, Value::Toast { id, text }) => (*id == 0) == text.is_empty(),
        (Property::SelectionGroups, Value::SelectionGroups(groups)) => {
            selection_groups::valid(groups)
        }
        (Property::MenuItems, Value::Menu(items)) => menu::valid(items),
        (Property::TableState, Value::Table(value)) => table::valid(value),
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(CodecError::InvalidValue)
    }
}

fn valid_selection(selected_id: u64, items: &[SelectionItem]) -> bool {
    if items.len() > MAX_SELECTION_ITEMS {
        return false;
    }
    let mut ids = HashSet::with_capacity(items.len());
    let mut size = 12;
    for item in items {
        if item.id == 0 || !ids.insert(item.id) || !valid_input_text(&item.text) {
            return false;
        }
        size += 12 + item.text.len();
        if size > MAX_SELECTION_PAYLOAD {
            return false;
        }
    }
    selected_id == 0 || ids.contains(&selected_id)
}

fn put_string(out: &mut Vec<u8>, s: &str) -> Result<(), CodecError> {
    let b = s.as_bytes();
    if b.len() > MAX_STRING_LEN {
        return Err(CodecError::StringTooLong);
    }
    if b.contains(&0) {
        return Err(CodecError::InvalidValue);
    }
    put_u32(out, b.len() as u32);
    out.extend_from_slice(b);
    Ok(())
}
fn put_u16(o: &mut Vec<u8>, v: u16) {
    o.extend_from_slice(&v.to_le_bytes())
}
fn put_u32(o: &mut Vec<u8>, v: u32) {
    o.extend_from_slice(&v.to_le_bytes())
}
fn put_u64(o: &mut Vec<u8>, v: u64) {
    o.extend_from_slice(&v.to_le_bytes())
}
fn put_i32(o: &mut Vec<u8>, v: i32) {
    o.extend_from_slice(&v.to_le_bytes())
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }
    fn is_empty(&self) -> bool {
        self.remaining() == 0
    }
    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], CodecError> {
        let end = self.pos.checked_add(n).ok_or(CodecError::LengthMismatch)?;
        if end > self.bytes.len() {
            return Err(CodecError::Truncated);
        }
        let b = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(b)
    }
    fn boolean(&mut self) -> Result<bool, CodecError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(CodecError::InvalidValue),
        }
    }

    fn u8(&mut self) -> Result<u8, CodecError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, CodecError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, CodecError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, CodecError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32, CodecError> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn string(&mut self) -> Result<String, CodecError> {
        let n = self.u32()? as usize;
        if n > MAX_STRING_LEN {
            return Err(CodecError::StringTooLong);
        }
        let b = self.take(n)?;
        if b.contains(&0) {
            return Err(CodecError::InvalidValue);
        }
        core::str::from_utf8(b)
            .map(str::to_owned)
            .map_err(|_| CodecError::InvalidUtf8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_records_roundtrip() {
        let records = vec![
            Record::Create {
                id: 1,
                widget: WidgetKind::Window,
            },
            Record::Set {
                id: 1,
                property: Property::Title,
                value: Value::String("hello".into()),
            },
            Record::Set {
                id: 1,
                property: Property::Width,
                value: Value::Float32(460.0),
            },
            Record::Set {
                id: 1,
                property: Property::IsEnabled,
                value: Value::Bool(true),
            },
            Record::Set {
                id: 1,
                property: Property::Orientation,
                value: Value::Enum16(1),
            },
            Record::Insert {
                parent: 1,
                child: 2,
                index: 0,
            },
            Record::DeleteSubtree { id: 2 },
            Record::SetRoot { id: 1 },
            Record::Move { child: 2, index: 1 },
        ];
        let frame = Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records,
        };
        assert_eq!(decode(&encode(&frame).unwrap()).unwrap(), frame);
        for event in [
            Record::Ready,
            Record::Ack { batch_sequence: 1 },
            Record::Reject {
                batch_sequence: 2,
                status: -3,
                message: "bad".into(),
            },
            Record::Click { widget_id: 4 },
            Record::Wake,
            Record::CloseRequested,
            Record::Closed,
            Record::Fatal {
                status: -1,
                message: "oops".into(),
            },
        ] {
            let f = Frame {
                kind: FrameKind::Event,
                sequence: 1,
                revision: 0,
                records: vec![event],
            };
            assert_eq!(decode(&encode(&f).unwrap()).unwrap(), f);
        }
    }
    #[test]
    fn rejects_invalid_values_and_trailing() {
        let f = Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records: vec![Record::Set {
                id: 1,
                property: Property::Spacing,
                value: Value::Float32(f32::NAN),
            }],
        };
        assert_eq!(encode(&f), Err(CodecError::InvalidValue));
        let f = Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records: vec![Record::Set {
                id: 1,
                property: Property::Text,
                value: Value::String("x".into()),
            }],
        };
        let mut b = encode(&f).unwrap();
        b.push(0);
        assert_eq!(decode(&b), Err(CodecError::LengthMismatch));
    }
}
