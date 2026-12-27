//! One body's way through the sky as Chebyshev series, one for each segment (ORB-M1).

use alloc::vec::Vec;
use core::array::from_fn;

use helio_math::bernstein::Bernstein;
use helio_math::chebyshev::{TERMS, derivatives, value};
use helio_math::{DVec3, max, sqrt};
use helio_time::{Moment, SimDuration, SimTime};

/// The coefficients along x, y and z, m.
pub type Series = [[f64; TERMS]; 3];

/// Place, velocity and acceleration, m, m/s and m/s².
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub r: DVec3,
    pub v: DVec3,
    pub a: DVec3,
}

pub struct Table {
    pub start: SimTime,
    pub length: SimDuration,
    pub segments: Vec<Series>,
    /// No faster than this, m/s.
    pub limit: f64,
}

impl Table {
    pub fn new(start: SimTime, length: SimDuration, segments: Vec<Series>) -> Table {
        // The derivative of the polynomial of degree k is never above k².
        let along = |c: &[f64; TERMS]| c.iter().enumerate().map(|(k, ck)| ck.abs() * (k * k) as f64).sum::<f64>();
        let speed = |s: &Series| {
            let [x, y, z] = s.each_ref().map(along);
            sqrt(x * x + y * y + z * z) * 2.0 / length.seconds()
        };
        let limit = segments.iter().map(speed).fold(0.0, max);
        Table { start, length, segments, limit }
    }

    /// The segment that holds a time. At a joint it is the one that begins there.
    pub fn segment(&self, at: SimTime) -> usize {
        ((at.0 - self.start.0) / self.length.0) as usize
    }

    fn start_of(&self, segment: usize) -> SimTime {
        self.start.plus_ticks(segment as i64 * self.length.0)
    }

    /// The first joint after a time.
    pub fn next_joint(&self, after: SimTime) -> SimTime {
        self.start_of(self.segment(after) + 1)
    }

    /// From −1 to 1 along a segment, from the whole number of ticks since its start.
    fn tau(&self, segment: usize, at: Moment) -> f64 {
        2.0 * at.ticks_since(self.start_of(segment)) / self.length.0 as f64 - 1.0
    }

    pub fn place(&self, segment: usize, at: Moment) -> DVec3 {
        let tau = self.tau(segment, at);
        let [x, y, z] = &self.segments[segment];
        DVec3::new(value(x, tau), value(y, tau), value(z, tau))
    }

    pub fn motion(&self, segment: usize, at: Moment) -> Motion {
        let tau = self.tau(segment, at);
        let [x, y, z] = self.segments[segment].each_ref().map(|c| derivatives(c, tau));
        let rate = 2.0 / self.length.seconds();
        let nth = |n: usize| DVec3::new(x[n], y[n], z[n]);
        Motion { r: nth(0), v: nth(1) * rate, a: nth(2) * (rate * rate) }
    }

    /// Place and velocity from one time to another as polynomials, both within the segment that begins at or before `from`.
    pub fn path(&self, from: SimTime, to: SimTime) -> [[Bernstein; 3]; 2] {
        let segment = self.segment(from);
        let way = |t: SimTime| (t.0 - self.start_of(segment).0) as f64 / self.length.0 as f64;
        let whole = self.segments[segment].each_ref().map(Bernstein::from_chebyshev);
        // The velocity is taken over the whole segment, where rounding matters least.
        let v = from_fn(|i| whole[i].slope().scaled(1.0 / self.length.seconds()).part(way(from), way(to)));
        [whole.map(|r| r.part(way(from), way(to))), v]
    }
}
