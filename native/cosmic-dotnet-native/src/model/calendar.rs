use super::{Node, Property, Tree, Value};
use cosmic::widget::calendar::CalendarModel;
use cosmic_protocol::CalendarDate;

pub(super) fn initial_model() -> CalendarModel {
    let date = "2000-01-01".parse().expect("valid default calendar date");
    CalendarModel::new(date, date)
}

pub(super) fn set_date(model: &mut CalendarModel, date: CalendarDate) {
    let (year, month, day) = date.parts();
    let selected = model
        .selected
        .with()
        .year(year as i16)
        .month(month as i8)
        .day(day as i8)
        .build()
        .expect("wire codec validated calendar date");
    model.set_selected_visible(selected);
}

impl Node {
    pub(crate) fn calendar(&self) -> &CalendarModel {
        self.calendar
            .as_ref()
            .expect("calendar renderer needs a calendar node")
    }
}

impl Tree {
    pub(crate) fn navigate_calendar(&mut self, id: u64, next: bool) {
        let Some(calendar) = self
            .nodes
            .get_mut(&id)
            .and_then(|node| node.calendar.as_mut())
        else {
            return;
        };
        let visible_month = (calendar.visible.year(), calendar.visible.month());
        if next && visible_month != (CalendarDate::MAX_YEAR as i16, 12) {
            calendar.show_next_month();
        } else if !next && visible_month != (1, 1) {
            calendar.show_prev_month();
        }
    }

    pub(crate) fn edit_calendar_date(&mut self, id: u64, date: CalendarDate) -> bool {
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        let Some(calendar) = &node.calendar else {
            return false;
        };
        let (year, month, day) = date.parts();
        if (calendar.visible.year(), calendar.visible.month()) != (year as i16, month as i8)
            || (
                calendar.selected.year(),
                calendar.selected.month(),
                calendar.selected.day(),
            ) == (year as i16, month as i8, day as i8)
        {
            return false;
        }
        node.set(Property::CalendarDate, Value::Date(date)).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::{Frame, FrameKind, Record, WidgetKind};

    fn date(year: u16, month: u8, day: u8) -> CalendarDate {
        CalendarDate::new(year, month, day).unwrap()
    }

    fn tree(selected: CalendarDate) -> Tree {
        let mut tree = Tree::default();
        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 1,
            revision: 0,
            records: vec![
                Record::Create {
                    id: 1,
                    widget: WidgetKind::Window,
                },
                Record::Create {
                    id: 2,
                    widget: WidgetKind::Calendar,
                },
                Record::Set {
                    id: 2,
                    property: Property::CalendarDate,
                    value: Value::Date(selected),
                },
                Record::Insert {
                    parent: 1,
                    child: 2,
                    index: 0,
                },
                Record::SetRoot { id: 1 },
            ],
        })
        .unwrap();
        tree
    }

    #[test]
    fn navigation_keeps_selection_and_only_visible_dates_can_be_selected() {
        let mut tree = tree(date(2028, 1, 31));
        tree.navigate_calendar(2, true);
        let calendar = tree.node(2).unwrap().calendar();
        assert_eq!((calendar.visible.month(), calendar.visible.day()), (2, 29));
        assert_eq!(
            (calendar.selected.month(), calendar.selected.day()),
            (1, 31)
        );
        assert!(!tree.edit_calendar_date(2, date(2028, 1, 25)));
        assert!(tree.edit_calendar_date(2, date(2028, 2, 14)));
        assert!(!tree.edit_calendar_date(2, date(2028, 2, 14)));

        tree.apply(Frame {
            kind: FrameKind::Batch,
            sequence: 2,
            revision: 1,
            records: vec![Record::Set {
                id: 2,
                property: Property::CalendarDate,
                value: Value::Date(date(2028, 9, 10)),
            }],
        })
        .unwrap();
        let calendar = tree.node(2).unwrap().calendar();
        assert_eq!((calendar.visible.month(), calendar.visible.day()), (9, 10));
        assert_eq!(calendar.selected, calendar.visible);
    }

    #[test]
    fn navigation_stops_at_managed_calendar_bounds() {
        let mut first = tree(date(1, 1, 1));
        first.navigate_calendar(2, false);
        assert_eq!(first.node(2).unwrap().calendar().visible.year(), 1);

        let mut last = tree(date(CalendarDate::MAX_YEAR, 12, 31));
        last.navigate_calendar(2, true);
        assert_eq!(
            last.node(2).unwrap().calendar().visible.year(),
            CalendarDate::MAX_YEAR as i16
        );
    }
}
