//! A stand-in for the simulation: one scripted test firing.

use helio_packets::Plume;
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};
use helio_time::SimTime;

/// When things happen, in seconds from the first frame.
#[derive(Clone, Copy, Debug)]
pub struct Script {
    pub deluge_on: f64,
    pub igniter: f64,
    pub first_flame: f64,
    pub cutoff: f64,
    pub deluge_off: f64,
    /// Fraction of rated chamber pressure at mainstage.
    pub throttle: f64,
}

impl Default for Script {
    fn default() -> Self {
        Script { deluge_on: 5.0, igniter: 8.0, first_flame: 9.0, cutoff: 24.8, deluge_off: 28.5, throttle: 1.0 }
    }
}

fn smooth(from: f64, to: f64, t: f64) -> f64 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Script {
    pub fn air() -> SiteAir {
        SiteAir { pressure: 101_325.0, temperature: 288.15, relative_humidity: 0.6, wind: [2.0, -1.5] }
    }

    fn chamber(&self, t: f64) -> f64 {
        let since = t - self.first_flame;
        if since < 0.0 {
            return 0.0;
        }
        let lit = 0.05 * smooth(0.0, 0.06, since);
        let built = lit + (self.throttle - 0.05) * smooth(0.28, 0.82, since);
        let after = (t - self.cutoff).max(0.0);
        let left = (-(after / 0.16).powf(1.4)).exp();
        if after > 0.7 { 0.0 } else { built * left }
    }

    fn shaft(&self, t: f64) -> f64 {
        let spin = smooth(-0.35, 0.9, t - self.first_flame).powf(0.8);
        let after = (t - self.cutoff - 0.05).max(0.0);
        spin * self.throttle.sqrt() / (1.0 + after / 0.9)
    }

    fn phase(&self, t: f64) -> EnginePhase {
        match t {
            t if t < 2.0 => EnginePhase::Off,
            t if t < self.igniter - 0.8 => EnginePhase::Chilldown,
            t if t < self.igniter => EnginePhase::Ready,
            t if t < self.first_flame => EnginePhase::Ignition,
            t if t < self.first_flame + 0.8 => EnginePhase::Spool,
            t if t < self.cutoff => EnginePhase::Mainstage,
            t if t < self.cutoff + 3.0 => EnginePhase::Shutdown,
            _ => EnginePhase::Off,
        }
    }

    pub fn engine(&self, t: f64) -> EngineFx {
        let chamber = self.chamber(t);
        let start = smooth(-0.15, -0.05, t - self.first_flame) * (1.0 - smooth(0.25, 0.6, t - self.first_flame));
        let after = t - self.cutoff;
        let dribble = if after > 0.1 { smooth(0.1, 0.3, after) * (-after / 1.1).exp() } else { 0.0 };
        let full = (chamber / 0.35).min(1.0);
        let plume = Plume {
            exit_radius: 0.205,
            separation_radius: 0.205 * (0.45 + 0.55 * full),
            exit_pressure: 0.9e5 * chamber,
            exit_temperature: 1_900.0,
            exit_mach: 2.5,
            exit_velocity: 2_150.0 * (0.5 + 0.5 * full),
            gamma: 1.2,
            gas_constant: 360.0,
            mass_flow: 43.0 * chamber,
            thrust: 93.0e3 * chamber,
            mixture_ratio: 1.25,
            soot_fraction: 1.0e-4,
            ambient_pressure: 101_325.0,
            ..Plume::default()
        };
        EngineFx {
            phase: self.phase(t),
            chamber,
            chamber_pressure: 35.0e5 * chamber,
            shaft_speed: self.shaft(t),
            igniter: smooth(self.igniter, self.igniter + 0.05, t) * (1.0 - smooth(0.6, 0.8, t - self.first_flame)),
            chill_flow: 1.2 * smooth(2.0, 3.0, t) * (1.0 - smooth(self.igniter - 0.9, self.igniter - 0.6, t)),
            lazy_flow: 1.6 * start + 2.2 * dribble,
            wall_temperature: [300.0 + 400.0 * chamber, 300.0 + 500.0 * chamber],
            plume,
        }
    }

    pub fn seen(&self, t: f64) -> Seen {
        let water = smooth(self.deluge_on, self.deluge_on + 1.5, t) * (1.0 - smooth(self.deluge_off, self.deluge_off + 2.0, t));
        let stand = StandFx { deluge_flow: 200.0 * water, tank_vent: 0.05, floodlights: 1.0, beacon: t < self.cutoff };
        Seen { time: SimTime::from_millis((t * 1_000.0) as i64), engines: vec![self.engine(t)], stand, air: Script::air() }
    }
}
