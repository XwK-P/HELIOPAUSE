//! Coasting flight: whole steps, each up to where something ends it (ORB-M4 and ORB-M6).

use alloc::vec::Vec;

use helio_ephemeris::Ephemeris;
use helio_frames::{BodyId, FrameId, Shift, State};
use helio_math::{clamp, max, min, sqrt};
use helio_time::{Moment, SimDuration, SimTime, TICKS_PER_DAY, TICKS_PER_SECOND};

use crate::events::{Crossing, Event, EventKind, Sweep, Watch, is_within, side};
use crate::field::{Bulk, Field};
use crate::step::{Path, Step};

/// The place may be off by this much after a step, m, or by this share of the distance to the origin.
const TOLERANCE: (f64, f64) = (1e-3, 1e-14);
/// The first step after anything has changed the craft, over Γ.
const FIRST_STEP: f64 = 0.01;
/// A step takes no more than this share of the time in which the craft would get to a body.
const SHARE_OF_THE_WAY: f64 = 0.25;
/// Among bodies that hardly pull a step would grow without end. Ours, so that the ticks of a step are exact as a double.
const LONGEST: i64 = 1000 * TICKS_PER_DAY;

helio_math::state! {
    /// A coasting craft at its anchor, the start of a step. The integrator remembers nothing else.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Coast {
        saved pub at: SimTime,
        /// The body that the numbers are kept about.
        saved pub origin: BodyId,
        /// From the center of the origin.
        saved pub state: State,
        /// How long the next step should be, unless something ends it sooner.
        saved pub step: SimDuration,
        saved pub sides: Sides,
    }
}

helio_math::state! {
    /// On which side of each condition the craft is. An event is a change of sides, so none is told twice.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Sides {
        /// Moving away from the origin.
        saved pub outbound: bool,
        /// On the side of the origin's equator to which its pole points.
        saved pub above: bool,
        /// For each body, whether the craft is in its sphere of influence.
        saved pub inside: Vec<bool>,
        /// For each body, whether the craft is below the ground.
        saved pub underground: Vec<bool>,
        /// For each target, whether the craft moves away from it.
        saved pub receding: Vec<bool>,
    }
}

fn number(n: usize) -> BodyId {
    BodyId(n as u16)
}

impl Sides {
    pub fn watches(&self, sky: &Ephemeris) -> impl Iterator<Item = Watch> {
        let bodies = || (0..self.inside.len()).map(number);
        let spheres = bodies().filter(|id| sky.body(*id).sphere.is_some()).map(Watch::Inside);
        let grounds = bodies().map(Watch::Underground);
        [Watch::Outbound, Watch::Above].into_iter().chain(spheres).chain(grounds).chain((0..self.receding.len()).map(Watch::Receding))
    }

    fn side(&mut self, watch: Watch) -> &mut bool {
        match watch {
            Watch::Outbound => &mut self.outbound,
            Watch::Above => &mut self.above,
            Watch::Inside(body) => &mut self.inside[usize::from(body.0)],
            Watch::Underground(body) => &mut self.underground[usize::from(body.0)],
            Watch::Receding(target) => &mut self.receding[target],
        }
    }

    pub fn get(&self, watch: Watch) -> bool {
        match watch {
            Watch::Outbound => self.outbound,
            Watch::Above => self.above,
            Watch::Inside(body) => self.inside[usize::from(body.0)],
            Watch::Underground(body) => self.underground[usize::from(body.0)],
            Watch::Receding(target) => self.receding[target],
        }
    }

    fn after(mut self, crossings: &[Crossing], at: SimTime) -> Sides {
        for c in crossings.iter().filter(|c| c.at <= at) {
            *self.side(c.watch) = c.side;
        }
        self
    }
}

/// One step of a craft and what happened during it.
#[derive(Clone, Debug)]
pub struct Leg {
    /// The body that the path is measured from.
    pub origin: BodyId,
    /// It holds up to `until` and may go on beyond that.
    pub path: Path,
    pub until: SimTime,
    /// After the start and up to `until`, in order.
    pub events: Vec<Event>,
    /// The craft from then on. `None` if it has hit something.
    pub after: Option<Coast>,
    crossings: Vec<Crossing>,
}

/// Why there is no next step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLeg {
    /// The sky isn't known any further.
    EndOfSky,
    /// The craft's numbers aren't finite any more, as at the center of a body. This is a fault (docs/tech/02, section 16).
    Fault,
}

/// Everything that a coasting craft's path depends on but its own motion.
#[derive(Clone, Copy)]
pub struct Flight<'a> {
    pub sky: &'a Ephemeris,
    pub bulk: Bulk,
    /// Closest approaches are found to these.
    pub targets: &'a [BodyId],
    /// The body that the numbers are kept about whatever the spheres of influence say.
    pub held: Option<BodyId>,
}

