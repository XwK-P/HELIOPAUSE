//! The supplied article: engine number 7, two tanks and the stand, with every channel of the articles document (3.8, 3.9, 4.7, 4.8
//! and 5.3).

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use helio_record::{ChannelId, Counter, DefinitionHash, ObjectId};
use helio_shape::console::Changes;
use helio_view::console::{Article, Channel, Part};
use helio_view::{BlockView, UnitState, UnitView};

use crate::Recording;

pub const STAND: ObjectId = ObjectId(1);
pub const ENGINE: ObjectId = ObjectId(17);
pub const NEXT_ENGINE: ObjectId = ObjectId(18);
pub const OXYGEN: ObjectId = ObjectId(31);
pub const ALCOHOL: ObjectId = ObjectId(32);
pub const ENGINE_BLOCK: ObjectId = ObjectId(2);
pub const OXYGEN_BLOCK: ObjectId = ObjectId(3);
pub const ALCOHOL_BLOCK: ObjectId = ObjectId(4);
/// The block of the whole.
pub const ASSEMBLY: ObjectId = ObjectId(5);

pub const BAR: f64 = 1e5;
/// Turns a minute, in rad/s.
pub const RPM: f64 = core::f64::consts::TAU / 60.0;
const G: f64 = 9.806_65;

