use super::{Element, Message, Node, Property, iced, widget};
use cosmic_protocol::{DrawingGeometry, DrawingShape};
use iced::widget::canvas::{Frame, Geometry, Path, Program, Stroke};
use iced::{Color, Point, Rectangle, Size, mouse};

struct Drawing<'a>(&'a [DrawingShape]);

impl Program<Message, cosmic::Theme, cosmic::Renderer> for Drawing<'_> {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &cosmic::Renderer,
        _: &cosmic::Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry<cosmic::Renderer>> {
        if self.0.is_empty() {
            return Vec::new();
        }

        let mut frame = Frame::new(renderer, bounds.size());
        for shape in self.0 {
            let [red, green, blue, alpha] = shape.color;
            let color = Color::from_rgba8(red, green, blue, f32::from(alpha) / 255.0);
            match shape.geometry {
                DrawingGeometry::Rectangle {
                    position: [x, y],
                    width,
                    height,
                } => {
                    frame.fill_rectangle(Point::new(x, y), Size::new(width, height), color);
                }
                DrawingGeometry::Circle {
                    center: [x, y],
                    radius,
                } => {
                    frame.fill(&Path::circle(Point::new(x, y), radius), color);
                }
                DrawingGeometry::Line {
                    start: [x1, y1],
                    end: [x2, y2],
                    stroke_width,
                } => {
                    frame.stroke(
                        &Path::line(Point::new(x1, y1), Point::new(x2, y2)),
                        Stroke::default().with_color(color).with_width(stroke_width),
                    );
                }
            }
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn render(node: &Node) -> Element<'_, Message> {
    let mut canvas = widget::canvas(Drawing(node.drawing()));
    if let Some(width) = node.number(Property::Width) {
        canvas = canvas.width(width);
    }
    if let Some(height) = node.number(Property::Height) {
        canvas = canvas.height(height);
    }
    canvas.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_program_creates_native_geometry_from_the_three_shape_types() {
        let geometry = [
            DrawingGeometry::Rectangle {
                position: [0.0, 0.0],
                width: 20.0,
                height: 12.0,
            },
            DrawingGeometry::Circle {
                center: [12.0, 10.0],
                radius: 5.0,
            },
            DrawingGeometry::Line {
                start: [1.0, 2.0],
                end: [18.0, 9.0],
                stroke_width: 2.0,
            },
        ];
        let shapes = geometry.map(|geometry| DrawingShape {
            color: [255, 20, 10, 128],
            geometry,
        });
        let renderer = cosmic::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let theme = cosmic::theme::active();
        let bounds = Rectangle::with_size(Size::new(80.0, 80.0));
        assert_eq!(
            Drawing(&shapes)
                .draw(&(), &renderer, &theme, bounds, mouse::Cursor::Unavailable)
                .len(),
            1
        );
        assert!(
            Drawing(&[])
                .draw(&(), &renderer, &theme, bounds, mouse::Cursor::Unavailable)
                .is_empty()
        );
    }
}