impl Flight<'_> {
    /// A craft that starts here, measured from the barycenter or from a body.
    pub fn begin(&self, at: SimTime, from: FrameId, state: State) -> Coast {
        let seen_from = |body: BodyId| self.sky.shift(from, FrameId::Body(body), at.into()).apply(state, from);
        let within = |limit: fn(&helio_ephemeris::Body) -> f64| self.sky.bodies().map(|(id, body)| is_within(seen_from(id).r, limit(body))).collect();
        let inside: Vec<bool> = within(|body| body.sphere.unwrap_or(0.0));
        let receding = self.targets.iter().map(|target| seen_from(*target)).map(|s| s.r.dot(s.v) >= 0.0).collect();
        let sides = Sides { outbound: false, above: false, inside, underground: within(|body| body.radius), receding };
        let origin = self.origin(&sides);
        let first = Coast { at, origin, state: seen_from(origin), step: SimDuration(1), sides };
        self.start_anew(first)
    }

    /// The body that the numbers belong to: the smallest sphere of influence that holds the craft, or else the body without one.
    fn origin(&self, sides: &Sides) -> BodyId {
        let size = |id: &BodyId| self.sky.body(*id).sphere;
        let holding = self.sky.bodies().map(|(id, _)| id).filter(|id| size(id).is_none() || sides.inside[usize::from(id.0)]);
        let smaller = |a: BodyId, b: BodyId| match (size(&a), size(&b)) {
            (_, None) => a,
            (Some(a_size), Some(b_size)) if a_size <= b_size => a,
            _ => b,
        };
        self.held.or(holding.reduce(smaller)).unwrap_or(BodyId(0))
    }

    /// Keeps the numbers about the body that they belong to from now on, and by the segments that begin now. `earlier` is a
    /// time in the segments that the numbers were kept by. The craft itself doesn't move (ORB-M6). Step control starts anew.
    pub fn settle(&self, craft: Coast, earlier: SimTime) -> Coast {
        let (at, old, origin) = (craft.at, craft.origin, self.origin(&craft.sides));
        let craft = craft.shifted(self.sky.jump(old, earlier, at), old);
        if origin == old {
            return self.pace(craft);
        }
        self.start_anew(craft.shifted(self.sky.shift(FrameId::Body(old), FrameId::Body(origin), at.into()), origin))
    }

    /// The sides about a new origin, and the first step.
    fn start_anew(&self, mut craft: Coast) -> Coast {
        let Coast { at, origin, state, .. } = craft;
        let rate = Field::new(self.sky, origin, at, self.bulk).rate(at.into(), state);
        let pole = self.sky.axes(origin, at.into()).pole;
        craft.sides.outbound = side(state.r.dot(state.v), state.v.length_squared() + state.r.dot(rate.v));
        craft.sides.above = side(state.r.dot(pole), state.v.dot(pole));
        self.pace(craft)
    }

    /// Step control from the beginning.
    fn pace(&self, craft: Coast) -> Coast {
        let pace = Field::new(self.sky, craft.origin, craft.at, self.bulk).pace(craft.at, craft.state);
        Coast { step: ticks(FIRST_STEP / pace), ..craft }
    }

    /// The next step and everything that happens during it. `work` counts how often the forces are worked out.
    pub fn leg(&self, craft: &Coast, work: &mut u64) -> Result<Leg, NoLeg> {
        let (_, last) = self.sky.known();
        if craft.at >= last {
            return Err(NoLeg::EndOfSky);
        }
        let joint = self.sky.next_joint(craft.origin, FrameId::Barycentric, craft.at);
        // A change of origin that came after the last grid time of the step before.
        let due = (self.origin(&craft.sides) != craft.origin).then(|| craft.at.plus_ticks(1).ceil_to_grid());
        let end = [joint, due].into_iter().flatten().fold(last, SimTime::min);
        let mut field = Field::new(self.sky, craft.origin, craft.at, self.bulk);
        let (step, next) = self.step(&mut field, craft, end);
        let at_end = step.last;
        let path = step.path(&mut |at, state| field.rate(at, state));
        if !path.is_finite() {
            return Err(NoLeg::Fault);
        }
        let crossings = self.crossings(&mut field, craft, &path);
        let until = self.change_of_origin(craft, &crossings).map_or(path.end(), |at| at.min(path.end()));
        let mut leg = Leg { origin: craft.origin, path, until, events: Vec::new(), after: None, crossings };
        let state = if until == leg.path.end() { at_end } else { self.state_at(&mut field, craft, until) };
        *work += field.evaluations;
        leg.close(self, craft, state, next, joint == Some(until));
        Ok(leg)
    }

    fn crossings(&self, field: &mut Field, craft: &Coast, path: &Path) -> Vec<Crossing> {
        let places = field.places(craft.at);
        Sweep::new(self.sky, craft.origin, self.targets, path, places).crossings(&craft.sides)
    }

    /// One accepted step from the craft's anchor, no farther than `end`, and how long the one after it should be.
    fn step(&self, field: &mut Field, craft: &Coast, end: SimTime) -> (Step, SimDuration) {
        let Coast { at, state, .. } = *craft;
        let place = max(TOLERANCE.0, TOLERANCE.1 * state.r.length());
        let tolerance = (place, place * field.pace(at, state));
        let farthest = end.since(at).0.min(self.near_bodies(field, craft).0).min(LONGEST);
        let mut length = SimDuration(craft.step.0.min(farthest).max(1));
        let first = field.rate(at.into(), state);
        loop {
            let step = Step::take(&mut |at, state| field.rate(at, state), at, state, first, length);
            let error = step.error(tolerance);
            let next = SimDuration(max(1.0, length.0 as f64 * growth(error)) as i64);
            // Nothing is shorter than a tick, so that one counts whatever its error.
            if error <= 1.0 || length.0 == 1 {
                return (step, next);
            }
            length = next;
        }
    }

    /// How long a step may be, so that it can't jump over a small body.
    fn near_bodies(&self, field: &mut Field, craft: &Coast) -> SimDuration {
        let Coast { at, origin, state, .. } = *craft;
        let from = FrameId::Body(origin);
        let speed = state.v.length();
        let mut least = f64::INFINITY;
        for ((id, _), place) in self.sky.bodies().zip(field.places(at)) {
            let distance = (*place - state.r).length();
            // The exact speed matters only where the highest one would.
            if id == origin || distance >= least * (speed + self.sky.speed_limit(id, from)) {
                continue;
            }
            let v = self.sky.state(id, from, Moment::from(at)).v - state.v;
            least = min(least, distance / v.length());
        }
        ticks(SHARE_OF_THE_WAY * least)
    }

    /// Where the craft is at a time inside a step, by one shorter step from its start.
    fn state_at(&self, field: &mut Field, craft: &Coast, at: SimTime) -> State {
        let first = field.rate(craft.at.into(), craft.state);
        Step::take(&mut |at, state| field.rate(at, state), craft.at, craft.state, first, at.since(craft.at)).last
    }

    /// The first grid time after a crossing at which the numbers belong to another body.
    fn change_of_origin(&self, craft: &Coast, crossings: &[Crossing]) -> Option<SimTime> {
        let edges = crossings.iter().filter(|c| matches!(c.watch, Watch::Inside(_)));
        edges.map(|c| c.at.ceil_to_grid()).find(|at| self.origin(&craft.sides.clone().after(crossings, *at)) != craft.origin)
    }

    /// The craft at a grid time during its leg, as a command finds it: the path before stands, and this is a new anchor. What
    /// changes the craft there then calls `settle`, which starts step control anew.
    pub fn cut(&self, craft: &Coast, leg: &Leg, at: SimTime, work: &mut u64) -> Coast {
        let mut field = Field::new(self.sky, craft.origin, craft.at, self.bulk);
        let state = if at == craft.at { craft.state } else { self.state_at(&mut field, craft, at) };
        *work += field.evaluations;
        let sides = craft.sides.clone().after(&leg.crossings, at);
        Coast { at, state, sides, ..craft.clone() }
    }
}

