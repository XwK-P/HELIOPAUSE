//! Where the Sun, the planets and the Moon are, and how they turn (docs/simulation/01-orbital-mechanics.md, ORB-M1).
//!
//! `Ephemeris::from_file` reads the real sky. `Ephemeris::at_rest` makes one in which the right answers are known in closed
//! form, and which has no first or last date.
//!
//! Times outside `known` are a mistake of the caller, and so is a joint between two times where none may be. Where a place or a
//! path is asked for, a debug build stops at both.
#![no_std]
extern crate alloc;

mod bodies;
mod file;
mod rotation;
mod table;

use alloc::string::String;
use alloc::vec::Vec;

pub use file::{FIRST, LAST, WrongFile};
use helio_frames::{Axes, BodyId, FrameId, Shift, State};
use helio_math::DVec3;
use helio_math::bernstein::Bernstein;
use helio_math::digest::Digest;
use helio_time::{Moment, SimTime};
use rotation::Rotation;
pub use table::Motion;
use table::Table;

/// A body, or a planet and its moons taken as one mass.
pub struct Body {
    pub name: String,
    /// Gravitational parameter, m³/s².
    pub gm: f64,
    /// Mean radius of the ground, m.
    pub radius: f64,
    /// Radius of the sphere of influence, m. One body has none: it is the origin where no sphere holds the craft.
    pub sphere: Option<f64>,
    /// The planet that a moon goes around.
    pub planet: Option<BodyId>,
    /// `None` for a body that doesn't turn.
    rotation: Option<Rotation>,
}

impl Body {
    /// One that stays at rest and doesn't turn.
    pub fn still(name: &str, gm: f64, radius: f64, sphere: Option<f64>) -> Body {
        Body { name: name.into(), gm, radius, sphere, planet: None, rotation: None }
    }
}

/// How many tables the difference between two places can need: the Earth's or the Moon's two, and another body's.
const MOST: usize = 3;

/// A place as a fixed point and a sum of tables, each times a number.
#[derive(Clone, Copy, Debug)]
struct Place {
    at: DVec3,
    count: usize,
    terms: [(usize, f64); MOST],
}

impl Place {
    fn sum(at: DVec3, terms: &[(usize, f64)]) -> Place {
        let mut place = Place { at, count: 0, terms: [(0, 0.0); MOST] };
        for (table, share) in terms {
            place.add(*table, *share);
        }
        place
    }

    /// A table that both places need drops out before anything is rounded.
    fn add(&mut self, table: usize, share: f64) {
        let Some(n) = self.terms().iter().position(|(t, _)| *t == table) else {
            self.terms[self.count] = (table, share);
            self.count += 1;
            return;
        };
        self.terms[n].1 += share;
        if self.terms[n].1 == 0.0 {
            self.count -= 1;
            self.terms.copy_within(n + 1..=self.count, n);
        }
    }

    fn from(mut self, origin: &Place) -> Place {
        self.at = self.at - origin.at;
        for (table, share) in origin.terms() {
            self.add(*table, -share);
        }
        self
    }

    fn terms(&self) -> &[(usize, f64)] {
        &self.terms[..self.count]
    }
}

/// The sky. It never changes, so any number of threads can read one.
pub struct Ephemeris {
    bodies: Vec<Body>,
    tables: Vec<Table>,
    /// From the barycenter.
    places: Vec<Place>,
    /// From each body, one row after the other.
    between: Vec<Place>,
    sun: Option<BodyId>,
    known: (SimTime, SimTime),
    digest: u64,
}

impl Ephemeris {
    /// The real sky, from the bytes of `tables/planets.bin`.
    pub fn from_file(file: &[u8]) -> Result<Ephemeris, WrongFile> {
        let (tables, rotations) = file::read(file)?;
        let (bodies, places) = bodies::real(rotations);
        let mut digest = Digest::default();
        for word in file.chunks(8) {
            digest.word(word.iter().fold(0, |sum, byte| sum << 8 | u64::from(*byte)));
        }
        Ok(Ephemeris::new(bodies, places, tables, (FIRST, LAST), digest))
    }

    /// A sky in which each body stays at its place, for as long as half of all times. The Sun's relativity term and its light come from a body named
    /// `sun`, if there is one.
    pub fn at_rest(bodies: Vec<(Body, DVec3)>) -> Ephemeris {
        let (bodies, places): (Vec<Body>, Vec<Place>) = bodies.into_iter().map(|(body, at)| (body, Place::sum(at, &[]))).unzip();
        let mut digest = Digest::default();
        for place in &places {
            digest.numbers(&place.at.to_array());
        }
        // The other half is room to count in, so that no time near the end can overflow.
        let half = i64::MAX / 2;
        Ephemeris::new(bodies, places, Vec::new(), (SimTime(-half), SimTime(half)), digest)
    }

