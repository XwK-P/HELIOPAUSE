//! Recordings to build the picture and the sound against before the core can play them: a firing of 30 s, one whose pumps burst
//! after 59.1 s, and one whose chamber bursts at the start. They are written by hand, with round numbers, and are no result of the
//! simulation. **Nobody may measure anything against them.**
//!
//! Every function gives the same for the same input.
#![no_std]
extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use helio_math::{DVec3, clamp, exp, lerp};
use helio_packets::{Exhaust, Plume};
use helio_record::{DefinitionHash, ObjectId};
use helio_seen::{EngineFx, EnginePhase, Pose, Seen, SiteAir, StandFx, UnitFx, VisualEvent, VisualKind, Wholeness};
use helio_time::{SimDuration, SimTime, TICKS_PER_DAY, TICKS_PER_SECOND};

const ENGINE: ObjectId = ObjectId(17);
const AIR: f64 = 101_325.0;
/// The nozzle's exit over the ground, m, as in the layout of the night engine's stand.
const EXIT: f64 = 6.32;
/// The start command, 210 s after the campaign has begun.
const ZERO: SimTime = SimTime(-35_795 * TICKS_PER_DAY / 2 + 210 * TICKS_PER_SECOND);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Recording {
    FirstFiring,
    /// The pumps shed their blades, and the flame goes out. The tanks stay whole.
    LostEngine,
    /// It is lit too late. The chamber bursts, and everything that was loaded burns.
    HardStart,
}

impl Recording {
    pub const ALL: [Recording; 3] = [Recording::FirstFiring, Recording::LostEngine, Recording::HardStart];

    /// The last moment with full pressure, in seconds from the start command.
    pub fn flame_ends(self) -> f64 {
        match self {
            Recording::FirstFiring => 30.0,
            Recording::LostEngine => 59.1,
            Recording::HardStart => 0.65,
        }
    }

    /// What an eye at the stand sees at this many seconds from the start command, from 210 s before it.
    pub fn at(self, seconds: f64) -> Seen {
        let ends = self.flame_ends();
        let events = self.events().into_iter().filter(|event| {
            let age = seconds - event.at.since(ZERO).seconds();
            (0.0..10.0).contains(&age)
        });
        Seen {
            time: moment(seconds),
            engines: vec![engine(seconds, ends)],
            stand: StandFx {
                deluge_flow: 180.0 * since(seconds, -5.0, 2.0) * (1.0 - since(seconds, ends + 4.0, 2.0)),
                tank_vent: if seconds < -3.0 || seconds > ends + 4.0 { 0.07 } else { 0.0 },
                floodlights: 1.0,
                beacon: (-10.0..ends + 14.0).contains(&seconds),
            },
            air: SiteAir { pressure: AIR, temperature: 285.0, relative_humidity: 0.6, wind: [0.8, 0.6] },
            units: self.units(seconds),
            events: events.collect(),
        }
    }

    fn units(self, t: f64) -> Vec<UnitFx> {
        let over = t >= self.flame_ends();
        let whole = |after: Wholeness| if over { after } else { Wholeness::Whole };
        let (engine, tanks) = match self {
            Recording::FirstFiring => (Wholeness::Whole, Wholeness::Whole),
            Recording::LostEngine => (whole(Wholeness::Broken), Wholeness::Whole),
            Recording::HardStart => (whole(Wholeness::Gone), whole(Wholeness::Broken)),
        };
        let cold = clamp((t + 208.0) / 156.0, 0.0, 1.0);
        let unit = |unit, block, serial, wholeness, at, frost, skin| UnitFx {
            unit: ObjectId(unit),
            block: DefinitionHash(block),
            serial,
            wholeness,
            pose: Pose { at, ..Pose::default() },
            frost,
            skin,
            firings: u32::from(self == Recording::LostEngine),
            engine: (unit == ENGINE.0).then_some(0),
        };
        vec![
            unit(ENGINE.0, 2, 7, engine, DVec3::new(0.0, EXIT + 0.4, 0.0), 0.0, 293.0),
            unit(31, 3, 1, tanks, DVec3::new(-1.4, 12.0, 0.0), 0.004 * cold, lerp(293.0, 200.0, cold)),
            unit(32, 4, 2, tanks, DVec3::new(1.4, 12.0, 0.0), 0.0, 293.0),
        ]
    }

    fn events(self) -> Vec<VisualEvent> {
        let ends = self.flame_ends();
        let event = |number, after: f64, kind, height, energy, propellant, pieces| VisualEvent {
            number,
            at: moment(ends + after),
            kind,
            unit: ENGINE,
            place: DVec3::new(0.0, height, 0.0),
            energy,
            propellant,
            pieces,
        };
        match self {
            Recording::FirstFiring => Vec::new(),
            Recording::LostEngine => vec![event(1, 0.0, VisualKind::Shed, 7.6, 0.6e6, 0.0, 9.0)],
            Recording::HardStart => vec![
                event(1, 0.0, VisualKind::Burst, 6.9, 1.5e6, 2.0, 120.0),
                event(2, 0.12, VisualKind::Fireball, 7.5, 9.0e9, 2_700.0, 0.0),
                event(3, 0.12, VisualKind::Burst, 12.0, 4.0e6, 0.0, 90.0),
            ],
        }
    }
}

