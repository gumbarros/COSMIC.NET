use super::{Element, Message, widget};
use crate::model::Node;
use cosmic_protocol::CalendarDate;

pub(super) fn render(id: u64, node: &Node) -> Element<'_, Message> {
    let model = node.calendar();
    let monday = model
        .visible
        .with()
        .year(2000)
        .month(1)
        .day(3)
        .build()
        .expect("known Monday")
        .weekday();
    widget::calendar::calendar(
        model,
        move |date| {
            let date = CalendarDate::new(date.year() as u16, date.month() as u8, date.day() as u8)
                .expect("clickable calendar days are inside its configured range");
            Message::CalendarEdited(id, date)
        },
        move || Message::CalendarNavigate(id, false),
        move || Message::CalendarNavigate(id, true),
        monday,
    )
    .into()
}