impl Coast {
    /// The same craft with its numbers about another origin. Nothing else changes an origin.
    fn shifted(self, shift: Shift, origin: BodyId) -> Coast {
        debug_assert!(shift.to == FrameId::Body(origin));
        Coast { state: shift.apply(self.state, FrameId::Body(self.origin)), origin, ..self }
    }
}

impl Leg {
    /// Works out the events and how the craft goes on.
    fn close(&mut self, flight: &Flight, craft: &Coast, state: State, step: SimDuration, is_joint: bool) {
        let told = self.crossings.iter().filter(|c| c.at <= self.until);
        for event in told.filter_map(|c| c.event(self.origin, flight.targets)) {
            self.events.push(event);
            if event.kind == EventKind::Impact {
                self.until = event.at;
                return;
            }
        }
        let sides = craft.sides.clone().after(&self.crossings, self.until);
        let is_another_origin = self.until.is_on_grid() && flight.origin(&sides) != self.origin;
        let after = Coast { at: self.until, origin: self.origin, state, step, sides };
        self.after = Some(if is_joint || is_another_origin { flight.settle(after, craft.at) } else { after });
    }

    /// Where the craft is at a time during the leg, measured from the barycenter or from a body. The path is kept by the
    /// segments of its start, also at the joint that may end it, where the sky already goes by the next ones.
    pub fn seen_from(&self, sky: &Ephemeris, from: FrameId, at: SimTime) -> State {
        let own = FrameId::Body(self.origin);
        let state = sky.jump(self.origin, self.path.start, at).apply(self.path.at(at), own);
        sky.shift(own, from, at.into()).apply(state, own)
    }
}

/// What to multiply a step by after one with this error: 0.9 over its eighth root, from ¼ to 4.
pub fn growth(error: f64) -> f64 {
    if error == 0.0 {
        4.0
    } else if error.is_finite() {
        clamp(0.9 / sqrt(sqrt(sqrt(error))), 0.25, 4.0)
    } else {
        0.25
    }
}

/// Seconds as whole ticks, rounded down.
fn ticks(seconds: f64) -> SimDuration {
    SimDuration(clamp(seconds * TICKS_PER_SECOND as f64, 1.0, LONGEST as f64) as i64)
}