    fn new(bodies: Vec<Body>, places: Vec<Place>, tables: Vec<Table>, known: (SimTime, SimTime), mut digest: Digest) -> Ephemeris {
        for body in &bodies {
            digest.text(&body.name);
            digest.numbers(&[body.gm, body.radius, body.sphere.unwrap_or(0.0)]);
            digest.word(body.planet.map_or(u64::MAX, |planet| u64::from(planet.0)));
        }
        let between = places.iter().flat_map(|origin| places.iter().map(|place| place.from(origin))).collect();
        let sun = bodies.iter().position(|b| b.name == "sun").map(|n| BodyId(n as u16));
        Ephemeris { bodies, tables, places, between, sun, known, digest: digest.finish() }
    }

    /// Equal for equal skies.
    pub fn digest(&self) -> u64 {
        self.digest
    }

    /// The first and the last time at which the bodies are known, both included.
    pub fn known(&self) -> (SimTime, SimTime) {
        self.known
    }

    pub fn is_known(&self, at: SimTime) -> bool {
        (self.known.0..=self.known.1).contains(&at)
    }

    /// All bodies in the order of their numbers. In the real sky these are the Sun, the planets and then the Moon.
    pub fn bodies(&self) -> impl Iterator<Item = (BodyId, &Body)> {
        self.bodies.iter().enumerate().map(|(n, body)| (BodyId(n as u16), body))
    }

    pub fn body(&self, id: BodyId) -> &Body {
        &self.bodies[usize::from(id.0)]
    }

    pub fn find(&self, name: &str) -> Option<BodyId> {
        self.bodies().find(|(_, body)| body.name == name).map(|(id, _)| id)
    }

    pub fn sun(&self) -> Option<BodyId> {
        self.sun
    }

    fn place(&self, body: BodyId, from: FrameId) -> &Place {
        let n = usize::from(body.0);
        match from {
            FrameId::Barycentric => &self.places[n],
            FrameId::Body(origin) => &self.between[usize::from(origin.0) * self.bodies.len() + n],
        }
    }

    /// Where a body is and how it moves. At a joint of a table the segment counts that begins there.
    pub fn state(&self, body: BodyId, from: FrameId, at: Moment) -> State {
        debug_assert!(self.is_known(at.tick));
        let place = self.place(body, from);
        let from_rest = State { r: place.at, v: DVec3::ZERO };
        place.terms().iter().fold(from_rest, |sum, (table, share)| {
            let table = &self.tables[*table];
            let motion = table.motion(table.segment(at.tick), at);
            sum + State { r: motion.r, v: motion.v } * *share
        })
    }

    /// The change from one frame to another.
    pub fn shift(&self, from: FrameId, to: FrameId, at: Moment) -> Shift {
        let by = match (from, to) {
            _ if from == to => State::default(),
            (FrameId::Body(body), _) => self.state(body, to, at),
            (FrameId::Barycentric, FrameId::Body(body)) => State::default() - self.state(body, from, at),
            (FrameId::Barycentric, FrameId::Barycentric) => State::default(),
        };
        Shift { from, to, by }
    }

    /// How far a body lies from itself where one of its segments gives way to the next: the place by the segments that hold an
    /// earlier time, from the place by those that begin now. So it takes a state from the one to the other. No joint may lie
    /// between the two times. It is zero if there is none now either (ORB-M6).
    pub fn jump(&self, body: BodyId, earlier: SimTime, now: SimTime) -> Shift {
        debug_assert!(self.holds(body, FrameId::Barycentric, earlier, now));
        let from_rest = State { r: DVec3::ZERO, v: DVec3::ZERO };
        let by = self.places[usize::from(body.0)].terms().iter().fold(from_rest, |sum, (table, share)| {
            let table = &self.tables[*table];
            let [before, after] = [earlier, now].map(|at| table.motion(table.segment(at), now.into()));
            sum + State { r: before.r - after.r, v: before.v - after.v } * *share
        });
        Shift { from: FrameId::Body(body), to: FrameId::Body(body), by }
    }

    /// The first time after this one at which the segments of a body's place change. `None` if it doesn't move, or if there is
    /// no more joint while the sky is known.
    pub fn next_joint(&self, body: BodyId, from: FrameId, after: SimTime) -> Option<SimTime> {
        let joints = self.place(body, from).terms().iter().map(|(table, _)| self.tables[*table].next_joint(after));
        joints.min().filter(|joint| self.is_known(*joint))
    }

