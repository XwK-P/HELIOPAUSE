//! What happens on the way of a coasting craft (ORB-M8), found on the polynomials of a step.
//!
//! Each condition is a curve that is above zero on one of its two sides. The curve is a polynomial in Bernstein form, so its
//! coefficients prove whether a stretch holds a crossing, and no pair of crossings is missed however close together they are.

use alloc::vec::Vec;
use core::array::from_fn;

use helio_ephemeris::Ephemeris;
use helio_frames::{BodyId, FrameId};
use helio_math::bernstein::Bernstein;
use helio_math::{DVec3, max, sqrt};
use helio_time::{SimDuration, SimTime};

use crate::coast::Sides;
use crate::step::Path;

/// A craft leaves a sphere of influence this many times its radius, so that it can't flicker at the edge (ORB-M6).
pub const LEAVES_AT: f64 = 1.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Periapsis,
    Apoapsis,
    AscendingNode,
    DescendingNode,
    Enter,
    Leave,
    Closest,
    Impact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// The first tick at which it has happened.
    pub at: SimTime,
    pub kind: EventKind,
    pub body: BodyId,
}

/// A condition that can change sides. Those of one time happen in this order, and those of one kind in that of the bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watch {
    /// Moving away from the origin.
    Outbound,
    /// On the side of the origin's equator to which its pole points.
    Above,
    /// Inside a sphere of influence.
    Inside(BodyId),
    /// Below the ground.
    Underground(BodyId),
    /// Moving away from the target of this number.
    Receding(usize),
}

/// A change of sides.
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub at: SimTime,
    pub watch: Watch,
    /// The side from then on.
    pub side: bool,
}

impl Crossing {
    /// Coming back above ground and getting nearer to a target again are no events.
    pub fn event(&self, origin: BodyId, targets: &[BodyId]) -> Option<Event> {
        let (kind, body) = match (self.watch, self.side) {
            (Watch::Outbound, true) => (EventKind::Periapsis, origin),
            (Watch::Outbound, false) => (EventKind::Apoapsis, origin),
            (Watch::Above, true) => (EventKind::AscendingNode, origin),
            (Watch::Above, false) => (EventKind::DescendingNode, origin),
            (Watch::Inside(body), true) => (EventKind::Enter, body),
            (Watch::Inside(body), false) => (EventKind::Leave, body),
            (Watch::Underground(body), true) => (EventKind::Impact, body),
            (Watch::Receding(n), true) => (EventKind::Closest, targets[n]),
            (Watch::Underground(_) | Watch::Receding(_), false) => return None,
        };
        Some(Event { at: self.at, kind, body })
    }
}

/// One step of a craft among the bodies.
pub struct Sweep<'a> {
    pub sky: &'a Ephemeris,
    pub origin: BodyId,
    pub targets: &'a [BodyId],
    pub path: &'a Path,
    /// Place and velocity from the origin along the step.
    craft: [[Bernstein; 3]; 2],
    /// Where the craft and the bodies are at the start, from the origin.
    first: DVec3,
    places: &'a [DVec3],
    /// The craft gets no farther than this from where it starts.
    reach: f64,
}