type Row = (&'static str, [f64; 2], u8);

const ENGINE_CHANNELS: &[Row] = &[
    ("start", [0.0, 0.0], 0),
    ("shutdown", [0.0, 0.0], 0),
    ("throttle", [0.40, 1.07], 0),
    ("mixture_trim", [-0.10, 0.10], 0),
    ("igniter_delay", [-0.50, 0.50], 0),
    ("chamber_pc", [0.0, 20.0 * BAR], 2),
    ("oxygen_flow", [0.0, 31.75], 1),
    ("fuel_flow", [0.0, 24.375], 1),
    ("pump_speed", [0.0, 12_430.0 * RPM], 1),
    ("oxygen_inlet", [0.0, 10.0 * BAR], 1),
    ("fuel_inlet", [0.0, 10.0 * BAR], 1),
    ("oxygen_pump_outlet", [0.0, 26.1 * BAR], 1),
    ("fuel_pump_outlet", [0.0, 32.5 * BAR], 1),
    ("oxygen_manifold", [0.0, 26.1 * BAR], 1),
    ("fuel_manifold", [0.0, 26.1 * BAR], 1),
    ("turbine_temp", [0.0, 900.0], 1),
    ("throat_wall_temp", [0.0, 1300.0], 1),
    ("nozzle_wall_temp", [0.0, 1300.0], 1),
    ("coolant_temp", [0.0, 600.0], 1),
    ("pump_temp", [0.0, 350.0], 1),
    ("vibration", [0.0, 100.0 * G], 1),
    ("peroxide_level", [0.0, 1.0], 1),
    ("oxygen_valve", [0.0, 1.0], 1),
    ("fuel_valve", [0.0, 1.0], 1),
    ("turbine_valve", [0.0, 1.0], 1),
];

/// `relief` is where the relief valve opens, Pa.
fn tank_channels(relief: f64) -> Vec<Row> {
    vec![
        ("gas_setting", [1.05 * BAR, relief], 0),
        ("gas_supply", [0.0, 1.0], 0),
        ("vent", [0.0, 1.0], 0),
        ("feed_valve", [0.0, 1.0], 0),
        ("gas_pressure", [0.0, 1.5 * relief], 1),
        ("level", [0.0, 1.0], 1),
        ("liquid_temp", [0.0, 400.0], 1),
        ("vent_position", [0.0, 1.0], 1),
        ("gas_gauge", [0.0, 1.5 * relief], 1),
    ]
}

const STAND_CHANNELS: &[Row] = &[
    ("power", [0.0, 1.0], 0),
    ("oxygen_load", [0.0, 1560.0], 0),
    ("alcohol_load", [0.0, 1200.0], 0),
    ("oxygen_fill", [0.0, 1.0], 0),
    ("alcohol_fill", [0.0, 1.0], 0),
    ("oxygen_drain", [0.0, 1.0], 0),
    ("alcohol_drain", [0.0, 1.0], 0),
    ("deluge", [0.0, 1.0], 0),
    ("thrust", [0.0, 312.5e3], 2),
    ("outside_pressure", [0.0, 1.2 * BAR], 1),
    ("outside_temp", [0.0, 330.0], 1),
    ("nitrogen_pressure", [0.0, 250.0 * BAR], 1),
    ("deluge_flow", [0.0, 225.0], 1),
    ("nitrogen_gauge", [0.0, 250.0 * BAR], 1),
    ("air_thermometer", [0.0, 330.0], 1),
];

/// The controls as the supplied text first moves them.
const MOVED: &[&str] = &[
    "stand.oxygen_load",
    "oxygen.gas_setting",
    "stand.alcohol_load",
    "alcohol.gas_setting",
    "engine.throttle",
    "engine.mixture_trim",
    "engine.igniter_delay",
    "oxygen.gas_supply",
    "alcohol.gas_supply",
    "oxygen.vent",
    "alcohol.vent",
    "stand.oxygen_drain",
    "stand.alcohol_drain",
    "alcohol.feed_valve",
    "oxygen.feed_valve",
    "stand.oxygen_fill",
    "stand.alcohol_fill",
    "stand.deluge",
    "engine.start",
    "engine.shutdown",
];

fn part(name: &str, unit: ObjectId, family: &str, rows: &[Row]) -> Part {
    let channel = |(channel, scale, sensors): &Row| Channel {
        name: String::from(*channel),
        address: ChannelId::new(&alloc::format!("{name}.{channel}")),
        scale: *scale,
        sensors: *sensors,
    };
    Part { name: name.into(), unit, family: family.into(), channels: rows.iter().map(channel).collect() }
}

pub fn article() -> Arc<Article> {
    let parts = vec![
        part("engine", ENGINE, "base.engine.pump-fed", ENGINE_CHANNELS),
        part("oxygen", OXYGEN, "base.tank.pressurized", &tank_channels(2.9 * BAR)),
        part("alcohol", ALCOHOL, "base.tank.pressurized", &tank_channels(2.7 * BAR)),
        part("stand", STAND, "base.test-stand", STAND_CHANNELS),
    ];
    let moved = MOVED.iter().map(|address| ChannelId::new(address)).collect();
    Arc::new(Article { parts, text: ("base.static-fire".into(), 1), moved, gate_rows: 3, changes: Changes::default() })
}

pub fn units(recording: Recording, ended: bool) -> Vec<UnitView> {
    let fired = u32::from(recording == Recording::LostEngine);
    let lost = fired == 1 && ended;
    let mounted = if ended { UnitState::Mounted } else { UnitState::InUse };
    let unit = |id: ObjectId, block: u64, serial: u32, state: UnitState, tests: u32, used: Vec<(Counter, f64, f64)>| UnitView {
        id,
        block: ObjectId(block),
        serial,
        name: None,
        level: 3,
        state,
        used,
        tests,
    };
    let life = 0.215 * f64::from(fired + u32::from(ended));
    vec![
        unit(ENGINE, 2, 7, if lost { UnitState::Lost } else { mounted }, fired, vec![(Counter::Life, life, 0.8)]),
        unit(NEXT_ENGINE, 2, 8, UnitState::OnHand, 0, vec![(Counter::Life, 0.0, 0.8)]),
        unit(ObjectId(19), 2, 9, UnitState::OnHand, 0, vec![(Counter::Life, 0.0, 0.8)]),
        unit(ObjectId(20), 2, 10, UnitState::OnHand, 0, vec![(Counter::Life, 0.0, 0.8)]),
        unit(OXYGEN, 3, 1, mounted, fired, vec![(Counter::Fillings, 7.0, 6_590_000.0)]),
        unit(ALCOHOL, 4, 2, mounted, fired, vec![(Counter::Fillings, 7.0, 18_100_000.0)]),
    ]
}

pub fn blocks() -> Vec<BlockView> {
    let block = |id: u64, family: &str, number: u32| BlockView {
        id: ObjectId(id),
        family: family.into(),
        number,
        hash: DefinitionHash(id),
        text: "".into(),
        from: None,
        inquiries: Vec::new(),
        notes: Vec::new(),
    };
    vec![block(2, "base.engine.pump-fed", 1), block(3, "base.tank.pressurized", 1), block(4, "base.tank.pressurized", 2), block(5, "vehicle", 1)]
}
