//! Optional high-visibility mouse pointers. Non-arrow cursors remain under the system's control.

use egui::{Color32, Context, CursorIcon, Id, LayerId, Order, Pos2, Shape, Stroke, Vec2, vec2};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pointer {
    #[default]
    System,
    White,
    Black,
    Gold,
    Large,
    Cat,
    Rabbit,
    Chick,
    Elephant,
}

impl Pointer {
    pub const ALL: [Pointer; 9] = [Self::System, Self::White, Self::Black, Self::Gold, Self::Large, Self::Cat, Self::Rabbit, Self::Chick, Self::Elephant];

    pub const fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::White => "white",
            Self::Black => "black",
            Self::Gold => "gold",
            Self::Large => "large",
            Self::Cat => "cat",
            Self::Rabbit => "rabbit",
            Self::Chick => "chick",
            Self::Elephant => "elephant",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pointer| pointer.code().eq_ignore_ascii_case(code.trim()))
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System pointer",
            Self::White => "White arrow",
            Self::Black => "Black arrow",
            Self::Gold => "Gold arrow",
            Self::Large => "Large arrow",
            Self::Cat => "Cat",
            Self::Rabbit => "Rabbit",
            Self::Chick => "Chick",
            Self::Elephant => "Elephant",
        }
    }

    fn hotspot(self) -> Vec2 {
        match self {
            Self::White | Self::Black | Self::Gold => vec2(3.0, 2.0),
            Self::Large => vec2(2.0, 2.0),
            Self::System | Self::Cat | Self::Rabbit | Self::Chick | Self::Elephant => vec2(2.0, 2.0),
        }
    }
}

impl Serialize for Pointer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Pointer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        Ok(value.as_str().and_then(Self::from_code).unwrap_or_default())
    }
}

/// Hide only the plain arrow and draw its selected shape over the window.
pub fn paint(ctx: &Context, pointer: Pointer) {
    if pointer == Pointer::System || ctx.output(|output| output.cursor_icon) != CursorIcon::Default {
        return;
    }
    let Some(cursor) = ctx.input(|input| if input.any_touches() { None } else { input.pointer.hover_pos() }) else { return };
    ctx.set_cursor_icon(CursorIcon::None);
    let zoom = ctx.zoom_factor();
    let scale = if zoom.is_finite() && zoom > 0.0 { 1.0 / zoom } else { 1.0 };
    let origin = cursor - pointer.hotspot() * scale;
    let painter = ctx.layer_painter(LayerId::new(Order::Debug, Id::new("ppt4me_pointer")));
    match pointer {
        Pointer::System => {}
        Pointer::White => arrow(&painter, origin, scale, Color32::WHITE, Color32::from_rgb(0x20, 0x20, 0x20), 32.0),
        Pointer::Black => arrow(&painter, origin, scale, Color32::from_rgb(0x20, 0x20, 0x20), Color32::WHITE, 32.0),
        Pointer::Gold => arrow(&painter, origin, scale, Color32::from_rgb(0xFF, 0xCB, 0x2E), Color32::from_rgb(0x3E, 0x31, 0x13), 32.0),
        Pointer::Large => arrow(&painter, origin, scale, Color32::WHITE, Color32::from_rgb(0x20, 0x20, 0x20), 48.0),
        Pointer::Cat => animal(&painter, origin, scale, Animal::Cat),
        Pointer::Rabbit => animal(&painter, origin, scale, Animal::Rabbit),
        Pointer::Chick => animal(&painter, origin, scale, Animal::Chick),
        Pointer::Elephant => animal(&painter, origin, scale, Animal::Elephant),
    }
}

fn arrow(painter: &egui::Painter, origin: Pos2, scale: f32, fill: Color32, edge: Color32, side: f32) {
    let p = |x: f32, y: f32| origin + vec2(x, y) * (side / 32.0 * scale);
    let points = vec![p(1.5, 1.0), p(1.5, 26.0), p(8.0, 20.0), p(12.0, 29.5), p(16.0, 27.5), p(12.0, 18.5), p(22.0, 18.5)];
    painter.add(Shape::convex_polygon(points, fill, Stroke::new(1.2 * scale, edge)));
}

#[derive(Clone, Copy)]
enum Animal {
    Cat,
    Rabbit,
    Chick,
    Elephant,
}

