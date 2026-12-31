use super::{CodecError, Cursor, Value, put_u16, put_u32};

const MAX_SHAPES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingShape {
    pub color: [u8; 4],
    pub geometry: DrawingGeometry,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawingGeometry {
    Rectangle {
        position: [f32; 2],
        width: f32,
        height: f32,
    },
    Circle {
        center: [f32; 2],
        radius: f32,
    },
    Line {
        start: [f32; 2],
        end: [f32; 2],
        stroke_width: f32,
    },
}

pub(super) fn valid_drawing(shapes: &[DrawingShape]) -> bool {
    fn valid_point(point: [f32; 2]) -> bool {
        point
            .into_iter()
            .all(|coordinate| (-32768.0..=32768.0).contains(&coordinate))
    }

    fn valid_size(size: f32) -> bool {
        size > 0.0 && size <= 32768.0
    }

    shapes.len() <= MAX_SHAPES
        && shapes.iter().all(|shape| match shape.geometry {
            DrawingGeometry::Rectangle {
                position,
                width,
                height,
            } => valid_point(position) && valid_size(width) && valid_size(height),
            DrawingGeometry::Circle { center, radius } => valid_point(center) && valid_size(radius),
            DrawingGeometry::Line {
                start,
                end,
                stroke_width,
            } => valid_point(start) && valid_point(end) && valid_size(stroke_width),
        })
}

pub(super) fn encode_drawing(out: &mut Vec<u8>, shapes: &[DrawingShape]) {
    fn put_shape(out: &mut Vec<u8>, tag: u8, color: [u8; 4], coordinates: &[f32]) {
        out.push(tag);
        out.extend_from_slice(&color);
        for coordinate in coordinates {
            put_u32(out, coordinate.to_bits());
        }
    }

    put_u16(out, shapes.len() as u16);
    for shape in shapes {
        match shape.geometry {
            DrawingGeometry::Rectangle {
                position: [x, y],
                width,
                height,
            } => {
                put_shape(out, 1, shape.color, &[x, y, width, height]);
            }
            DrawingGeometry::Circle {
                center: [x, y],
                radius,
            } => {
                put_shape(out, 2, shape.color, &[x, y, radius]);
            }
            DrawingGeometry::Line {
                start: [x1, y1],
                end: [x2, y2],
                stroke_width,
            } => {
                put_shape(out, 3, shape.color, &[x1, y1, x2, y2, stroke_width]);
            }
        }
    }
}

pub(super) fn decode_drawing(c: &mut Cursor<'_>) -> Result<Value, CodecError> {
    fn number(c: &mut Cursor<'_>) -> Result<f32, CodecError> {
        Ok(f32::from_bits(c.u32()?))
    }

    fn point(c: &mut Cursor<'_>) -> Result<[f32; 2], CodecError> {
        Ok([number(c)?, number(c)?])
    }

    let count = c.u16()? as usize;
    if count > MAX_SHAPES || count > c.remaining() / 17 {
        return Err(CodecError::InvalidValue);
    }
    let mut shapes = Vec::with_capacity(count);
    for _ in 0..count {
        let tag = c.u8()?;
        let color = c.u32()?.to_le_bytes();
        let geometry = match tag {
            1 => DrawingGeometry::Rectangle {
                position: point(c)?,
                width: number(c)?,
                height: number(c)?,
            },
            2 => DrawingGeometry::Circle {
                center: point(c)?,
                radius: number(c)?,
            },
            3 => DrawingGeometry::Line {
                start: point(c)?,
                end: point(c)?,
                stroke_width: number(c)?,
            },
            _ => return Err(CodecError::InvalidValue),
        };
        shapes.push(DrawingShape { geometry, color });
    }
    Ok(Value::Drawing(shapes.into()))
}
