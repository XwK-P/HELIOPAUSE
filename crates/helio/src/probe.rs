//! One craft in flight: a Runner with the calls that the game's driver would make.

use std::sync::Arc;

use helio_command::SourceId;
use helio_ephemeris::Ephemeris;
use helio_frames::{BodyId, FrameId, State};
use helio_sched::{Effort, Event, Progress, Runner, StaticData};
use helio_time::{SimDuration, SimTime, TICKS_PER_SECOND};
use helio_world::campaign::{Command, Stamped};

use crate::scenario::{CRAFT, Scenario};

/// The driver calls the core this often in each second of real time (docs/tech/02, section 7).
const CALLS_PER_SECOND: f64 = 60.0;
/// Above this warp factor averages are allowed.
const COAST: f64 = 100_000.0;
const GONE: &str = "The craft is gone.";
/// The person or program at the other end.
const PLAYER: SourceId = SourceId(0);

pub struct Probe {
    data: Arc<StaticData>,
    pub runner: Runner,
    /// The number of the next command.
    seq: u64,
    allows_campaign: bool,
    /// All events so far.
    pub events: Vec<Event>,
}

impl Probe {
    pub fn new(scenario: &Scenario) -> Probe {
        let runner = Runner::new(scenario.world.clone());
        Probe { data: scenario.data.clone(), runner, seq: 0, allows_campaign: false, events: Vec::new() }
    }

    pub fn sky(&self) -> &Ephemeris {
        &self.data.ephemeris
    }

    pub fn clock(&self) -> SimTime {
        self.runner.world().clock
    }

    /// Moves the clock, in one call or in those of the driver at a warp factor. Returns how many calls it took, without those
    /// that went on after a stop.
    pub fn advance(&mut self, until: SimTime, warp: Option<f64>, look_ahead: SimDuration) -> Result<u64, String> {
        let mut calls = 0;
        if self.clock() < until {
            self.allow_campaign(warp.is_some_and(|warp| warp > COAST))?;
        }
        while self.clock() < until {
            let next = warp.map_or(until, |warp| self.after_a_frame(warp).min(until));
            while self.clock() < next {
                self.call(next, Effort { passes: u32::MAX, look_ahead })?;
            }
            calls += 1;
        }
        Ok(calls)
    }

    /// Where the clock goes in one call at a warp factor.
    fn after_a_frame(&self, warp: f64) -> SimTime {
        let ticks = (warp * TICKS_PER_SECOND as f64 / CALLS_PER_SECOND).ceil() as i64;
        SimTime(self.clock().0.saturating_add(ticks.clamp(1, i64::MAX / 4))).ceil_to_grid()
    }

    /// One call of the core.
    pub fn call(&mut self, until: SimTime, effort: Effort) -> Result<(), String> {
        let progress = self.runner.advance(until, &self.data, effort);
        self.events.extend(self.runner.take_history().events);
        match progress {
            Progress::WrongData => Err("The World belongs to another sky.".into()),
            // The same end as that of any other crash.
            Progress::Fault(at, _) => panic!("The craft's numbers aren't finite soon after {}.", at.0),
            _ => Ok(()),
        }
    }

    fn allow_campaign(&mut self, allow: bool) -> Result<(), String> {
        if allow != self.allows_campaign {
            self.send(Command::AllowCampaign(allow))?;
            self.allows_campaign = allow;
        }
        Ok(())
    }

    /// A command for the first time after the clock at which one can take hold.
    fn send(&mut self, cmd: Command) -> Result<(), String> {
        let at = self.clock().plus_ticks(1).ceil_to_grid();
        self.runner.apply(Stamped { at, source: PLAYER, seq: self.seq, cmd }).map_err(|_| "The clock can't go any further.")?;
        self.seq += 1;
        Ok(())
    }

    /// Keeps the craft's numbers about a body, or lets the spheres of influence choose again.
    pub fn hold(&mut self, origin: Option<BodyId>) -> Result<(), String> {
        if !self.runner.world().crafts.0.contains_key(&CRAFT) {
            return Err(GONE.into());
        }
        self.send(Command::HoldOrigin { craft: CRAFT, origin })
    }

    /// Where the craft really is, and the body its numbers are kept about.
    pub fn truth(&self, from: FrameId) -> Result<(State, BodyId), String> {
        let craft = self.runner.world().crafts.0.get(&CRAFT).ok_or(GONE)?;
        Ok((craft.truth(self.sky(), self.clock(), from), craft.coast.origin))
    }
}
