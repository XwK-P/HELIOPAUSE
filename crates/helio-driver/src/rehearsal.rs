//! Runs a planned test ahead of time on engines the agency might have, to predict its pressure.

use helio_core::view::{Channel, Step};
use helio_core::{Runner, World};

use crate::start_test;

/// Chamber pressure over the test clock, as fractions of the instrument's full scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Rehearsal {
    /// Test clock of the first value and time between values, s.
    pub start: f64,
    pub step: f64,
    /// One run per engine.
    pub runs: Vec<Vec<f32>>,
}

/// Keeps the engines of a rehearsal apart from any engine in the game.
const REHEARSAL: u64 = 0x7265_6865_6172;
const START: f64 = -3.0;
const STEP: f64 = 0.05;
/// How long after the planned cutoff is worth showing, s.
const AFTER: f64 = 4.0;

/// The first engine is exactly as its drawings say. The others differ from them as built engines do.
pub fn rehearse(planned_seconds: f64, engines: u64) -> Rehearsal {
    let runs = (0..engines).map(|serial| one(planned_seconds, serial)).collect();
    Rehearsal { start: START, step: STEP, runs }
}

fn one(planned_seconds: f64, serial: u64) -> Vec<f32> {
    let count = ((planned_seconds + AFTER - START) / STEP) as usize;
    let mut run = Vec::with_capacity(count);
    // The clock stops at cutoff, so time is counted from the ignition command.
    let mut commanded = None;
    let world = World::night_stand(REHEARSAL + serial);
    let mut runner = Runner::new(if serial == 0 { world } else { world.with_engine(serial) });
    start_test(&mut runner, &mut 0, planned_seconds, |view| {
        let now = view.time.seconds();
        if let Some(clock) = view.clock
            && commanded.is_none()
        {
            commanded = Some(now - clock);
        }
        let Some(commanded) = commanded else {
            return false;
        };
        while run.len() < count && now - commanded >= START + STEP * run.len() as f64 {
            run.push(view.reading(Channel::ChamberPressure).map_or(0.0, |r| (r.value / r.full_scale) as f32));
        }
        run.len() == count || view.step == Step::Safe
    });
    run.resize(count, 0.0);
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressure_rises_and_falls() {
        let r = rehearse(10.0, 2);
        let at = |t: f64| r.runs[0][((t - r.start) / r.step) as usize];
        assert_eq!(r.runs.len(), 2);
        assert!(at(-1.0) < 0.05);
        assert!(at(6.0) > 0.4);
        assert!(at(13.8) < at(6.0) * 0.3);
    }
}
