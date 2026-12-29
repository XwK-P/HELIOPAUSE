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
const BAND: [f64; 2] = [0.62, 0.84];
const PAST_END: f64 = 0.92;
/// A band is at least this many units deep, so that two hatch lines six units apart cross it on the smallest dial too.
const DEEP: f64 = 10.0;
/// The pointer to the plan stands inside the band and touches it, so that it covers no hatching. This is where it starts, as a
/// share of the way there.
const POINTER: f64 = 0.55;
/// Between a figure and what is beside it, in pixels at 1080 lines and the default text size.
const GAP: f64 = 6.0;
/// The figure stands at least this far below the pivot.
const FIGURE: f64 = 0.36;

/// How far past an end of its scale a value may be, in lengths of the scale. The figure has room for that.
pub const FARTHEST: f64 = 3.0;
/// The shortest scale, in the unit that a person reads and as a share of its larger end.
const SHORTEST: f64 = 1e-9;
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

    /// Whether its ends are so far apart that numbers can tell places on it from each other.
    pub fn is_legible(&self) -> bool {
        let [low, high] = self.ends.map(|end| self.shown(end));
        let long = high - low;
        long.is_finite() && long >= SHORTEST * low.abs().max(high.abs()).max(1.0)
    }

    /// In the unit that a person reads.
    fn shown(&self, value: f64) -> f64 {
        self.unit.shown(value).0
    }
}

/// One gauge laid out around a pivot at the origin.
#[derive(Clone)]
pub struct Dial {
    scale: Scale,
    pub radius: f64,
    sizes: Sizes,
    ticks: Vec<Tick>,
    /// The numbers beside the ticks that have one, in the same order.
    numbers: Vec<Line>,
    unit: Line,
    /// The room for the figure and its unit, also for a value past an end of the scale.
    slot: Rect,
    /// How far lettering reaches from the pivot to a side and up.
    pub half: f64,
    pub up: f64,
}

impl Dial {
    /// Nothing if the numbers have no room around a dial of this size.
    pub fn new(face: &Face, scale: Scale, radius: f64, sizes: Sizes) -> Option<Dial> {
        let number = |tick: &Tick| tick.label.as_ref().map(|label| beside(face.line(label, sizes.number), direction(tick.share), radius + 6.0 * sizes.grown));
        // No number touches another one, and none is nearer to the tick of another one than that one's own.
        let has_room = |ticks: &[Tick]| {
            let places: Vec<Rect> = ticks.iter().filter_map(number).map(|line| line.place.grown(2.0 * sizes.grown)).collect();
            let away = |tick: &Tick, place: Rect| {
                let from = |part: f64| place.away(toward([0.0, 0.0], direction(tick.share), part * radius));
                from(LONG_TICK).min(from(1.0))
            };
            let is_clear = |n: usize, other: usize| !places[n].overlaps(places[other]) && away(&ticks[n], places[n]) < away(&ticks[n], places[other]);
            (0..places.len()).all(|n| (0..places.len()).all(|other| n == other || is_clear(n, other)))
        };
        let apart = 5.0 * sizes.thin / (radius * SWEEP);
        let ticks = ticks(scale.ends.map(|end| scale.shown(end)), apart, has_room)?;
        let numbers: Vec<Line> = ticks.iter().filter_map(number).collect();
        let (unit, slot) = figure(face, scale, sizes);
        let reach = |side: fn(Rect) -> f64| numbers.iter().map(|line| line.place).chain([slot]).map(side).fold(radius, f64::max);
        let (half, up) = (reach(|place| place.right().max(-place.left)), reach(|place| -place.top));
        Some(Dial { scale, radius, sizes, ticks, numbers, unit, slot, half, up })
    }

    /// Moves the figures of these gauges to one height, so that they line up: into the part of the circle that the scale leaves
    /// free, or just below the numbers at the ends of the scales if one is too wide for that. Returns how far down the gauges
    /// reach.
    pub fn line_up(dials: &mut [&mut Dial]) -> f64 {
        // A figure this far down is out of the way of every needle, because it is no farther to a side.
        let inside = |dial: &Dial| (FIGURE * dial.radius).max(dial.slot.right().max(-dial.slot.left) + dial.gap());
        let inside = dials.iter().map(|dial| inside(dial)).fold(0.0, f64::max);
        let below = dials.iter().flat_map(|dial| dial.taken().map(|place| place.bottom() + dial.gap())).fold(0.0, f64::max);
        let is_free = |dial: &&mut Dial| dial.taken().iter().all(|place| !place.overlaps(Rect { top: inside, ..dial.slot }.grown(dial.gap() / 2.0)));
        let top = if inside < below && dials.iter().all(is_free) { inside } else { below };
        for dial in dials.iter_mut() {
            dial.unit = dial.unit.clone().moved([0.0, top - dial.slot.top]);
            dial.slot.top = top;
        }
        let low = |dial: &&mut Dial| dial.taken().map(Rect::bottom).into_iter().fold(dial.slot.bottom().max(dial.radius), f64::max);
        dials.iter().map(low).fold(0.0, f64::max)
    }

    /// What stands at the two ends of the scale, or will when a value is past one.
    fn taken(&self) -> [Rect; 4] {
        let number = |line: Option<&Line>| line.map_or(Rect::default(), |line| line.place);
        [number(self.numbers.first()), number(self.numbers.last()), around(&self.past_end(false)), around(&self.past_end(true))]
    }

