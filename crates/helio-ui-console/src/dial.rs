//! A round gauge: its scale, and the Line on it (docs/direction/30, section 2.1).

use std::f64::consts::FRAC_PI_4;

use helio_command::ChannelId;
use helio_view::Unit;
use helio_view::console::Reading;

use crate::geometry::{Point, Rect, toward};
use crate::hatching::Sector;
use crate::lettering::{Face, Line};
use crate::mark::{Color, Kind, Mark, Shape, Stroke};
use crate::scale::{SAME, Tick, digits, printed, ticks};
use crate::sizes::Sizes;

/// The low end of the scale is at the lower left, and the high end three quarters of a circle on, clockwise.
const START: f64 = 3.0 * FRAC_PI_4;
const SWEEP: f64 = 6.0 * FRAC_PI_4;

// Where things stand between the pivot and the outer ends of the ticks, as shares of the dial's radius.
const LONG_TICK: f64 = 0.88;
const SHORT_TICK: f64 = 0.94;
const NEEDLE: f64 = 0.86;
const BAND: [f64; 2] = [0.66, 0.8];
const POINTER: [f64; 2] = [0.5, 0.86];
const PAST_END: f64 = 0.92;
/// The figure stands at least this far below the pivot.
const FIGURE: f64 = 0.36;

/// How far past an end of its scale a value may be, in lengths of the scale. The figure has room for that.
pub const FARTHEST: f64 = 3.0;
/// What stands in the place of the figure while there is no reading.
const LOST: &str = "---";

/// The ends of a scale and its unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub unit: Unit,
    pub ends: [f64; 2],
}

impl Scale {
    /// Where a value stands, from 0 at the low end to 1 at the high one.
    pub fn share(&self, value: f64) -> f64 {
        (value - self.ends[0]) / (self.ends[1] - self.ends[0])
    }

    /// In the unit that a person reads.
    fn shown(&self, value: f64) -> f64 {
        self.unit.shown(value).0
    }
}

/// One gauge laid out around a pivot at the origin.
pub struct Dial {
    scale: Scale,
    pub radius: f64,
    sizes: Sizes,
    ticks: Vec<Tick>,
    /// The numbers beside the ticks that have one, in the same order.
    numbers: Vec<Line>,
    unit: Line,
    /// Where the figure ends, on the line that it stands on.
    figure: Point,
    /// How far lettering and ticks reach from the pivot to each side, up and down.
    pub half: f64,
    pub up: f64,
    pub down: f64,
}

impl Dial {
    /// Nothing if the numbers have no room around a dial of this size.
    pub fn new(face: &Face, scale: Scale, radius: f64, sizes: Sizes) -> Option<Dial> {
        let number = |tick: &Tick| tick.label.as_ref().map(|label| beside(face.line(label, sizes.number), direction(tick.share), radius + 6.0 * sizes.grown));
        let has_room = |ticks: &[Tick]| {
            let places: Vec<Rect> = ticks.iter().filter_map(number).map(|line| line.place.grown(2.0 * sizes.grown)).collect();
            (0..places.len()).all(|n| places[..n].iter().all(|other| !other.overlaps(places[n])))
        };
        let apart = 5.0 * sizes.thin / (radius * SWEEP);
        let ticks = ticks(scale.ends.map(|end| scale.shown(end)), apart, has_room)?;
        let numbers: Vec<Line> = ticks.iter().filter_map(number).collect();
        let mut dial = Dial { scale, radius, sizes, ticks, numbers, unit: face.line(scale.unit.shown(0.0).1, sizes.unit), figure: [0.0, 0.0], half: 0.0, up: 0.0, down: 0.0 };
        let slot = dial.place_figure(face);
        let all = || dial.numbers.iter().map(|line| line.place).chain([slot]);
        (dial.half, dial.up, dial.down) = (
            all().map(|r| r.right().max(-r.left)).fold(radius, f64::max),
            all().map(|r| -r.top).fold(radius, f64::max),
            all().map(|r| r.bottom()).fold(radius, f64::max),
        );
        Some(dial)
    }

    /// Puts the figure and its unit into the part of the circle that the scale leaves free, or below the dial where they are
    /// too wide for it. Returns the place that they may take, also for a value past an end of the scale.
    fn place_figure(&mut self, face: &Face) -> Rect {
        let ([low, high], gap) = (self.scale.ends.map(|end| self.scale.shown(end)), 6.0 * self.sizes.grown);
        let long = high - low;
        let widest = |values: [f64; 2]| values.map(|v| face.line(&printed(v, digits(long, [0.0, 0.0])), self.sizes.figure).place.width).into_iter().fold(0.0, f64::max);
        // A value on the scale stands in the middle together with its unit. One past an end reaches farther to the left.
        let right = (widest([low, high]) + gap + self.unit.place.width) / 2.0;
        let left = right - self.unit.place.width - gap - widest([low - FARTHEST * long, high + FARTHEST * long]);
        let height = face.line("0", self.sizes.figure).place.height.max(self.unit.place.height);
        let mut slot = Rect { left, top: (FIGURE * self.radius).max(right.max(-left) + gap), width: right - left, height };
        let ends = [self.numbers.first(), self.numbers.last()].into_iter().flatten().map(|line| line.place);
        let taken: Vec<Rect> = ends.chain([self.past_end(false), self.past_end(true)].map(|corners| around(&corners))).collect();
        if taken.iter().any(|place| place.overlaps(slot.grown(gap / 2.0))) {
            slot.top = taken.iter().map(|place| place.bottom()).fold(0.0, f64::max) + gap;
        }
        let line = slot.top + self.sizes.figure;
        self.unit = self.unit.clone().moved([right - self.unit.place.right(), line]);
        self.figure = [self.unit.place.left - gap, line];
        slot
    }

