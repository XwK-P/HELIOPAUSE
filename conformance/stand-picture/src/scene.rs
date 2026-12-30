//! Scenes for the ear, each with one thing in it that makes a sound.

pub use conformance_night_engine::ears::{at_a, at_b, at_c};
use helio_audio::Listener;
use helio_math::{DVec3, sqrt};
use helio_seen::{EngineFx, ObjectId, Seen, SiteAir, StandFx, VisualEvent, VisualKind};
use helio_seen_example::Recording;
use helio_shape::StandLayout;
use helio_time::{SimDuration, SimTime, TICKS_PER_SECOND};

/// Sea level, Pa.
pub const SEA_LEVEL: f64 = 101_325.0;
/// 15 °C, K.
pub const MILD: f64 = 288.15;

/// Something that makes a sound. The first eight go on for as long as they are there, and the last four happen at a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The exhaust of the engine at full thrust.
    Roar,
    /// The pumps at their rated speed.
    Pumps,
    /// Steam from the turbine's own pipe.
    TurbineSteam,
    /// Oxygen that bleeds through the engine to chill it.
    Chill,
    Igniter,
    /// Leftover alcohol that burns at the nozzle's lip.
    Leftover,
    /// Water onto the deflector.
    Water,
    /// Oxygen from the tank's vent.
    Vent,
    Burst,
    Fireball,
    BurnThrough,
    Shed,
}

/// Where the events of these scenes happen: beside the engine and not in it, so that nobody takes one place for the other.
const ASIDE: DVec3 = DVec3::new(-4.0, 12.0, 3.0);

impl Source {
    pub const GOES_ON: [Source; 8] =
        [Source::Roar, Source::Pumps, Source::TurbineSteam, Source::Chill, Source::Igniter, Source::Leftover, Source::Water, Source::Vent];
    pub const HAPPENS: [Source; 4] = [Source::Burst, Source::Fireball, Source::BurnThrough, Source::Shed];

    /// Where its sound comes from.
    pub fn place(self) -> DVec3 {
        let stand = StandLayout::default();
        match self {
            Source::Roar | Source::Pumps | Source::Chill | Source::Igniter | Source::Leftover => at(stand.nozzle_exit),
            Source::TurbineSteam => at(stand.turbine_exhaust),
            Source::Water => at(stand.impact),
            Source::Vent => at(stand.vent),
            Source::Burst | Source::Fireball | Source::BurnThrough | Source::Shed => ASIDE,
        }
    }

    /// `seen` with this in it, if it began or happened at `from` seconds.
    pub fn since(self, from: f64, seen: Seen) -> Seen {
        let event = |kind, energy, propellant, pieces| {
            let number = 40 + kind as u64;
            with_event(seen.clone(), &VisualEvent { number, at: moment(from), kind, unit: ENGINE, place: ASIDE, energy, propellant, pieces })
        };
        match self {
            Source::Burst => event(VisualKind::Burst, 1.5e6, 0.0, 120.0),
            Source::Fireball => event(VisualKind::Fireball, 3.0e7, 10.0, 0.0),
            Source::BurnThrough => event(VisualKind::BurnThrough, 1.0e6, 1.0, 0.5),
            Source::Shed => event(VisualKind::Shed, 0.6e6, 0.0, 9.0),
            // not a limit: before that moment the scene stays as it is
            _ if seen.time < moment(from) => seen,
            _ => self.going_on(seen),
        }
    }

    fn going_on(self, mut seen: Seen) -> Seen {
        let running = Recording::FirstFiring.at(15.0).engines[0];
        let engine = &mut seen.engines[0];
        match self {
            Source::Roar => {
                (engine.phase, engine.chamber, engine.chamber_pressure) = (running.phase, running.chamber, running.chamber_pressure);
                engine.plume = running.plume;
                engine.plume.ambient_pressure = seen.air.pressure;
            }
            Source::Pumps => engine.shaft_speed = 1.0,
            Source::TurbineSteam => engine.turbine_exhaust = running.turbine_exhaust,
            Source::Chill => engine.chill_flow = 0.15,
            Source::Igniter => engine.igniter = 1.0,
            Source::Leftover => engine.lazy_flow = 0.3,
            Source::Water => seen.stand.deluge_flow = 180.0,
            Source::Vent => seen.stand.tank_vent = 0.07,
            Source::Burst | Source::Fireball | Source::BurnThrough | Source::Shed => {}
        }
        seen
    }
}

pub const ENGINE: ObjectId = ObjectId(17);

/// The stand at this many seconds of a scene, in calm air, with nothing going on.
pub fn quiet(pressure: f64, temperature: f64, seconds: f64) -> Seen {
    let mut engine = EngineFx::default();
    engine.plume.exit = Source::Roar.place();
    engine.plume.direction = DVec3::new(0.0, -1.0, 0.0);
    engine.plume.ambient_pressure = pressure;
    let air = SiteAir { pressure, temperature, relative_humidity: 0.6, wind: [0.0, 0.0] };
    Seen { time: moment(seconds), engines: vec![engine], stand: StandFx::default(), air, units: Vec::new(), events: Vec::new() }
}

/// The same in a wind of 5 m/s.
pub fn windy(seconds: f64) -> Seen {
    let mut seen = quiet(SEA_LEVEL, MILD, seconds);
    seen.air.wind = [4.0, 3.0];
    seen
}

/// An event stands in the list for the ten seconds after it, by the clock of the campaign.
pub fn with_event(mut seen: Seen, event: &VisualEvent) -> Seen {
    // not a limit: the list has the events of the last ten seconds
    if (0.0..10.0).contains(&seen.time.since(event.at).seconds()) {
        seen.events.push(*event);
    }
    seen
}

/// Gas under pressure tears a vessel open and sets this many joules free.
pub fn burst(number: u64, at: f64, place: DVec3, energy: f64) -> VisualEvent {
    VisualEvent { number, at: moment(at), kind: VisualKind::Burst, unit: ENGINE, place, energy, propellant: 0.0, pieces: 100.0 }
}

/// A date of the campaign: that of the example recordings, which is far from zero as a real one is, and so many seconds.
pub fn moment(seconds: f64) -> SimTime {
    let begins = Recording::FirstFiring.at(0.0).time;
    begins.plus(SimDuration((seconds * TICKS_PER_SECOND as f64) as i64))
}

pub fn at([x, y, z]: [f64; 3]) -> DVec3 {
    DVec3::new(x, y, z)
}

/// Seconds that sound needs from a place to a listener.
pub fn delay(place: DVec3, listener: &Listener, air: &SiteAir) -> f64 {
    (place - at(listener.position)).length() / air.sound_speed()
}

/// Somebody who looks at the stand from this place in the open, without a wall or glass between.
fn outside(position: [f64; 3]) -> Listener {
    let along = sqrt(position[0] * position[0] + position[2] * position[2]);
    Listener { position, right: [position[2] / along, 0.0, -position[0] / along], indoors: 0.0 }
}

/// 30 m from the engine.
pub fn close_by() -> Listener {
    outside([-10.0, 1.7, 28.0])
}

/// 60 m above the stand, where a source that is taken for another stands out: the vent is 43 m away, and the ground 60 m.
pub fn above() -> Listener {
    outside([0.0, 60.0, 5.0])
}

/// As far as a player can walk.
pub fn far_off() -> Listener {
    outside([-400.0, 1.7, 1_445.0])
}

/// A listener so many meters from a place, on the same height.
pub fn from_place(place: DVec3, meters: f64) -> Listener {
    outside([place.x, place.y, place.z + meters])
}
