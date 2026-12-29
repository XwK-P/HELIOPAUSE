//! What pulls and pushes a coasting craft (ORB-M5), as seen from the body its numbers are kept about.

use helio_ephemeris::{Around, Ephemeris, Seen};
use helio_frames::{BodyId, FrameId, State};
use helio_math::{DVec3, sqrt};
use helio_time::{Moment, SimTime};
use helio_units::{AU, LIGHT, SOLAR_FLUX};

/// How much more sunlight pushes a craft than one that swallows it all. The craft counts as a sphere (ORB-M5).
const REFLECTION: f64 = 1.3;

helio_math::state! {
    /// What sunlight pushes against.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Bulk {
        /// kg.
        saved pub mass: f64,
        /// The area that the Sun sees, m².
        saved pub sunlit_area: f64,
    }
}

/// The forces on one craft for as long as its origin's tables stay at the segments of one time.
pub struct Field<'a> {
    sky: &'a Ephemeris,
    around: Around<'a>,
    origin: BodyId,
    /// Sunlight's push at 1 m from the Sun over the mass, m³/s².
    sunlight: f64,
    seen: Seen,
    /// How often the forces were worked out.
    pub evaluations: u64,
}

impl<'a> Field<'a> {
    pub fn new(sky: &'a Ephemeris, origin: BodyId, segments_at: SimTime, bulk: Bulk) -> Field<'a> {
        let sunlight = SOLAR_FLUX / LIGHT * AU * AU * REFLECTION * bulk.sunlit_area / bulk.mass;
        Field { sky, around: sky.around(origin, segments_at), origin, sunlight, seen: Seen::default(), evaluations: 0 }
    }

    /// How fast place and velocity change. The bodies are summed in the order of their numbers, and the origin's own
    /// acceleration comes off last (ORB-M6).
    pub fn rate(&mut self, at: Moment, craft: State) -> State {
        self.evaluations += 1;
        self.around.places(at, &mut self.seen);
        let mut a = DVec3::ZERO;
        for ((_, body), place) in self.sky.bodies().zip(&self.seen.bodies) {
            let d = *place - craft.r;
            let d2 = d.length_squared();
            a += d * (body.gm / (d2 * sqrt(d2)));
        }
        let origin = self.around.motion(at);
        if let Some(sun) = self.sky.sun() {
            a += self.sun_adds(sun, at, craft, origin.v);
        }
        State { r: craft.v, v: a - origin.a }
    }

    /// Sunlight, and the first term of relativity. DE440's planets move under it, so a craft without it would drift away from them.
    fn sun_adds(&self, sun: BodyId, at: Moment, craft: State, origin_v: DVec3) -> DVec3 {
        let r = craft.r - self.seen.bodies[usize::from(sun.0)];
        let v = if sun == self.origin { craft.v } else { craft.v - (self.sky.state(sun, FrameId::Barycentric, at).v - origin_v) };
        let gm = self.sky.body(sun).gm;
        let d2 = r.length_squared();
        let d = sqrt(d2);
        let relativity = (r * (4.0 * gm / d - v.length_squared()) + v * (4.0 * r.dot(v))) * (gm / (LIGHT * LIGHT * d2 * d));
        relativity + r * (self.sunlight / (d2 * d))
    }

    /// Where all bodies are now, from the origin.
    pub fn places(&mut self, at: SimTime) -> &[DVec3] {
        self.around.places(at.into(), &mut self.seen);
        &self.seen.bodies
    }

    /// Γ of ORB-M4 in 1/s: how fast gravity can turn a path here. It sums over the Sun, the nearest planet and its moons.
    pub fn pace(&mut self, at: SimTime, craft: State) -> f64 {
        self.around.places(at.into(), &mut self.seen);
        let sun = self.sky.sun();
        let distances = || self.sky.bodies().zip(&self.seen.bodies).map(|((id, body), place)| (id, body, (*place - craft.r).length()));
        let planets = distances().filter(|(id, body, _)| body.planet.is_none() && Some(*id) != sun);
        let nearest = planets.reduce(|best, next| if next.2 < best.2 { next } else { best }).map(|(id, _, _)| id);
        let counts = |id: BodyId, planet: Option<BodyId>| Some(id) == sun || Some(id) == nearest || (planet.is_some() && planet == nearest);
        sqrt(distances().filter(|(id, body, _)| counts(*id, body.planet)).map(|(_, body, d)| body.gm / (d * d * d)).sum())
    }
}