impl<'a> Sweep<'a> {
    /// `places` are those of all bodies at the start of the step, from the origin.
    pub fn new(sky: &'a Ephemeris, origin: BodyId, targets: &'a [BodyId], path: &'a Path, places: &'a [DVec3]) -> Sweep<'a> {
        let craft = path.polynomials();
        let first = path.at(path.start).r;
        let far: [f64; 3] = from_fn(|axis| {
            let (low, high) = craft[0][axis].bounds();
            max(first.to_array()[axis] - low, high - first.to_array()[axis])
        });
        Sweep { sky, origin, targets, path, craft, first, places, reach: DVec3::from(far).length() }
    }

    /// Every change of sides during the step, in the order in which they happen.
    pub fn crossings(&self, sides: &Sides) -> Vec<Crossing> {
        let mut found = Vec::new();
        for watch in sides.watches(self.sky) {
            let (mut side, mut after) = (sides.get(watch), self.path.start);
            while let Some(at) = self.next(watch, side, after) {
                side = !side;
                found.push(Crossing { at, watch, side });
                after = at;
            }
        }
        // It keeps the order of the watches among those of one time.
        found.sort_by_key(|c| c.at);
        found
    }

    /// The first time after another at which a condition is no longer on this side.
    fn next(&self, watch: Watch, side: bool, after: SimTime) -> Option<SimTime> {
        if self.is_out_of_reach(watch, side) {
            return None;
        }
        let end = self.path.end();
        let mut from = after;
        while from < end {
            let (curve, to) = self.curve(watch, side, from);
            if let Some(at) = crossing(&curve, from, to, !side) {
                return Some(at.max(after.plus_ticks(1)));
            }
            from = to;
        }
        None
    }

    /// Whether neither the craft nor the body can move far enough for a crossing. This spares nearly all of the work.
    fn is_out_of_reach(&self, watch: Watch, side: bool) -> bool {
        let (Watch::Inside(body) | Watch::Underground(body)) = watch else { return false };
        let limit = self.limit(watch, side);
        let distance = (self.places[usize::from(body.0)] - self.first).length();
        // And a meter for rounding.
        let change = self.reach + self.sky.speed_limit(body, FrameId::Body(self.origin)) * self.path.length.seconds() + 1.0;
        if side { distance + change < limit } else { distance - change > limit }
    }

    /// The distance at which a condition changes from this side to the other, m.
    fn limit(&self, watch: Watch, side: bool) -> f64 {
        match watch {
            Watch::Inside(body) => self.sky.body(body).sphere.unwrap_or(0.0) * if side { LEAVES_AT } else { 1.0 },
            Watch::Underground(body) => self.sky.body(body).radius,
            _ => 0.0,
        }
    }

    /// The curve of a condition from a time on, and the time up to which it is one polynomial.
    fn curve(&self, watch: Watch, side: bool, from: SimTime) -> (Bernstein, SimTime) {
        match watch {
            Watch::Outbound => {
                let ([r, v], to) = self.craft_from(self.origin, from);
                (dot(&r, &v), to)
            }
            Watch::Above => {
                let (pole, to) = self.sky.pole_path(self.origin, from, self.path.end());
                (dot(&self.part(&self.craft[0], from, to), &pole), to)
            }
            Watch::Receding(target) => {
                let ([r, v], to) = self.craft_from(self.targets[target], from);
                (dot(&r, &v), to)
            }
            Watch::Inside(body) | Watch::Underground(body) => {
                let limit = self.limit(watch, side);
                let ([r, _], to) = self.craft_from(body, from);
                (dot(&r, &r).scaled(-1.0).plus_constant(limit * limit), to)
            }
        }
    }

    fn part(&self, of: &[Bernstein; 3], from: SimTime, to: SimTime) -> [Bernstein; 3] {
        let way = |t: SimTime| t.since(self.path.start).0 as f64 / self.path.length.0 as f64;
        of.map(|p| p.part(way(from), way(to)))
    }

    /// Place and velocity of the craft from a body, from a time to the next joint of the tables that lie between the two.
    fn craft_from(&self, body: BodyId, from: SimTime) -> ([[Bernstein; 3]; 2], SimTime) {
        let origin = FrameId::Body(self.origin);
        let end = self.path.end();
        let to = self.sky.next_joint(body, origin, from).map_or(end, |joint| joint.min(end));
        let craft = self.craft.each_ref().map(|p| self.part(p, from, to));
        if body == self.origin {
            return (craft, to);
        }
        let other = self.sky.path(body, origin, from, to);
        (from_fn(|i| from_fn(|axis| craft[i][axis].minus(&other[i][axis]))), to)
    }
}

fn dot(a: &[Bernstein; 3], b: &[Bernstein; 3]) -> Bernstein {
    a[0].times(&b[0]).plus(&a[1].times(&b[1])).plus(&a[2].times(&b[2]))
}

/// The first tick at which a curve has come over to this side (`true` is above zero). Until now it was on the other.
///
/// The same crossing can lie just before and just after a joint, or on neither side of it, because a place moves there by up to a
/// centimeter. A curve that starts on the wanted side and heads for the other is just catching up with a crossing that has
/// been told. One that heads away has jumped over it, so it is told now.
fn crossing(curve: &Bernstein, from: SimTime, to: SimTime, wanted: bool) -> Option<SimTime> {
    if curve.starts_above() != Some(wanted) || curve.sign_changes() == 0 || curve.starts_rising() == wanted {
        return first(curve, from, to, wanted);
    }
    let back = first(curve, from, to, !wanted)?;
    first(&curve.part(way(from, to, back), 1.0), back, to, wanted)
}