fn animal(painter: &egui::Painter, origin: Pos2, scale: f32, kind: Animal) {
    let p = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let radius = |r: f32| r * scale;
    let (fur, ear) = match kind {
        Animal::Cat => (Color32::from_rgb(0xE7, 0x8D, 0x56), Color32::from_rgb(0xAD, 0x54, 0x43)),
        Animal::Rabbit => (Color32::from_rgb(0xF4, 0xF0, 0xE7), Color32::from_rgb(0xD9, 0x9A, 0x9A)),
        Animal::Chick => (Color32::from_rgb(0xFF, 0xD3, 0x43), Color32::from_rgb(0xF1, 0xA8, 0x2C)),
        Animal::Elephant => (Color32::from_rgb(0x91, 0xA8, 0xB6), Color32::from_rgb(0x6F, 0x88, 0x98)),
    };
    let edge = Color32::from_rgb(0x35, 0x35, 0x35);
    let mut points = vec![p(4.0, 4.0), p(9.0, 8.0), p(14.0, 4.0), p(14.0, 8.0), p(19.0, 8.0), p(19.0, 4.0), p(24.0, 8.0), p(26.0, 14.0), p(24.0, 22.0), p(19.0, 26.0), p(10.0, 26.0), p(5.0, 22.0), p(3.0, 15.0)];
    match kind {
        Animal::Cat => {}
        Animal::Rabbit => points = vec![p(7.0, 15.0), p(3.0, 1.0), p(10.0, 2.0), p(13.0, 11.0), p(18.0, 10.0), p(21.0, 1.0), p(28.0, 1.0), p(25.0, 15.0), p(24.0, 23.0), p(18.0, 27.0), p(10.0, 26.0), p(5.0, 22.0)],
        Animal::Chick => points = vec![p(5.0, 7.0), p(10.0, 3.0), p(18.0, 3.0), p(24.0, 9.0), p(27.0, 17.0), p(23.0, 24.0), p(16.0, 27.0), p(8.0, 24.0), p(4.0, 18.0)],
        Animal::Elephant => points = vec![p(9.0, 5.0), p(18.0, 5.0), p(23.0, 10.0), p(25.0, 17.0), p(22.0, 22.0), p(20.0, 28.0), p(16.0, 27.0), p(17.0, 20.0), p(10.0, 20.0), p(7.0, 24.0), p(3.0, 22.0), p(4.0, 14.0)],
    }
    painter.add(Shape::convex_polygon(points, fur, Stroke::new(scale, edge)));
    if matches!(kind, Animal::Elephant) {
        painter.circle_filled(p(6.0, 14.0), radius(6.0), ear);
    }
    if matches!(kind, Animal::Rabbit) {
        painter.line_segment([p(7.0, 7.0), p(11.0, 14.0)], Stroke::new(radius(2.0), ear));
        painter.line_segment([p(24.0, 7.0), p(20.0, 14.0)], Stroke::new(radius(2.0), ear));
    }
    painter.circle_filled(p(11.0, 16.0), radius(1.3), edge);
    painter.circle_filled(p(20.0, 16.0), radius(1.3), edge);
    match kind {
        Animal::Chick => {
            painter.add(Shape::convex_polygon(vec![p(25.0, 17.0), p(31.0, 19.0), p(25.0, 21.0)], ear, Stroke::NONE));
        }
        Animal::Elephant => {
            painter.line_segment([p(18.0, 20.0), p(19.0, 27.0)], Stroke::new(radius(2.5), ear));
        }
        _ => {
            painter.circle_filled(p(15.5, 20.0), radius(1.1), ear);
        }
    }
}

/// Draw a small sample for the pointer picker.
pub fn preview(ui: &mut egui::Ui, pointer: Pointer) {
    let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::hover());
    let painter = ui.painter();
    let origin = rect.min + vec2(1.0, 1.0);
    match pointer {
        Pointer::System => {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "↖", egui::FontId::proportional(24.0), Color32::from_rgb(0x30, 0x30, 0x30));
        }
        Pointer::White => arrow(painter, origin, 0.75, Color32::WHITE, Color32::BLACK, 32.0),
        Pointer::Black => arrow(painter, origin, 0.75, Color32::BLACK, Color32::WHITE, 32.0),
        Pointer::Gold => arrow(painter, origin, 0.75, Color32::from_rgb(0xFF, 0xCB, 0x2E), Color32::BLACK, 32.0),
        Pointer::Large => arrow(painter, origin, 0.8, Color32::WHITE, Color32::BLACK, 32.0),
        Pointer::Cat => animal(painter, origin, 0.8, Animal::Cat),
        Pointer::Rabbit => animal(painter, origin, 0.8, Animal::Rabbit),
        Pointer::Chick => animal(painter, origin, 0.8, Animal::Chick),
        Pointer::Elephant => animal(painter, origin, 0.8, Animal::Elephant),
    }
}
