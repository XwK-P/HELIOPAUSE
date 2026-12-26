//! What the synthesizer needs to know about one video frame, as plain numbers.

use helio_seen::{EngineFx, EnginePhase, Seen};

/// The ears, in the scene's meters: y up, origin on the ground under the nozzle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub position: [f64; 3],
    /// Unit vector toward the listener's right.
    pub right: [f64; 3],
    /// 0 in the open, 1 behind the bunker's closed door.
    pub indoors: f32,
}

impl Default for Listener {
    fn default() -> Self {
        Listener { position: [0.0, 1.7, 60.0], right: [1.0, 0.0, 0.0], indoors: 0.0 }
    }
}

/// How much of the difference between quiet and loud reaches the speakers.
/// It changes the loudness of what is heard, never what happens or when.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Range {
    /// Headphones in a quiet room.
    Wide,
    #[default]
    Medium,
    /// Small speakers, or late at night.
    Narrow,
}

impl Range {
    fn window(self) -> f32 {
        match self {
            Range::Wide => 40.0,
            Range::Medium => 30.0,
            Range::Narrow => 18.0,
        }
    }
}

/// A struct of `f32` that can cross threads as an array and be blended.
macro_rules! numbers {
    ($(#[$doc:meta])* $name:ident, $count:ident { $($(#[$field_doc:meta])* $field:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $name { $($(#[$field_doc])* pub $field: f32),* }

        pub const $count: usize = [$(stringify!($field)),*].len();

        impl $name {
            #[allow(dead_code)]
            pub fn to_array(self) -> [f32; $count] { [$(self.$field),*] }

            #[allow(dead_code)]
            pub fn from_array(values: [f32; $count]) -> Self {
                let [$($field),*] = values;
                $name { $($field),* }
            }

            pub fn blend(&self, to: &Self, t: f32) -> Self {
                $name { $($field: self.$field + (to.$field - self.$field) * t),* }
            }
        }
    };
}
pub(crate) use numbers;

numbers! {
    /// One frame's description. The first group travels with the sound, the rest is about the listener.
    Cue, CUE_VALUES {
        /// Seconds until the next frame.
        dt,
        /// Number of the scene it belongs to. Frames of two scenes are never blended.
        scene,
        /// Sound power of the jet, W.
        power,
        /// Speed of the exhaust at the outside pressure, m/s.
        speed,
        /// The speed that sets the roar's pitch, m/s. It nearly stays up while the last of the roar fades.
        pitch,
        diameter,
        /// 0 to 1, whether the flow has left the nozzle's wall.
        separated,
        /// Volume of burned exhaust made per second, m³/s.
        outflow,
        /// Force of the jet, N.
        thrust,
        chamber,
        shaft,
        igniter,
        chill,
        lazy,
        /// Steam and oxygen from the turbine's pipe, kg/s.
        steam,
        deluge,
        vent,
        /// `EnginePhase` as a number that only grows from start to shutdown.
        phase,
        pressure,
        temperature,
        humidity,
        wind,
        x,
        y,
        z,
        right_x,
        right_y,
        right_z,
        indoors,
        /// Width of the ear's window, dB.
        window,
    }
}

pub mod phase {
    pub const OFF: f32 = 0.0;
    pub const CHILLDOWN: f32 = 1.0;
    pub const READY: f32 = 2.0;
    pub const IGNITION: f32 = 3.0;
    pub const SPOOL: f32 = 4.0;
    pub const MAINSTAGE: f32 = 5.0;
    pub const SHUTDOWN: f32 = 6.0;
}

/// Sound power over the jet's mechanical power (STR-M11 and PRP-M23).
const ACOUSTIC_EFFICIENCY: f32 = 0.005;
/// Room that a kilogram of the worked engine's exhaust takes up once it has burned with the air
/// around it, m³ (PRP-M21, as in check_mission_static_firing.py).
const BURNED_VOLUME: f32 = 15.5;

/// Chamber over outside pressure below which the throat is no longer sonic (PRP-M23, "The last of the roar").
const SONIC: f64 = 1.75;

/// Sound power of an engine's jet, W, and the exhaust speed that sets the pitch, m/s.
///
/// PRP-M23 keeps the roar's spectrum from the moment the throat was last sonic. A cue knows only its own moment, so
/// this takes the spectrum that its present gas would have there. The gas cools a little meanwhile, and the last fifth of
/// a second comes out up to 1.5 dB quieter and a third of an octave lower.
fn roar(engine: &EngineFx) -> (f32, f32) {
    let plume = &engine.plume;
    let over = (engine.chamber_pressure / plume.ambient_pressure).max(1.0);
    // What a choked flow as weak as this one would need. It falls to zero with the flow, as PRP-M7's pressure does.
    let made = over * (1.0 - over.powi(-8));
    let speed = plume.expanded().speed;
    // An engine without a pressure is one that somebody only described by its jet.
    if made >= SONIC || engine.chamber_pressure <= 0.0 {
        let speed = number(speed, 0.0, 6_000.0);
        return (0.5 * ACOUSTIC_EFFICIENCY * number(plume.thrust, 0.0, 2.0e7) * speed, speed);
    }
    let g = plume.gamma;
    let total = plume.exit_temperature * (1.0 + 0.5 * (g - 1.0) * plume.exit_mach * plume.exit_mach);
    let heat = 2.0 * g / (g - 1.0) * plume.gas_constant * total;
    let sonic = number((heat * (1.0 - SONIC.powf((1.0 - g) / g))).sqrt(), 0.0, 6_000.0);
    // 30 dB per decade of pressure is its third power, and the flow already brings the first.
    let left = (made / SONIC) as f32;
    (0.5 * ACOUSTIC_EFFICIENCY * number(plume.mass_flow, 0.0, 1.0e5) * sonic * sonic * left * left, sonic)
}

/// After a longer gap than this, s, the sound catches up faster than the time went by.
const LONGEST_FRAME: f64 = 0.25;

/// Limits a value to what the synthesizer can handle. Anything that is not a number becomes `low`.
fn number(x: f64, low: f64, high: f64) -> f32 {
    if x.is_finite() { x.clamp(low, high) as f32 } else { low as f32 }
}

impl Cue {
    pub fn new(seen: &Seen, listener: &Listener, range: Range, dt_until_next: f64) -> Cue {
        let mut cue = Cue {
            dt: number(dt_until_next, 0.004, LONGEST_FRAME),
            deluge: number(seen.stand.deluge_flow, 0.0, 2_000.0),
            vent: number(seen.stand.tank_vent, 0.0, 20.0),
            pressure: number(seen.air.pressure / helio_math::ATM, 0.0, 2.0),
            temperature: number(seen.air.temperature, 150.0, 400.0),
            humidity: number(seen.air.relative_humidity, 0.02, 1.0),
            wind: number(seen.air.wind[0].hypot(seen.air.wind[1]), 0.0, 30.0),
            window: range.window(),
            ..Cue::default()
        };
        for engine in &seen.engines {
            cue.add_engine(engine);
        }
        cue.place(listener);
        cue
    }

    fn add_engine(&mut self, engine: &EngineFx) {
        let plume = &engine.plume;
        let thrust = number(plume.thrust, 0.0, 2.0e7);
        let exit = number(plume.exit_radius, 0.0, 3.0);
        let left_wall = number(plume.separation_radius, 0.0, 3.0).min(exit);
        let (power, pitch) = roar(engine);
        if power > self.power {
            self.speed = number(plume.expanded().speed, 0.0, 6_000.0);
            self.pitch = pitch;
            self.separated = ((1.0 - left_wall / exit.max(1.0e-3)) / 0.03).clamp(0.0, 1.0);
        }
        self.outflow += BURNED_VOLUME * number(plume.mass_flow, 0.0, 1.0e5);
        self.thrust += thrust;
        self.power += power;
        self.diameter = self.diameter.hypot(2.0 * left_wall);
        self.chamber = self.chamber.max(number(engine.chamber, 0.0, 1.5));
        self.shaft = self.shaft.max(number(engine.shaft_speed, 0.0, 1.5));
        self.igniter = self.igniter.max(number(engine.igniter, 0.0, 1.0));
        self.chill += number(engine.chill_flow, 0.0, 50.0);
        self.lazy += number(engine.lazy_flow, 0.0, 200.0);
        self.steam += number(engine.turbine_exhaust, 0.0, 200.0);
        let phase = match engine.phase {
            EnginePhase::Off => phase::OFF,
            EnginePhase::Chilldown => phase::CHILLDOWN,
            EnginePhase::Ready => phase::READY,
            EnginePhase::Ignition => phase::IGNITION,
            EnginePhase::Spool => phase::SPOOL,
            EnginePhase::Mainstage => phase::MAINSTAGE,
            EnginePhase::Shutdown => phase::SHUTDOWN,
        };
        self.phase = self.phase.max(phase);
    }

    /// This frame with the listener of another.
    pub fn seen_from(self, other: &Cue) -> Cue {
        let Cue { x, y, z, right_x, right_y, right_z, indoors, .. } = *other;
        Cue { x, y, z, right_x, right_y, right_z, indoors, ..self }
    }

    fn place(&mut self, listener: &Listener) {
        const FAR: f64 = 9_000.0;
        [self.x, self.y, self.z] = listener.position.map(|v| number(v, -FAR, FAR));
        let right = listener.right.map(|v| number(v, -1.0, 1.0));
        let length = right.iter().map(|v| v * v).sum::<f32>().sqrt();
        [self.right_x, self.right_y, self.right_z] = if length > 0.1 { right.map(|v| v / length) } else { [1.0, 0.0, 0.0] };
        self.indoors = number(f64::from(listener.indoors), 0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helio_packets::Plume;

    #[test]
    fn nonsense_becomes_harmless() {
        let plume = Plume { thrust: f64::NAN, exit_velocity: f64::INFINITY, ..Plume::default() };
        let engine = EngineFx { chamber: f64::NAN, plume, ..EngineFx::default() };
        let mut seen = Seen { engines: vec![engine], ..Seen::default() };
        seen.air.temperature = f64::NEG_INFINITY;
        let listener = Listener { position: [f64::NAN; 3], right: [f64::NAN; 3], indoors: f32::NAN };
        let cue = Cue::new(&seen, &listener, Range::Medium, f64::NAN);
        assert!(cue.to_array().iter().all(|v| v.is_finite()));
    }

    #[test]
    fn the_rated_jet_makes_177_db_of_sound() {
        let (gamma, gas_constant, exit_temperature, exit_mach) = (1.172, 344.5, 2_196.0, 2.51);
        let exhaust =
            Plume { exit_pressure: 0.767 * 101_325.0, ambient_pressure: 101_325.0, exit_temperature, exit_mach, gamma, gas_constant, ..Plume::default() };
        let plume = Plume { thrust: 93.0e3, exit_radius: 0.24, separation_radius: 0.24, ..exhaust };
        let seen = Seen { engines: vec![EngineFx { plume, ..EngineFx::default() }], ..Seen::default() };
        let cue = Cue::new(&seen, &Listener::default(), Range::Medium, 0.016);
        let level = 10.0 * cue.power.log10() + 120.0;
        assert!((level - 177.2).abs() < 0.1 && cue.separated == 0.0, "{level} dB");
    }
}