fn way(from: SimTime, to: SimTime, at: SimTime) -> f64 {
    at.since(from).0 as f64 / to.since(from).0 as f64
}

/// The first tick at which a curve is on a side.
fn first(curve: &Bernstein, from: SimTime, to: SimTime, wanted: bool) -> Option<SimTime> {
    if curve.starts_above() == Some(wanted) {
        return Some(from);
    }
    let changes = curve.sign_changes();
    let SimDuration(ticks) = to.since(from);
    if changes == 0 {
        None
    } else if ticks <= 1 {
        (curve.ends_above() == Some(wanted)).then_some(to)
    } else if changes == 1 {
        Some(locate(curve, from, to, wanted))
    } else {
        let middle = from.plus_ticks(ticks / 2);
        let (before, after) = curve.split(way(from, to, middle));
        first(&before, from, middle, wanted).or_else(|| first(&after, middle, to, wanted))
    }
}

/// The one crossing, to a tick.
fn locate(curve: &Bernstein, from: SimTime, to: SimTime, wanted: bool) -> SimTime {
    let (mut before, mut after) = (from, to);
    while after.since(before).0 > 1 {
        let middle = before.plus_ticks(after.since(before).0 / 2);
        if (curve.at(way(from, to, middle)) > 0.0) == wanted {
            after = middle;
        } else {
            before = middle;
        }
    }
    after
}

/// The side of a condition: above zero, or at zero and rising.
pub fn side(value: f64, rate: f64) -> bool {
    value > 0.0 || (value == 0.0 && rate > 0.0)
}

/// Whether a craft is within a distance.
pub fn is_within(d: DVec3, limit: f64) -> bool {
    sqrt(d.length_squared()) < limit
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: SimTime = SimTime(-1000);

    /// (x − a)(x − b)… on ten million ticks.
    fn with_zeros(zeros: &[f64]) -> Bernstein {
        let one = Bernstein::constant(1.0);
        zeros.iter().fold(one, |p, z| p.times(&one.times_from_start().plus_constant(-z)))
    }

    fn all(curve: &Bernstein, mut side: bool) -> Vec<i64> {
        let (end, mut after, mut found) = (START.plus_ticks(10_000_000), START, Vec::new());
        while let Some(at) = crossing(&curve.part(way(START, end, after), 1.0), after, end, !side) {
            found.push(at.since(START).0);
            (side, after) = (!side, at.max(after.plus_ticks(1)));
        }
        found
    }

    #[test]
    fn finds_every_crossing_to_a_tick() {
        let near = |found: Vec<i64>, known: &[i64]| found.len() == known.len() && found.iter().zip(known).all(|(a, b)| (a - b).abs() <= 1);
        assert!(near(all(&with_zeros(&[0.25, 0.5, 0.8]), false), &[2_500_000, 5_000_000, 8_000_000]));
        // A hundredth of a second apart, and past the zero by a hair.
        assert!(near(all(&with_zeros(&[0.3, 0.301]), true), &[3_000_000, 3_010_000]));
        assert!(all(&with_zeros(&[0.3, 0.3]).plus_constant(1e-9), true).is_empty());
        assert!(all(&with_zeros(&[-0.1, 1.2]), false).is_empty());
    }

    #[test]
    fn a_crossing_at_a_joint_is_told_once() {
        // Told just before the joint, and the next curve comes a little late.
        assert_eq!(all(&with_zeros(&[1e-6]), true), [] as [i64; 0]);
        // Not told, and the next curve starts past it.
        assert_eq!(all(&with_zeros(&[-1e-6]), false), [0]);
        // The same with another crossing later on.
        assert_eq!(all(&with_zeros(&[1e-6, 0.5]).scaled(-1.0), true).len(), 1);
        assert_eq!(all(&with_zeros(&[-1e-6, 0.5]).scaled(-1.0), false).len(), 2);
    }
}