    /// A small pointer that goes on past an end of the scale.
    fn past_end(&self, is_high: bool) -> Vec<Point> {
        let (end, way) = if is_high { (START + SWEEP, 1.0) } else { (START, -1.0) };
        let (middle, half) = (PAST_END * self.radius, 5.0 * self.sizes.grown);
        let at = |along: f64, out: f64| toward([0.0, 0.0], end + way * along * self.sizes.grown / middle, middle + out);
        vec![at(6.0, -half), at(6.0, half), at(16.0, 0.0)]
    }

    /// What doesn't depend on a view.
    pub fn fixed(&self, of: &ChannelId, pivot: Point) -> Vec<Mark> {
        let mark = |kind, shape, color| Mark { of: Some(of.clone()), kind, shape, color };
        let thin = self.sizes.thin;
        let mut marks = vec![mark(Kind::Dial, Shape::Arc { center: pivot, radius: self.radius, from: START, to: START + SWEEP, width: thin }, Color::Dim)];
        for tick in &self.ticks {
            let from = if tick.label.is_some() { LONG_TICK } else { SHORT_TICK };
            marks.push(mark(Kind::Tick { label: tick.label.clone() }, self.ray(pivot, tick.share, [from, 1.0], Stroke::Solid { width: thin }), Color::Dim));
        }
        marks.extend(self.numbers.iter().chain([&self.unit]).map(|line| mark(Kind::Text, Shape::Text(line.clone().moved(pivot)), Color::Dim)));
        marks
    }

    /// What a view shows on it.
    pub fn live(&self, face: &Face, pivot: Point, reading: &Reading) -> Vec<Mark> {
        let mark = |kind, shape, color| Mark { of: Some(reading.channel.clone()), kind, shape, color };
        let thin = self.sizes.thin;
        let [from, to] = reading.band.map(|edge| self.scale.share(edge));
        let sector = Sector { center: pivot, inner: BAND[0] * self.radius, outer: BAND[1] * self.radius, from: direction(from), to: direction(to) };
        let hatching = Shape::Paths { paths: sector.hatched(6.0 * thin), width: thin };
        let around = |radius| Shape::Arc { center: pivot, radius, from: sector.from, to: sector.to, width: thin };
        let edge = |share| self.ray(pivot, share, BAND, Stroke::Solid { width: thin });
        let pointer = self.ray(pivot, self.scale.share(reading.plan), POINTER, Stroke::Hollow { width: thin, base: 12.0 * thin });
        let mut marks = vec![
            mark(Kind::Band, hatching, Color::Dim),
            mark(Kind::Band, around(sector.inner), Color::Ink),
            mark(Kind::Band, around(sector.outer), Color::Ink),
            mark(Kind::BandEdge, edge(from), Color::Ink),
            mark(Kind::BandEdge, edge(to), Color::Ink),
            mark(Kind::PlanPointer, pointer, Color::Ink),
        ];
        let mut words = LOST.to_owned();
        if let Some(live) = reading.live {
            // The trace is as heavy as two thin lines, and doubled while the value is outside its band.
            let is_outside = live < reading.band[0] || live > reading.band[1];
            let stroke = if is_outside { Stroke::Doubled { width: 2.0 * thin, apart: 4.0 * thin } } else { Stroke::Solid { width: 2.0 * thin } };
            let color = if is_outside { Color::Caution } else { Color::Ink };
            let share = self.scale.share(live);
            if !(-SAME..=1.0 + SAME).contains(&share) {
                let corners = self.past_end(share > 0.5).into_iter().map(|[x, y]| [x + pivot[0], y + pivot[1]]).collect();
                marks.push(mark(Kind::PastEnd, Shape::Area(corners), color));
            }
            marks.push(mark(Kind::Needle, self.ray(pivot, share.clamp(0.0, 1.0), [0.0, NEEDLE], stroke), color));
            words = self.figure(live, reading.band);
        }
        let figure = face.line(&words, self.sizes.figure);
        let end = [self.figure[0] - figure.place.right() + pivot[0], self.figure[1] + pivot[1]];
        marks.push(mark(Kind::Figure, Shape::Text(figure.moved(end)), Color::Ink));
        marks
    }

    fn figure(&self, live: f64, band: [f64; 2]) -> String {
        let [low, high] = self.scale.ends.map(|end| self.scale.shown(end));
        printed(self.scale.shown(live), digits(high - low, band.map(|edge| self.scale.shown(edge))))
    }

    /// A line on the ray from the pivot to this place on the scale, between two shares of the radius.
    fn ray(&self, pivot: Point, share: f64, from_to: [f64; 2], stroke: Stroke) -> Shape {
        let [[x1, y1], [x2, y2]] = from_to.map(|part| toward(pivot, direction(share), part * self.radius));
        Shape::Line { ends: [x1, y1, x2, y2], stroke }
    }
}

/// Where a share of the scale lies around the pivot.
fn direction(share: f64) -> f64 {
    START + SWEEP * share
}

/// Lettering just outside a circle around the origin, in this direction.
fn beside(line: Line, angle: f64, radius: f64) -> Line {
    let Rect { width, height, .. } = line.place;
    line.centered(toward([0.0, 0.0], angle, radius + (width * angle.cos().abs() + height * angle.sin().abs()) / 2.0))
}

/// The smallest place that holds these points.
fn around(points: &[Point]) -> Rect {
    let [left, top] = [0, 1].map(|n| points.iter().map(|p| p[n]).fold(f64::INFINITY, f64::min));
    let [right, bottom] = [0, 1].map(|n| points.iter().map(|p| p[n]).fold(f64::NEG_INFINITY, f64::max));
    Rect { left, top, width: right - left, height: bottom - top }
}
