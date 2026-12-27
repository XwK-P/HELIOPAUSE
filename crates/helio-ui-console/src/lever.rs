//! A switch with two positions, and the guard above it if it has one.

use helio_command::ChannelId;

use crate::geometry::{Point, Rect};
use crate::lettering::Face;
use crate::mark::{Color, Kind, Mark, Shape, Stroke};
use crate::sizes::Sizes;

// Sizes and gaps in pixels at 1080 lines and the default text size.
const SWITCH: [f64; 2] = [56.0, 96.0];
const GUARD: [f64; 2] = [64.0, 36.0];
/// From a guard to its switch. The bracket of the focus has room around each.
const APART: f64 = 24.0;
/// From the frame of a switch to the cover around it, and from a control to the bracket around it.
const COVER: f64 = 4.0;
const BRACKET: f64 = 9.0;
/// From the middle of the switch to the free end of its lever.
const LEVER: f64 = 28.0;

/// Where a switch and its guard are.
#[derive(Clone, Copy, Debug)]
pub struct Lever {
    pub switch: Rect,
    pub guard: Option<Rect>,
    sizes: Sizes,
}

impl Lever {
    /// The room that one takes from side to side, with the bracket around it.
    pub fn width(sizes: Sizes) -> f64 {
        (GUARD[0] + 2.0 * BRACKET + 4.0) * sizes.grown
    }

    /// How high it is without the bracket.
    pub fn height(sizes: Sizes, is_guarded: bool) -> f64 {
        (SWITCH[1] + if is_guarded { GUARD[1] + APART } else { 0.0 }) * sizes.grown
    }

    /// Places it with its middle and its upper edge here.
    pub fn new([middle, top]: Point, is_guarded: bool, sizes: Sizes) -> Lever {
        let place =
            |[width, height]: [f64; 2], top| Rect { left: middle - width * sizes.grown / 2.0, top, width: width * sizes.grown, height: height * sizes.grown };
        let guard = is_guarded.then(|| place(GUARD, top));
        Lever { switch: place(SWITCH, guard.map_or(top, |guard| guard.bottom() + APART * sizes.grown)), guard, sizes }
    }

    /// The frame of the switch and what its two ends mean.
    pub fn plate(&self, face: &Face, of: &ChannelId, on: Option<bool>) -> Vec<Mark> {
        let mark = |kind, shape, color| Mark { of: Some(of.clone()), kind, shape, color };
        let frame = Shape::Paths { paths: vec![self.switch.outline()], width: self.sizes.thin };
        let half = self.switch.height / 2.0 - 10.0 * self.sizes.grown;
        let [x, y] = middle(self.switch);
        let end = |words: &str, y, is_ordered| {
            let color = if is_ordered { Color::Ink } else { Color::Dim };
            mark(Kind::Text, Shape::Text(face.line(words, self.sizes.number).centered([x, y])), color)
        };
        vec![mark(Kind::Plate, frame, Color::Dim), end("On", y - half, on == Some(true)), end("Off", y + half, on == Some(false))]
    }

    /// The lever in the ordered position.
    pub fn lever(&self, of: &ChannelId, on: bool) -> Mark {
        let ([x, y], long) = (middle(self.switch), LEVER * self.sizes.grown);
        let line = Shape::Line { ends: [x, y, x, if on { y - long } else { y + long }], stroke: Stroke::Solid { width: 5.0 * self.sizes.thin } };
        Mark { of: Some(of.clone()), kind: Kind::Lever, shape: line, color: Color::Hand }
    }

    /// The guard, if there is one. While it is down its cover closes the switch in.
    pub fn guard(&self, face: &Face, of: &ChannelId, is_up: bool) -> Vec<Mark> {
        let Some(guard) = self.guard else { return Vec::new() };
        let mark = |kind, shape, color| Mark { of: Some(of.clone()), kind, shape, color };
        let color = if is_up { Color::Hand } else { Color::Ink };
        let width = 2.0 * self.sizes.thin;
        let words = Shape::Text(face.line("Guard", self.sizes.number).centered(middle(guard)));
        let mut marks = vec![mark(Kind::Guard { up: is_up }, Shape::Framed { place: guard, paths: vec![guard.outline()], width }, color)];
        if !is_up {
            let bottom = self.switch.bottom() + COVER * self.sizes.grown;
            let around = vec![[guard.left, guard.bottom()], [guard.left, bottom], [guard.right(), bottom], [guard.right(), guard.bottom()]];
            marks.push(mark(Kind::Cover, Shape::Paths { paths: vec![around], width }, color));
        }
        marks.push(mark(Kind::Text, words, color));
        marks
    }
}

/// The bracket around the control that has the focus.
pub fn bracket(of: &ChannelId, control: Rect, sizes: Sizes) -> Mark {
    let place = control.grown(BRACKET * sizes.grown);
    let arm = 8.0 * sizes.grown;
    let side = |x: f64, inward: f64| vec![[x + inward, place.top], [x, place.top], [x, place.bottom()], [x + inward, place.bottom()]];
    let paths = vec![side(place.left, arm), side(place.right(), -arm)];
    Mark { of: Some(of.clone()), kind: Kind::Focus, shape: Shape::Framed { place, paths, width: 2.0 * sizes.thin }, color: Color::Hand }
}

fn middle(place: Rect) -> Point {
    [place.left + place.width / 2.0, place.top + place.height / 2.0]
}