    fn gap(&self) -> f64 {
        GAP * self.sizes.grown
    }

    /// A small pointer that goes on past an end of the scale.
    fn past_end(&self, is_high: bool) -> Vec<Point> {
        let (end, way) = if is_high { (START + SWEEP, 1.0) } else { (START, -1.0) };
        let (middle, half) = (PAST_END * self.radius, 6.0 * self.sizes.grown);
        let at = |along: f64, out: f64| toward([0.0, 0.0], end + way * along * self.sizes.grown / middle, middle + out);
        vec![at(6.0, -half), at(6.0, half), at(18.0, 0.0)]
    }

    /// What doesn't depend on a view.
    pub fn fixed(&self, of: &ChannelId, pivot: Point) -> Vec<Mark> {
        let mark = |kind, shape, color| Mark { of: Some(of.clone()), kind, shape, color };
        let thin = self.sizes.thin;
        let mut marks = vec![mark(Kind::Dial, Shape::Arc { center: pivot, radius: self.radius, from: START, to: START + SWEEP, width: thin }, Color::Dim)];
        for tick in &self.ticks {
            let from = if tick.label.is_some() { LONG_TICK } else { SHORT_TICK };
            marks.push(mark(
                Kind::Tick { label: tick.label.clone() },
                self.ray(pivot, tick.share, [from * self.radius, self.radius], Stroke::Solid { width: thin }),
                Color::Dim,
            ));
        }
        marks.extend(self.numbers.iter().chain([&self.unit]).map(|line| mark(Kind::Text, Shape::Text(line.clone().moved(pivot)), Color::Dim)));
        marks
    }

    /// What a view shows on it.
    pub fn live(&self, face: &Face, pivot: Point, reading: &Reading) -> Vec<Mark> {
        let mark = |kind, shape, color| Mark { of: Some(reading.channel.clone()), kind, shape, color };
        let thin = self.sizes.thin;
        let [from, to] = reading.band.map(|edge| self.scale.share(edge));
        let outer = BAND[1] * self.radius;
        let inner = (BAND[0] * self.radius).min(outer - DEEP * thin);
        let sector = Sector { center: pivot, inner, outer, from: direction(from), to: direction(to) };
        let hatching = Shape::Paths { paths: sector.hatched(6.0 * thin), width: thin };
        let around = |radius| Shape::Arc { center: pivot, radius, from: sector.from, to: sector.to, width: thin };
        let edge = |share| self.ray(pivot, share, [inner, outer], Stroke::Solid { width: thin });
        let pointer = self.ray(pivot, self.scale.share(reading.plan), [POINTER * inner, inner], Stroke::Hollow { width: thin, base: 8.0 * thin });
        let mut marks = vec![
            mark(Kind::Band, hatching, Color::Dim),
            mark(Kind::PlanPointer, pointer, Color::Ink),
            mark(Kind::Band, around(inner), Color::Ink),
            mark(Kind::Band, around(outer), Color::Ink),
            mark(Kind::BandEdge, edge(from), Color::Ink),
            mark(Kind::BandEdge, edge(to), Color::Ink),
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
            marks.push(mark(Kind::Needle, self.ray(pivot, share.clamp(0.0, 1.0), [0.0, NEEDLE * self.radius], stroke), color));
            let [low, high] = self.scale.ends.map(|end| self.scale.shown(end));
            words = printed(self.scale.shown(live), digits(high - low, reading.band.map(|edge| self.scale.shown(edge))));
        }
        let figure = face.line(&words, self.sizes.figure);
        let end = [self.unit.place.left - self.gap() - figure.place.right() + pivot[0], self.unit.start[1] + pivot[1]];
        marks.push(mark(Kind::Figure, Shape::Text(figure.moved(end)), Color::Ink));
        marks
    }

    /// A line on the ray from the pivot to this place on the scale, between two distances from the pivot.
    fn ray(&self, pivot: Point, share: f64, from_to: [f64; 2], stroke: Stroke) -> Shape {
        let [[x1, y1], [x2, y2]] = from_to.map(|distance| toward(pivot, direction(share), distance));
        Shape::Line { ends: [x1, y1, x2, y2], stroke }
    }
}

/// The unit of a gauge, and the room for its figure and that unit. The upper edge isn't settled yet.
fn figure(face: &Face, scale: Scale, sizes: Sizes) -> (Line, Rect) {
    let ([low, high], gap) = (scale.ends.map(|end| scale.shown(end)), GAP * sizes.grown);
    let long = high - low;
    let line = |value: f64| face.line(&printed(value, digits(long, [0.0, 0.0])), sizes.figure).place;
    let widest = |values: [f64; 2]| values.map(|value| line(value).width).into_iter().fold(0.0, f64::max);
    let unit = face.line(scale.unit.shown(0.0).1, sizes.unit);
    // A value on the scale stands in the middle together with its unit. One past an end reaches farther to the left.
    let right = (widest([low, high]) + gap + unit.place.width) / 2.0;
    let past = widest([low - FARTHEST * long, high + FARTHEST * long]);
    let room = past + gap + unit.place.width;
    let height = line(0.0).height.max(sizes.figure + unit.place.bottom());
    let unit = unit.clone().moved([right - unit.place.right(), sizes.figure]);
    (unit, Rect { left: right - room, top: 0.0, width: room, height })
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
