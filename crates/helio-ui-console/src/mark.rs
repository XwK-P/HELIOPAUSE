//! What a panel is drawn with: flat lines, simple shapes and lettering (docs/direction/30, section 1.1).

use helio_command::ChannelId;

use crate::geometry::{Point, Rect};
use crate::lettering::Line;

/// One thing drawn. A panel is a list of them, the lowest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// The channel it belongs to.
    pub of: Option<ChannelId>,
    pub kind: Kind,
    pub shape: Shape,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// The surface of the panel.
    Ground,
    /// The arc along the outer ends of the ticks.
    Dial,
    /// A division of a gauge's scale, and the number printed beside it.
    Tick {
        label: Option<String>,
    },
    /// The hatching of the predicted band, and the two sides of its edge that run around the pivot.
    Band,
    /// The two sides that point at the ends of the band.
    BandEdge,
    PlanPointer,
    Needle,
    /// Says that the value is past the end of the scale where it stands.
    PastEnd,
    /// The live value as a number.
    Figure,
    Text,
    /// The switch's frame.
    Plate,
    /// The part of a guard that is down which closes the switch in.
    Cover,
    Guard {
        up: bool,
    },
    Lever,
    Focus,
}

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
    /// A live value outside its band.
    Caution,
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
        }
    }
}
