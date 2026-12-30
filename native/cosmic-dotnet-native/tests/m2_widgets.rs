use cosmic::{Element, Renderer, iced, widget};
use iced::core::{Event, clipboard, mouse};
use iced::runtime::{UserInterface, user_interface::Cache};

#[test]
fn checkbox_emits_only_on_user_toggle() {
    check_toggle(|value| widget::checkbox(value).on_toggle(|value| value).into());
}

#[test]
fn toggler_emits_only_on_user_toggle() {
    check_toggle(|value| widget::toggler(value).on_toggle(|value| value).into());
}

fn check_toggle(view: fn(bool) -> Element<'static, bool>) {
    let bounds = iced::Size::new(200.0, 80.0);
    let pointer = mouse::Cursor::Available(iced::Point::new(5.0, 5.0));
    let click = [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ];
    let redraw = Event::Window(iced::window::Event::RedrawRequested(
        iced::time::Instant::now(),
    ));
    let mut renderer = Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut messages = Vec::new();

    let ui = UserInterface::build(view(false), bounds, Cache::new(), &mut renderer);
    let mut ui = UserInterface::build(view(true), bounds, ui.into_cache(), &mut renderer);
    ui.update(
        &[redraw],
        pointer,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );
    assert!(messages.is_empty(), "programmatic value emitted an event");

    ui.update(
        &click,
        pointer,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );
    assert_eq!(messages, [false]);
}

#[test]
fn vertical_scroll_retains_offset_when_its_children_reorder() {
    fn view(order: [u8; 4]) -> Element<'static, f32> {
        let content = widget::column(
            order.map(|item| widget::text(format!("Item {item}")).height(80).into()),
        );
        widget::scrollable(content)
            .id(iced::widget::Id::new("m2-scroll"))
            .height(100)
            .on_scroll(|viewport| viewport.absolute_offset().y)
            .into()
    }

    let bounds = iced::Size::new(200.0, 100.0);
    let pointer = mouse::Cursor::Available(iced::Point::new(5.0, 5.0));
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -24.0 },
    });
    let mut renderer = Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut messages = Vec::new();
    let mut ui = UserInterface::build(view([1, 2, 3, 4]), bounds, Cache::new(), &mut renderer);
    ui.update(
        std::slice::from_ref(&wheel),
        pointer,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );
    assert_eq!(messages, [24.0]);

    let mut ui = UserInterface::build(view([2, 1, 3, 4]), bounds, ui.into_cache(), &mut renderer);
    ui.update(
        &[wheel],
        pointer,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );
    assert_eq!(messages, [24.0, 48.0]);
}