fn moment(seconds: f64) -> SimTime {
    ZERO.plus(SimDuration((seconds * TICKS_PER_SECOND as f64) as i64))
}

/// How far something has come that begins at `from` and takes about `takes` seconds.
fn since(t: f64, from: f64, takes: f64) -> f64 {
    if t < from { 0.0 } else { 1.0 - exp(-3.0 * (t - from) / takes) }
}

fn phase(t: f64, ends: f64) -> EnginePhase {
    match t {
        _ if t < -208.0 || t > ends + 3.2 => EnginePhase::Off,
        _ if t < -110.0 => EnginePhase::Chilldown,
        _ if t < 0.0 => EnginePhase::Ready,
        _ if t >= ends => EnginePhase::Shutdown,
        _ if t < 0.6 => EnginePhase::Ignition,
        _ if t < 2.0 => EnginePhase::Spool,
        _ => EnginePhase::Mainstage,
    }
}

fn engine(t: f64, ends: f64) -> EngineFx {
    let up = since(t, 0.6, 0.8) * (1.0 + 0.09 * exp(-(t - 1.6) * (t - 1.6) / 0.1));
    let chamber = if t < ends { up } else { since(ends, 0.6, 0.8) * exp(-(t - ends) / 0.25) };
    let phase = phase(t, ends);
    let hot = |steady: f64, takes: f64| 293.0 + (steady - 293.0) * since(t, 0.6, takes) * (1.0 - since(t, ends, 25.0));
    let burns = chamber > 0.001;
    EngineFx {
        phase,
        chamber,
        chamber_pressure: AIR + chamber * 1.5e6,
        shaft_speed: chamber,
        igniter: if (0.0..1.5).contains(&t) { 1.0 } else { 0.0 },
        chill_flow: if matches!(phase, EnginePhase::Chilldown | EnginePhase::Ready) { 0.15 } else { 0.0 },
        lazy_flow: if t > ends { 0.3 * exp(-0.693 * (t - ends)) } else { 0.0 },
        turbine_exhaust: 0.656 * chamber,
        wall_temperature: [hot(810.0, 3.0), hot(640.0, 4.0)],
        plume: Plume {
            exit: DVec3::new(0.0, EXIT, 0.0),
            direction: DVec3::new(0.0, -1.0, 0.0),
            exit_radius: 0.240,
            separation_radius: 0.240 * clamp(chamber / 0.3, 0.3, 1.0),
            exit_angle: 0.14,
            exit_pressure: 77_700.0 * chamber,
            exit_temperature: 2_196.0,
            exit_mach: if burns { 2.51 } else { 0.0 },
            exit_velocity: if burns { 2_360.0 } else { 0.0 },
            gamma: 1.171,
            gas_constant: 345.0,
            mass_flow: 44.9 * chamber,
            thrust: 93.0e3 * chamber,
            tail_off: if t < ends { 0.2 } else { 0.0 },
            mixture_ratio: 1.3,
            exhaust: Exhaust { water: 0.52, carbon_dioxide: 0.13, carbon_monoxide: 0.22, hydrogen: 0.13 },
            soot_fraction: if burns { 1e-4 * lerp(50.0, 1.0, clamp(chamber, 0.0, 1.0)) } else { 0.0 },
            ambient_pressure: AIR,
            ..Plume::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_stands_there_for_ten_seconds_and_once() {
        for recording in Recording::ALL {
            let ends = recording.flame_ends();
            for event in recording.events() {
                let there = |t: f64| recording.at(t).events.iter().filter(|other| other.number == event.number).count();
                assert_eq!([there(ends - 0.1), there(ends + 0.2), there(ends + 9.9), there(ends + 10.2)], [0, 1, 1, 0]);
            }
        }
    }

    #[test]
    fn nothing_flows_without_a_flame() {
        for recording in Recording::ALL {
            for t in [-210.0, -1.0, recording.flame_ends() + 20.0] {
                let engine = recording.at(t).engines[0];
                assert!(engine.plume.mass_flow < 1e-6 && engine.plume.exit_mach == 0.0, "{recording:?} at {t} s");
            }
        }
        assert!(Recording::FirstFiring.at(10.0).engines[0].plume.mass_flow > 40.0);
    }

    #[test]
    fn what_burst_isnt_whole_any_more() {
        let engine = |recording: Recording, t: f64| recording.at(t).units[0].wholeness;
        assert_eq!(engine(Recording::HardStart, 0.6), Wholeness::Whole);
        assert_eq!(engine(Recording::HardStart, 0.7), Wholeness::Gone);
        assert_eq!(engine(Recording::LostEngine, 60.0), Wholeness::Broken);
        assert_eq!(engine(Recording::FirstFiring, 60.0), Wholeness::Whole);
    }
}
