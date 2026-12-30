//! Flat lines, simple shapes and lettering (docs/direction/30, section 1.1).

use super::geometry::{Point, Rect};
use super::lettering::Line;

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A straight line from the end nearer to a pivot to the other one.
    Line {
        ends: [f64; 4],
        stroke: Stroke,
    },
    /// Part of a circle, clockwise. Angles are in radians, clockwise from the right.
    Arc {
        center: Point,
        radius: f64,
        from: f64,
        to: f64,
        width: f64,
    },
    /// Lines from point to point.
    Paths {
        paths: Vec<Vec<Point>>,
        width: f64,
    },
    /// The same around a place that has a meaning of its own.
    Framed {
        place: Rect,
        paths: Vec<Vec<Point>>,
        width: f64,
    },
    /// A filled shape with these corners.
    Area(Vec<Point>),
    /// A filled rectangle.
    Fill(Rect),
    Text(Line),
}

/// How a line is drawn. Each differs from the others without color (docs/direction/30, section 2.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stroke {
    Solid {
        width: f64,
    },
    /// Two of them side by side, `apart` from middle to middle.
    Doubled {
        width: f64,
        apart: f64,
    },
    /// The outline of a pointer, `base` wide at the first end and closed at the other one. It is filled with the ground.
    Hollow {
        width: f64,
        base: f64,
    },
}

/// The roles of color on an instrument (docs/direction/30, section 2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Ground,
    Ink,
    /// Scales and labels.
    Dim,
    /// What the player has set, selected or is holding.
    Hand,
    /// A caution, and a live value outside its band.
    Caution,
    Warning,
}

impl Color {
    /// Red, green and blue as the screen takes them, on the dark ground that a Console has.
    pub fn on_dark(self) -> [u8; 3] {
        match self {
            Color::Ground => [0x0c, 0x0f, 0x12],
            Color::Ink => [0xe9, 0xe6, 0xdd],
            Color::Dim => [0xa3, 0xa8, 0xad],
            Color::Hand => [0x7f, 0xb2, 0xff],
            Color::Caution => [0xff, 0xb0, 0x00],
            Color::Warning => [0xff, 0x6f, 0x87],
        }
    }

    /// In high contrast a color says nothing any more, and shape and pattern say it all: white on black, or black on white.
    pub fn in_high_contrast(self, light: bool) -> [u8; 3] {
        if (self == Color::Ground) == light { [0xff; 3] } else { [0; 3] }
    }

    /// The same on the light ground that is offered for the Bench and the Record.
    pub fn on_light(self) -> [u8; 3] {
        match self {
            Color::Ground => [0xf2, 0xef, 0xe6],
            Color::Ink => [0x14, 0x17, 0x1a],
            Color::Dim => [0x45, 0x4b, 0x51],
            Color::Hand => [0x1b, 0x46, 0xa6],
            Color::Caution => [0x6e, 0x47, 0x00],
            Color::Warning => [0x9e, 0x12, 0x38],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Color; 6] = [Color::Ground, Color::Ink, Color::Dim, Color::Hand, Color::Caution, Color::Warning];

    #[test]
    fn in_high_contrast_every_mark_is_black_on_white_or_white_on_black() {
        for light in [false, true] {
            let (ground, mark) = if light { ([0xff; 3], [0; 3]) } else { ([0; 3], [0xff; 3]) };
            for color in ALL {
                assert_eq!(color.in_high_contrast(light), if color == Color::Ground { ground } else { mark }, "{color:?}");
            }
        }
    }
}
