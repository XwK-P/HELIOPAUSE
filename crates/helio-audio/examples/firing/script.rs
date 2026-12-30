//! A stand-in for the simulation: one scripted test firing.
//!
//! The engine's numbers are those of docs/simulation/missions/first-static-firing.md and its table
//! over time, reference/first-static-firing.csv. What the page leaves open, chill, vent and turbine
//! exhaust, follows `helio run first-static-firing --csv FILE`.

use helio_audio::Listener;
use helio_packets::Plume;
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};
use helio_time::SimTime;

/// When things happen, in seconds from the first frame.
#[derive(Clone, Copy, Debug)]
pub struct Script {
    pub deluge_on: f64,
    /// When the valves are told to open. The vent closes 3 s before.
    pub command: f64,
    pub cutoff: f64,
    pub deluge_off: f64,
    /// Fraction of rated chamber pressure at mainstage.
    pub throttle: f64,
}

impl Default for Script {
    fn default() -> Self {
        Script { deluge_on: 3.7, command: 8.7, cutoff: 24.8, deluge_off: 30.0, throttle: 1.0 }
    }
}

/// The 24-second take of the direction sheet, section 6.2.
pub const TAKE: Script = Script { deluge_on: -2.0, command: 3.0, cutoff: 17.0, deluge_off: 40.0, throttle: 1.0 };
pub const TAKE_SECONDS: f64 = 24.0;

/// A listener who faces the stand, `degrees` off the exhaust's direction.
pub fn listener(distance: f64, degrees: f64, height: f64) -> Listener {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Listener { position: [distance * cos, height, distance * sin], right: [sin, 0.0, -cos], indoors: 0.0 }
}

/// The take's camera: from position C to position A in one smooth push between 8 and 11 s.
pub fn flown(t: f64) -> Listener {
    let x = ((t - 8.0) / 3.0).clamp(0.0, 1.0);
    let x = x * x * x * (x * (6.0 * x - 15.0) + 10.0);
    let distance = 1_000.0 * (60.0f64 / 1_000.0).powf(0.35 * x) * (1.0 - x) + 60.0 * x;
    listener(distance, 75.0 - 15.0 * x, 12.0 - 10.3 * x)
}

fn smooth(from: f64, to: f64, t: f64) -> f64 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Seconds since the valves were told to open, then chamber pressure and shaft speed over rated.
const START: [[f64; 3]; 16] = [
    [0.31, 0.0, 0.2],
    [0.35, 0.054, 0.264],
    [0.4, 0.128, 0.366],
    [0.5, 0.279, 0.487],
    [0.6, 0.401, 0.554],
    [0.7, 0.509, 0.610],
    [0.8, 0.594, 0.681],
    [0.9, 0.698, 0.765],
    [1.0, 0.815, 0.857],
    [1.1, 0.941, 0.954],
    [1.2, 1.038, 1.028],
    [1.3, 1.090, 1.068],
    [1.4, 1.052, 1.039],
    [1.5, 1.030, 1.023],
    [1.7, 1.010, 1.008],
    [2.0, 1.0, 1.0],
];

/// The same since cutoff.
const STOP: [[f64; 3]; 18] = [
    [0.0, 1.0, 1.0],
    [0.2, 0.954, 0.965],
    [0.4, 0.841, 0.891],
    [0.6, 0.705, 0.800],
    [0.8, 0.568, 0.698],
    [1.0, 0.435, 0.590],
    [1.2, 0.311, 0.477],
    [1.4, 0.221, 0.385],
    [1.6, 0.167, 0.323],
    [1.8, 0.130, 0.279],
    [2.0, 0.104, 0.246],
    [2.2, 0.083, 0.220],
    [2.4, 0.066, 0.199],
    [2.6, 0.051, 0.182],
    [2.8, 0.034, 0.168],
    [3.0, 0.016, 0.156],
    [3.2, 0.0, 0.152],
    [12.0, 0.0, 0.0],
];

/// Chamber pressure over rated, then thrust in kN, flow in kg/s, and the state where the flow
/// leaves the nozzle's wall: pressure in atmospheres, Mach number, temperature in K, radius in m.
const STATES: [[f64; 7]; 16] = [
    [0.0, 0.0, 0.0, 0.22, 1.79, 1_408.0, 0.147],
    [0.016, 0.5, 0.8, 0.22, 1.79, 1_408.0, 0.147],
    [0.034, 0.9, 1.6, 0.23, 1.76, 1_968.0, 0.147],
    [0.066, 1.8, 3.0, 0.24, 1.74, 2_273.0, 0.147],
    [0.104, 4.7, 4.7, 0.34, 1.74, 2_357.0, 0.147],
    [0.130, 5.5, 5.9, 0.43, 1.74, 2_388.0, 0.147],
    [0.167, 8.1, 7.6, 0.39, 1.93, 2_331.0, 0.163],
    [0.221, 11.5, 10.1, 0.32, 2.20, 2_225.0, 0.192],
    [0.311, 16.9, 14.1, 0.25, 2.48, 2_085.0, 0.234],
    [0.400, 26.0, 18.1, 0.30, 2.55, 1_951.0, 0.240],
    [0.435, 30.0, 19.6, 0.33, 2.52, 2_076.0, 0.240],
    [0.568, 44.8, 25.6, 0.43, 2.52, 2_085.0, 0.240],
    [0.705, 60.0, 31.7, 0.53, 2.52, 2_093.0, 0.240],
    [0.841, 75.0, 37.8, 0.63, 2.53, 2_099.0, 0.240],
    [1.0, 93.0, 44.9, 0.767, 2.51, 2_196.0, 0.240],
    [1.09, 103.0, 48.9, 0.83, 2.51, 2_195.0, 0.240],
];

