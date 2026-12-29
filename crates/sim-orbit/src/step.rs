//! One step of DOP853, the method of Dormand and Prince of order 8, and the polynomial between its ends (ORB-M4).

use core::array::from_fn;

use helio_frames::State;
use helio_math::bernstein::Bernstein;
use helio_math::{DVec3, sqrt};
use helio_time::{Moment, SimDuration, SimTime};

use crate::dop853::{B, D, E3, E5, Row, STAGES};

/// How many stages there are up to the rate at the end of the step. The others serve the polynomial.
const OWN: usize = 13;

fn sum(row: Row, rates: &[State]) -> State {
    row.iter().fold(State::default(), |sum, (stage, share)| sum + rates[*stage] * *share)
}

/// A step that has been tried, and may still be refused.
pub struct Step {
    start: SimTime,
    length: SimDuration,
    first: State,
    pub last: State,
    rates: [State; STAGES.len()],
}

impl Step {
    /// `rate` is how fast the state changes at a time and state, and `first_rate` is that at the start.
    pub fn take(rate: &mut impl FnMut(Moment, State) -> State, start: SimTime, first: State, first_rate: State, length: SimDuration) -> Step {
        let mut step = Step { start, length, first, last: first, rates: [State::default(); STAGES.len()] };
        step.rates[0] = first_rate;
        for stage in 1..OWN - 1 {
            step.work_out(rate, stage);
        }
        step.last = first + sum(B, &step.rates) * length.seconds();
        step.rates[OWN - 1] = rate(start.plus(length).into(), step.last);
        step
    }

    fn work_out(&mut self, rate: &mut impl FnMut(Moment, State) -> State, stage: usize) {
        let (way, row) = STAGES[stage];
        let y = self.first + sum(row, &self.rates) * self.length.seconds();
        self.rates[stage] = rate(Moment::within(self.start, self.length, way), y);
    }

    /// The size of the error next to the tolerances in m and m/s. A step is good up to 1. The tolerance in m/s is zero where
    /// nothing pulls, and only the place counts there.
    pub fn error(&self, tolerance: (f64, f64)) -> f64 {
        let share = |error: DVec3, tolerance: f64| {
            let square = tolerance * tolerance;
            if square == 0.0 { 0.0 } else { error.length_squared() / square }
        };
        let size = |row: Row| {
            let e = sum(row, &self.rates);
            share(e.r, tolerance.0) + share(e.v, tolerance.1)
        };
        let (fifth, third) = (size(E5), size(E3));
        if fifth == 0.0 { 0.0 } else { self.length.seconds() * fifth / sqrt(6.0 * (fifth + 0.01 * third)) }
    }

    /// The path between the ends of the step. It takes three more evaluations of the forces.
    pub fn path(mut self, rate: &mut impl FnMut(Moment, State) -> State) -> Path {
        for stage in OWN..STAGES.len() {
            self.work_out(rate, stage);
        }
        let h = self.length.seconds();
        let whole = self.last - self.first;
        let bend = self.rates[0] * h - whole;
        let twist = whole - self.rates[OWN - 1] * h - bend;
        let [a, b, c, d] = D.map(|row| sum(row, &self.rates) * h);
        Path { start: self.start, length: self.length, first: self.first, terms: [whole, bend, twist, a, b, c, d] }
    }
}

/// Where a craft is from the origin during a step, to order 7.
#[derive(Clone, Debug)]
pub struct Path {
    pub start: SimTime,
    pub length: SimDuration,
    first: State,
    /// With x from 0 to 1 along the step it is first + x (t₀ + (1 − x) (t₁ + x (t₂ + (1 − x) (t₃ + …)))).
    terms: [State; 7],
}

impl Path {
    pub fn end(&self) -> SimTime {
        self.start.plus(self.length)
    }

    pub fn is_finite(&self) -> bool {
        self.first.is_finite() && self.terms.iter().all(|term| term.is_finite())
    }

    pub fn at(&self, at: SimTime) -> State {
        let x = at.since(self.start).0 as f64 / self.length.0 as f64;
        let inside = self.terms.iter().enumerate().rfold(State::default(), |sum, (n, term)| (sum + *term) * if n % 2 == 0 { x } else { 1.0 - x });
        self.first + inside
    }

    /// Place and velocity from the start to the end as polynomials.
    pub fn polynomials(&self) -> [[Bernstein; 3]; 2] {
        let part = |of: fn(State) -> DVec3| -> [Bernstein; 3] {
            from_fn(|axis| {
                let number = |state: State| of(state).to_array()[axis];
                let inside = self.terms.iter().enumerate().rfold(Bernstein::constant(0.0), |sum, (n, term)| {
                    let sum = sum.plus_constant(number(*term));
                    if n % 2 == 0 { sum.times_from_start() } else { sum.times_to_end() }
                });
                inside.plus_constant(number(self.first))
            })
        };
        [part(|s| s.r), part(|s| s.v)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A craft around a point mass with period 2π. At time t it is at (cos t, sin t, 0).
    fn circle(_: Moment, y: State) -> State {
        let d = y.r.length();
        State { r: y.v, v: y.r * (-1.0 / (d * d * d)) }
    }

    const FIRST: State = State { r: DVec3::new(1.0, 0.0, 0.0), v: DVec3::new(0.0, 1.0, 0.0) };

    fn step(ticks: i64) -> Step {
        Step::take(&mut circle, SimTime(5), FIRST, circle(SimTime(5).into(), FIRST), SimDuration(ticks))
    }

    fn known(t: f64) -> DVec3 {
        DVec3::new(helio_math::cos(t), helio_math::sin(t), 0.0)
    }

    /// Half the step has an error 2⁹ times smaller.
    #[test]
    fn is_of_order_eight() {
        let error = |ticks: i64| {
            let step = step(ticks);
            let t = step.length.seconds();
            // The speed is the place a quarter of a turn on.
            (step.last.r - known(t)).length() + (step.last.v - known(t + helio_math::PI / 2.0)).length()
        };
        let [whole, half] = [6_000_000, 3_000_000].map(error);
        assert!(whole < 1e-7 && (300.0..900.0).contains(&(whole / half)), "{whole} {half}");
    }

    #[test]
    fn the_polynomial_joins_the_ends_and_follows_the_path() {
        let step = step(2_000_000);
        let (last, length) = (step.last, step.length.seconds());
        let path = step.path(&mut circle);
        assert_eq!(path.at(path.start), FIRST);
        assert!((path.at(path.end()) - last).r.length() < 1e-15);
        let [r, v] = path.polynomials();
        for ticks in [400_000, 1_000_001, 1_900_000] {
            let state = path.at(path.start.plus_ticks(ticks));
            let x = ticks as f64 / 2e6;
            assert!((state.r - known(x * length)).length() < 1e-9, "{}", (state.r - known(x * length)).length());
            let same = State { r: r.map(|p| p.at(x)).into(), v: v.map(|p| p.at(x)).into() };
            assert!((same - state).r.length() < 1e-15 && (same - state).v.length() < 1e-15);
        }
    }
}
