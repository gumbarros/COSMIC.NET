use super::{CodecError, Cursor, put_u16};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDate {
    year: u16,
    month: u8,
    day: u8,
}

impl CalendarDate {
    pub const MAX_YEAR: u16 = 9998;

    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        if !(1..=Self::MAX_YEAR).contains(&year) {
            return None;
        }
        let leap_year =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let max_day = match month {
            2 if leap_year => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => return None,
        };
        (1..=max_day)
            .contains(&day)
            .then_some(Self { year, month, day })
    }

    pub const fn parts(self) -> (u16, u8, u8) {
        (self.year, self.month, self.day)
    }
}

pub(super) fn encode(out: &mut Vec<u8>, date: CalendarDate) {
    put_u16(out, date.year);
    out.extend([date.month, date.day]);
}

pub(super) fn decode(cursor: &mut Cursor<'_>) -> Result<CalendarDate, CodecError> {
    CalendarDate::new(cursor.u16()?, cursor.u8()?, cursor.u8()?).ok_or(CodecError::InvalidValue)
}
