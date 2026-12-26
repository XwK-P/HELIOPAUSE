//! The valve schedule of PRP-M7 for a peroxide-turbine engine, with the leads of the first static firing.
//! Times are seconds from the start command, or from the cutoff command.

use helio_math::{clamp, digest::Digest};

use crate::design::{ALCOHOL, OXYGEN};

/// When each main valve begins to open. Alcohol leads by 0.03 s, to fill the cooling jacket.
const MAIN_OPENS: [f64; 2] = [0.30, 0.27];
const MAIN_OPENING: f64 = 0.4;
const TURBINE_OPENS: f64 = 0.60;
const TURBINE_OPENING: f64 = 0.5;
/// When the starting charge burns.
const CHARGE: [f64; 2] = [0.30, 1.30];
/// Oxygen leads by 0.1 s, so the chamber is never left oxygen-rich.
const MAIN_CLOSES: [f64; 2] = [0.2, 0.3];
/// How long the turbine valve and the main valves take to close. Engines of the 1950s stopped slowly, except in
/// the first two seconds of thrust.
const SLOW: [f64; 2] = [1.2, 2.9];
const QUICK: [f64; 2] = [0.25, 0.4];
/// Thrust begins 0.3 s after the start command.
const QUICK_BEFORE: f64 = 2.3;
/// Times made of many steps miss the exact number by less than this.
const HAIR: f64 = 1e-9;

/// How far open, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Valves {
    pub main: [f64; 2],
    pub turbine: f64,
    /// The alcohol lead has filled the jacket, so from now on both propellants reach the chamber.
    pub primed: bool,
    /// Closing by the quick schedule.
    pub quick: bool,
}

impl Valves {
    /// `h` seconds later, with the engine `clock` seconds after its start command.
    pub fn opening(&self, clock: f64, h: f64) -> Valves {
        let moved = |x: f64, from: f64, time: f64| clamp(x + clamp(clock + h - from, 0.0, h) / time, 0.0, 1.0);
        let main = [OXYGEN, ALCOHOL].map(|i| moved(self.main[i], MAIN_OPENS[i], MAIN_OPENING));
        let turbine = moved(self.turbine, TURBINE_OPENS, TURBINE_OPENING);
        Valves { main, turbine, primed: self.primed || main == [1.0; 2], quick: clock < QUICK_BEFORE }
    }

    /// `h` seconds later, with the engine `clock` seconds after its cutoff command.
    pub fn closing(&self, clock: f64, h: f64) -> Valves {
        let moved = |x: f64, from: f64, time: f64| clamp(x - clamp(clock + h - from, 0.0, h) / time, 0.0, 1.0);
        let [turbine_time, main_time] = if self.quick { QUICK } else { SLOW };
        let main = [OXYGEN, ALCOHOL].map(|i| moved(self.main[i], MAIN_CLOSES[i], main_time));
        Valves { main, turbine: moved(self.turbine, 0.0, turbine_time), primed: self.primed && main != [0.0; 2], quick: self.quick }
    }

    /// The opening that sets the flow. During the start the chamber gets no more than the oxygen valve lets it
    /// have, because the early alcohol fills the jacket.
    pub fn open(&self) -> f64 {
        if self.primed { 0.5 * (self.main[OXYGEN] + self.main[ALCOHOL]) } else { self.main[OXYGEN] }
    }

    /// Oxygen over alcohol, relative to that with both valves open.
    pub fn balance(&self) -> f64 {
        if self.main[ALCOHOL] > 0.0 { self.main[OXYGEN] / self.main[ALCOHOL] } else { 1.0 }
    }

    pub fn digest(&self, d: &mut Digest) {
        d.numbers(&self.main);
        d.numbers(&[self.turbine]);
        d.word(self.primed as u64 + 2 * self.quick as u64);
    }
}

pub(crate) fn charge_burns(clock: f64) -> bool {
    (CHARGE[0] - HAIR..CHARGE[1] - HAIR).contains(&clock)
}
