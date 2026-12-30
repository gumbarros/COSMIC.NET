#![forbid(unsafe_code)]

//! Dependency-free codec for the Cosmic wire protocol v0.4.

use core::fmt;

mod control_ids;
pub use control_ids::{Property, WidgetKind};

pub const MAGIC: [u8; 4] = *b"CSUI";
pub const VERSION_BYTES: [u8; 4] = [0, 0, 4, 0];
pub const HEADER_LEN: usize = 32;
pub const MAX_FRAME_LEN: usize = 1024 * 1024;
pub const MAX_RECORDS: usize = 4096;
pub const MAX_NODES: usize = 10_000;
pub const MAX_DEPTH: usize = 128;
pub const MAX_STRING_LEN: usize = 16 * 1024;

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
    SliderChanged {
        widget_id: u64,
        value: f32,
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

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    String(String),
    Bool(bool),
    Float32(f32),
    Enum16(u16),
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
                | Self::CheckedChanged { .. }
                | Self::SliderChanged { .. }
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
        _ => Err(CodecError::UnknownValueType),
    }
}

pub fn valid_input_text(text: &str) -> bool {
    text.len() <= MAX_STRING_LEN && !text.contains(['\0', '\r', '\n'])
}

pub fn valid_fraction(value: f32) -> bool {
    (0.0..=1.0).contains(&value)
}

fn validate_property_value(property: Property, value: &Value) -> Result<(), CodecError> {
    let valid = match (property, value) {
        (
            Property::Title | Property::Text | Property::IconName | Property::ImageSource,
            Value::String(_),
        ) => true,
        (Property::InitialText | Property::Placeholder, Value::String(text)) => {
            valid_input_text(text)
        }
        (Property::IsEnabled | Property::IsChecked, Value::Bool(_)) => true,
        (Property::Width | Property::Height, Value::Float32(v)) => *v > 0.0 && *v <= 32768.0,
        (Property::Spacing | Property::Padding, Value::Float32(v)) => *v >= 0.0 && *v <= 4096.0,
        (Property::Progress | Property::SliderValue, Value::Float32(v)) => valid_fraction(*v),
        (Property::FontSize, Value::Float32(v)) => *v > 0.0 && *v <= 512.0,
        (Property::Orientation, Value::Enum16(v)) => *v <= 1,
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(CodecError::InvalidValue)
    }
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
        self.pos == self.bytes.len()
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