    /// Whether a body's place is known from one time to another and no joint lies between the two.
    fn holds(&self, body: BodyId, from: FrameId, start: SimTime, end: SimTime) -> bool {
        self.is_known(start) && self.is_known(end) && self.next_joint(body, from, start).is_none_or(|joint| joint >= end)
    }

    /// A speed that a body never reaches as seen from another, m/s.
    pub fn speed_limit(&self, body: BodyId, from: FrameId) -> f64 {
        self.place(body, from).terms().iter().map(|(table, share)| share.abs() * self.tables[*table].limit).sum()
    }

    /// Place and velocity from one time to another as polynomials. No joint may lie between the two.
    pub fn path(&self, body: BodyId, from: FrameId, start: SimTime, end: SimTime) -> [[Bernstein; 3]; 2] {
        debug_assert!(self.holds(body, from, start, end));
        let place = self.place(body, from);
        let nothing = [Bernstein::constant(0.0); 3];
        let [mut r, mut v] = [place.at.to_array().map(Bernstein::constant), nothing];
        for (table, share) in place.terms() {
            let [more_r, more_v] = self.tables[*table].path(start, end);
            for i in 0..3 {
                r[i] = r[i].plus(&more_r[i].scaled(*share));
                v[i] = v[i].plus(&more_v[i].scaled(*share));
            }
        }
        [r, v]
    }

    /// The axes that turn with a body. For a system they are those of its planet.
    pub fn axes(&self, body: BodyId, at: Moment) -> Axes {
        self.body(body).rotation.as_ref().map_or(Axes::ICRF, |rotation| rotation.axes(at))
    }

    /// The direction of a body's pole from one time to another as polynomials, to about 1e-13. They reach no further than
    /// the pole is smooth, so the time at which they end is returned as well.
    pub fn pole_path(&self, body: BodyId, start: SimTime, end: SimTime) -> ([Bernstein; 3], SimTime) {
        let Some(rotation) = &self.body(body).rotation else {
            return (Axes::ICRF.pole.to_array().map(Bernstein::constant), end);
        };
        let end = end.min(start.plus(rotation.smooth_for()));
        let poles: [[f64; 3]; 7] = core::array::from_fn(|i| rotation.pole(Moment::within(start, end.since(start), i as f64 / 6.0)).to_array());
        (core::array::from_fn(|axis| Bernstein::through(&poles.map(|pole| pole[axis]))), end)
    }

    /// The sky as seen from a body whose own tables stay at the segments of this time, also at the joint that ends them and
    /// after it.
    pub fn around(&self, origin: BodyId, start: SimTime) -> Around<'_> {
        let mut fixed = [0; MOST];
        for (to, (table, _)) in fixed.iter_mut().zip(self.places[usize::from(origin.0)].terms()) {
            *to = self.tables[*table].segment(start);
        }
        Around { sky: self, origin, fixed }
    }
}

/// See `Ephemeris::around`.
pub struct Around<'a> {
    sky: &'a Ephemeris,
    origin: BodyId,
    /// The segments of the origin's tables.
    fixed: [usize; MOST],
}

impl Around<'_> {
    /// How the origin moves about the barycenter. Its acceleration is the second derivative of the polynomials.
    pub fn motion(&self, at: Moment) -> Motion {
        debug_assert!(self.sky.is_known(at.tick));
        let place = &self.sky.places[usize::from(self.origin.0)];
        let mut sum = Motion { r: place.at, ..Motion::default() };
        for ((table, share), segment) in place.terms().iter().zip(self.fixed) {
            let Motion { r, v, a } = self.sky.tables[*table].motion(segment, at);
            sum = Motion { r: sum.r + r * *share, v: sum.v + v * *share, a: sum.a + a * *share };
        }
        sum
    }

    /// Fills in the places of all bodies from the origin.
    pub fn places(&self, at: Moment, seen: &mut Seen) {
        debug_assert!(self.sky.is_known(at.tick));
        let own = self.sky.places[usize::from(self.origin.0)].terms();
        seen.tables.clear();
        seen.tables.extend(self.sky.tables.iter().enumerate().map(|(n, table)| {
            let segment = own.iter().position(|(t, _)| *t == n).map_or_else(|| table.segment(at.tick), |i| self.fixed[i]);
            table.place(segment, at)
        }));
        let row = usize::from(self.origin.0) * self.sky.bodies.len();
        seen.bodies.clear();
        seen.bodies.extend(
            self.sky.between[row..row + self.sky.bodies.len()]
                .iter()
                .map(|place| place.terms().iter().fold(place.at, |sum, (table, share)| sum + seen.tables[*table] * *share)),
        );
    }
}

/// Room for the places of all bodies, kept from one evaluation to the next.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    tables: Vec<DVec3>,
    pub bodies: Vec<DVec3>,
}

#[cfg(test)]
mod tests;
