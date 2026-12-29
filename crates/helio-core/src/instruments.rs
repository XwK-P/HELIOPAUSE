//! What the instruments read: the truth through sensors with a fixed bias and some noise (PRP-M18).

use alloc::vec::Vec;
use helio_math::{chance, max};
use helio_view::{Channel, Reading, Unit};
use helio_world::{Stand, World};
use sim_propulsion::{ALCOHOL, Engine, OXYGEN, Phase, WALL_LIMIT};

/// Bias, one standard deviation, as a share of the reading (PRP-M18).
fn bias(unit: Unit) -> f64 {
    match unit {
        Unit::Newton | Unit::KilogramPerSecond => 0.0025,
        Unit::Pascal | Unit::Fraction => 0.005,
        Unit::Kelvin => 0.01,
        Unit::RadianPerSecond => 0.0,
    }
}

/// Noise as a share of full scale, one standard deviation (Tuned by judgment).
const NOISE: f64 = 0.0008;

struct Dial {
    channel: Channel,
    truth: f64,
    full_scale: f64,
    rated: Option<f64>,
    low: Option<f64>,
    high: Option<f64>,
}

impl Dial {
    fn new(channel: Channel, truth: f64, full_scale: f64) -> Dial {
        Dial { channel, truth, full_scale, rated: None, low: None, high: None }
    }

    fn rated(self, rated: f64) -> Dial {
        Dial { rated: Some(rated), ..self }
    }

    fn limits(self, low: Option<f64>, high: Option<f64>) -> Dial {
        Dial { low, high, ..self }
    }

    fn read(&self, world: &World) -> Reading {
        let place = 0x1000 + (world.stand.id.0 << 8) + self.channel as u64;
        let unit = self.channel.unit();
        let gain = 1.0 + bias(unit) * chance::normal(world.seed, place, 0);
        // A normal draw uses two counters for each moment, so the top bit of a clock before the year 2000 has no room.
        let moment = world.clock.0 as u64 & (u64::MAX >> 1);
        let noise = NOISE * self.full_scale * chance::normal(world.seed, place | 1 << 32, moment);
        let value = self.truth * gain + noise;
        // A pressure, level or temperature cannot read below nothing. A load cell or a flow meter can.
        let value = if matches!(unit, Unit::Newton | Unit::KilogramPerSecond) { value } else { max(0.0, value) };
        Reading { channel: self.channel, value, full_scale: self.full_scale, rated: self.rated, low: self.low, high: self.high }
    }
}

pub fn readings(world: &World, engine: &Engine) -> Vec<Reading> {
    dials(world, engine).iter().map(|d| d.read(world)).collect()
}

fn dials(world: &World, engine: &Engine) -> [Dial; 14] {
    let stand = &world.stand;
    let s = &stand.engine;
    let r = &engine.rated;
    // Low chamber pressure is only trouble once the engine should be at full thrust.
    let low = (s.phase == Phase::Mainstage).then_some(0.8 * r.chamber_pressure);
    let tank = |channel, i: usize| {
        let t = &Stand::TANKS[i];
        Dial::new(channel, t.pressure(&stand.tanks[i]), 4e5).rated(t.flight_pressure).limits(None, Some(t.relief + 0.2e5))
    };
    let level = |channel, share| Dial::new(channel, share, 1.0).limits(Some(0.05), None);
    [
        Dial::new(Channel::ChamberPressure, engine.pressure(s, world.site.pressure), 25e5)
            .rated(r.chamber_pressure)
            .limits(low, Some(1.2 * r.chamber_pressure)),
        Dial::new(Channel::Thrust, engine.thrust(s, world.site.pressure), 125e3).rated(r.thrust + r.exhaust_thrust),
        Dial::new(Channel::PumpSpeed, s.speed() * r.pump_speed, 1.3 * r.pump_speed).rated(r.pump_speed).limits(None, Some(1.15 * r.pump_speed)),
        tank(Channel::OxygenTankPressure, OXYGEN),
        tank(Channel::AlcoholTankPressure, ALCOHOL),
        level(Channel::OxygenLevel, Stand::TANKS[OXYGEN].level(&stand.tanks[OXYGEN])),
        level(Channel::AlcoholLevel, Stand::TANKS[ALCOHOL].level(&stand.tanks[ALCOHOL])),
        level(Channel::PeroxideLevel, stand.peroxide / Stand::PEROXIDE_CAPACITY),
        Dial::new(Channel::ThroatWallTemperature, s.walls[0], 1300.0).limits(None, Some(WALL_LIMIT)),
        Dial::new(Channel::NozzleWallTemperature, s.walls[1], 1300.0).limits(None, Some(WALL_LIMIT)),
        Dial::new(Channel::PumpTemperature, s.pump_temperature, 320.0).limits(None, Some(120.2)),
        Dial::new(Channel::OxygenFlow, s.flows.drawn[OXYGEN], 32.0).rated(r.flow[OXYGEN]),
        Dial::new(Channel::AlcoholFlow, s.flows.drawn[ALCOHOL], 25.0).rated(r.flow[ALCOHOL]),
        Dial::new(Channel::DelugeFlow, stand.deluge_valve * Stand::DELUGE, 250.0).rated(Stand::DELUGE),
    ]
}