/// The columns of a table after the first, at a value of the first.
fn read<const N: usize>(table: &[[f64; N]], at: f64) -> [f64; N] {
    let above = table.iter().position(|row| at < row[0]).unwrap_or(table.len() - 1).max(1);
    let (low, high) = (table[above - 1], table[above]);
    let t = ((at - low[0]) / (high[0] - low[0])).clamp(0.0, 1.0);
    std::array::from_fn(|i| low[(i + 1) % N] + (high[(i + 1) % N] - low[(i + 1) % N]) * t)
}

/// Absolute chamber pressure, Pa, when choked flow would need `made`. It ends at the outside pressure, as the
/// simulation's does.
pub fn open_chamber(made: f64) -> f64 {
    const OUTSIDE: f64 = 101_325.0;
    let short = |over: f64| over * (1.0 - over.powi(-8)) < made / OUTSIDE;
    let (mut low, mut high) = (1.0, 2.0f64.max(2.0 * made / OUTSIDE));
    for _ in 0..40 {
        let middle = 0.5 * (low + high);
        if short(middle) { low = middle } else { high = middle }
    }
    OUTSIDE * low
}

/// The exhaust at a chamber pressure, as a fraction of rated.
pub fn plume(chamber: f64) -> Plume {
    let [thrust, mass_flow, exit_pressure, exit_mach, exit_temperature, separation_radius, _] = read(&STATES, chamber);
    let (gamma, gas_constant) = (1.172, 344.5);
    Plume {
        exit_radius: 0.240,
        separation_radius,
        exit_pressure: 101_325.0 * exit_pressure,
        exit_temperature,
        exit_mach,
        exit_velocity: exit_mach * (gamma * gas_constant * exit_temperature).sqrt(),
        gamma,
        gas_constant,
        mass_flow,
        thrust: 1.0e3 * thrust,
        mixture_ratio: 1.3,
        soot_fraction: 1.0e-4,
        ambient_pressure: 101_325.0,
        ..Plume::default()
    }
}

impl Script {
    pub fn air() -> SiteAir {
        SiteAir { pressure: 101_325.0, temperature: 288.15, relative_humidity: 0.6, wind: [2.0, -1.5] }
    }

    /// Chamber pressure as a fraction of rated.
    pub fn chamber(&self, t: f64) -> f64 {
        self.throttle * read(&START, t - self.command)[0] * read(&STOP, t - self.cutoff)[0]
    }

    fn shaft(&self, t: f64) -> f64 {
        let spin = if t < self.command { 0.0 } else { read(&START, t - self.command)[1] };
        self.throttle.sqrt() * spin * read(&STOP, t - self.cutoff)[1]
    }

    pub fn first_flame(&self) -> f64 {
        self.command + START[0][0]
    }

    fn phase(&self, t: f64) -> EnginePhase {
        match t {
            t if t < 2.0 => EnginePhase::Off,
            t if t < self.command - 0.8 => EnginePhase::Chilldown,
            t if t < self.command => EnginePhase::Ready,
            t if t < self.first_flame() => EnginePhase::Ignition,
            t if t < self.command + 1.07 => EnginePhase::Spool,
            t if t < self.cutoff => EnginePhase::Mainstage,
            t if t < self.cutoff + 3.2 => EnginePhase::Shutdown,
            _ => EnginePhase::Off,
        }
    }

    pub fn engine(&self, t: f64) -> EngineFx {
        let chamber = self.chamber(t);
        // From the last flow until nitrogen blows the flame out, as in sim-propulsion.
        let after = t - self.cutoff - 3.2;
        let lazy_flow = if (0.0..3.4).contains(&after) { 0.3 * (-after / 1.5).exp() } else { 0.0 };
        EngineFx {
            phase: self.phase(t),
            chamber,
            chamber_pressure: open_chamber(16.0e5 * chamber),
            shaft_speed: self.shaft(t),
            igniter: smooth(0.0, 0.05, t - self.command) * (1.0 - smooth(0.9, 1.1, t - self.command)),
            chill_flow: 0.15 * smooth(2.0, 3.0, t) * (1.0 - smooth(-0.9, -0.6, t - self.command)),
            turbine_exhaust: 0.65 * self.shaft(t).powi(2) * (1.0 - smooth(0.0, 1.2, t - self.cutoff)),
            lazy_flow,
            plume: plume(chamber),
            ..EngineFx::default()
        }
    }

    pub fn seen(&self, t: f64) -> Seen {
        let water = smooth(self.deluge_on, self.deluge_on + 1.5, t) * (1.0 - smooth(self.deluge_off, self.deluge_off + 2.0, t));
        // Open until the tanks are pressurized. After the run it lets their pressure go in 7 s.
        let after = t - self.cutoff - 3.3;
        let vent = if after > 0.0 { 0.06 + 0.55 * (1.0 - after / 7.0).max(0.0) } else { 0.06 * (1.0 - smooth(-3.1, -3.0, t - self.command)) };
        let stand = StandFx { deluge_flow: 180.0 * water, tank_vent: vent, floodlights: 1.0, beacon: t < self.cutoff };
        Seen { time: SimTime::from_millis((t * 1_000.0) as i64), engines: vec![self.engine(t)], stand, air: Script::air(), ..Seen::default() }
    }
}
