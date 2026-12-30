//! The article of the Stand with its three parts and the stand itself, as the tables of the documents list its channels:
//! docs/design/articles/03 (3.8, 3.9), 04 (4.7, 4.8) and 05 (5.3), docs/design/procedures/04 (4.6) and 05 (5.2 to 5.4, 5.9).

use helio_shape::console::{BankOf, ChannelAnchor, Changes, Closer, ConsoleOf, ConsoleRules, Face};

/// How many sensors are fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensors {
    Supplied,
    Fewest,
    /// At least one of each.
    Most,
}

pub const SENSORS: [Sensors; 3] = [Sensors::Supplied, Sensors::Fewest, Sensors::Most];

/// The windows of 5.1 in points, and the size of the text.
pub const SIZES: [([f64; 2], f64); 8] = [
    ([1920.0, 1080.0], 0.75),
    ([1920.0, 1080.0], 1.0),
    ([1920.0, 1080.0], 1.5),
    ([1920.0, 1080.0], 2.0),
    ([1280.0, 720.0], 1.0),
    ([1280.0, 720.0], 2.0),
    ([1280.0, 800.0], 2.0),
    ([1280.0, 1080.0], 2.0),
];

pub fn rules((window, text): ([f64; 2], f64), gate_limits: u32) -> ConsoleRules {
    ConsoleRules { window, text, gate_limits, closer: Closer::Whole }
}

/// A channel: its name, its face, whether it is always on the Console, whether something can light its annunciator, and for a
/// reading how many sensors it has at least and as supplied.
struct Row(&'static str, Face, bool, bool, Option<[u8; 2]>);

const ENGINE: [Row; 25] = [
    Row("start", Face::Guarded, true, false, None),
    Row("shutdown", Face::Guarded, true, false, None),
    Row("throttle", Face::Setting, false, false, None),
    Row("mixture_trim", Face::Setting, false, false, None),
    Row("igniter_delay", Face::Setting, false, false, None),
    Row("chamber_pc", Face::Gauge, true, true, Some([1, 2])),
    Row("oxygen_flow", Face::Figure, false, false, Some([0, 1])),
    Row("fuel_flow", Face::Figure, false, false, Some([0, 1])),
    Row("pump_speed", Face::Figure, false, true, Some([0, 1])),
    Row("oxygen_inlet", Face::Figure, false, true, Some([0, 1])),
    Row("fuel_inlet", Face::Figure, false, true, Some([0, 1])),
    Row("oxygen_pump_outlet", Face::Figure, false, false, Some([0, 1])),
    Row("fuel_pump_outlet", Face::Figure, false, false, Some([0, 1])),
    Row("oxygen_manifold", Face::Figure, false, false, Some([0, 1])),
    Row("fuel_manifold", Face::Figure, false, false, Some([0, 1])),
    Row("turbine_temp", Face::Figure, false, true, Some([0, 1])),
    Row("throat_wall_temp", Face::Figure, false, true, Some([0, 1])),
    Row("nozzle_wall_temp", Face::Figure, false, false, Some([0, 1])),
    Row("coolant_temp", Face::Figure, false, true, Some([0, 1])),
    Row("pump_temp", Face::Figure, false, false, Some([0, 1])),
    Row("vibration", Face::Figure, false, true, Some([0, 1])),
    Row("peroxide_level", Face::Figure, false, true, Some([0, 1])),
    Row("oxygen_valve", Face::Figure, false, true, Some([0, 1])),
    Row("fuel_valve", Face::Figure, false, true, Some([0, 1])),
    Row("turbine_valve", Face::Figure, false, true, Some([0, 1])),
];
const TANK: [Row; 9] = [
    Row("gas_setting", Face::Setting, true, false, None),
    Row("gas_supply", Face::Switch, true, false, None),
    Row("vent", Face::Switch, true, false, None),
    Row("feed_valve", Face::Switch, true, false, None),
    Row("gas_pressure", Face::Gauge, true, true, Some([1, 1])),
    Row("level", Face::Level, true, true, Some([1, 1])),
    Row("liquid_temp", Face::Figure, false, false, Some([0, 1])),
    Row("vent_position", Face::Figure, false, true, Some([0, 1])),
    Row("shell_strain", Face::Figure, false, true, Some([0, 0])),
];
const STAND: [Row; 13] = [
    Row("power", Face::Switch, false, false, None),
    Row("oxygen_load", Face::Setting, false, false, None),
    Row("alcohol_load", Face::Setting, false, false, None),
    Row("oxygen_fill", Face::Switch, true, false, None),
    Row("alcohol_fill", Face::Switch, true, false, None),
    Row("oxygen_drain", Face::Switch, false, false, None),
    Row("alcohol_drain", Face::Switch, false, false, None),
    Row("deluge", Face::Switch, true, false, None),
    Row("thrust", Face::Gauge, true, true, Some([2, 2])),
    Row("outside_pressure", Face::Figure, false, false, Some([1, 1])),
    Row("outside_temp", Face::Figure, false, false, Some([1, 1])),
    Row("nitrogen_pressure", Face::Figure, false, false, Some([1, 1])),
    Row("deluge_flow", Face::Figure, false, true, Some([1, 1])),
];

/// The rows of 5.4 without the controls that come from another file.
const ENGINE_ROWS: [&[&str]; 5] = [
    &["oxygen_inlet", "pump_temp", "fuel_inlet"],
    &["pump_speed", "turbine_temp", "peroxide_level", "turbine_valve", "oxygen_pump_outlet", "fuel_pump_outlet"],
    &["mixture_trim", "oxygen_flow", "fuel_flow", "oxygen_valve", "fuel_valve", "oxygen_manifold", "fuel_manifold"],
    &["start", "shutdown", "igniter_delay", "throttle", "chamber_pc", "vibration"],
    &["throat_wall_temp", "coolant_temp", "nozzle_wall_temp"],
];
const TANK_ROWS: [&[&str]; 3] = [&["gas_setting", "gas_supply", "vent", "vent_position", "gas_pressure"], &["liquid_temp", "level"], &["shell_strain"]];
const STAND_ROWS: [&[&str]; 3] = [&["deluge", "deluge_flow"], &["thrust", "power", "nitrogen_pressure"], &["outside_pressure", "outside_temp"]];

/// 5.3: the readings that show that a control worked.
fn answers(address: &str) -> &'static [&'static str] {
    match address {
        "oxygen.gas_setting" | "oxygen.gas_supply" => &["oxygen.gas_pressure"],
        "alcohol.gas_setting" | "alcohol.gas_supply" => &["alcohol.gas_pressure"],
        "oxygen.vent" => &["oxygen.vent_position", "oxygen.gas_pressure"],
        "alcohol.vent" => &["alcohol.vent_position", "alcohol.gas_pressure"],
        "oxygen.feed_valve" => &["engine.oxygen_inlet", "engine.pump_temp"],
        "alcohol.feed_valve" => &["engine.fuel_inlet"],
        "engine.start" | "engine.shutdown" | "engine.throttle" | "engine.igniter_delay" => &["engine.chamber_pc"],
        "engine.mixture_trim" => &["engine.oxygen_flow", "engine.fuel_flow"],
        "stand.oxygen_load" | "stand.oxygen_fill" | "stand.oxygen_drain" => &["oxygen.level"],
        "stand.alcohol_load" | "stand.alcohol_fill" | "stand.alcohol_drain" => &["alcohol.level"],
        "stand.deluge" => &["stand.deluge_flow"],
        _ => &[],
    }
}

/// The controls in the order in which the text of the supplied firing first moves them (docs/design/procedures/02, 2.2).
const MOVED: [&str; 20] = [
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
/// 5.2: chamber pressure, thrust, throat wall, and the level of each tank.
const STRIPS: [&str; 5] = ["engine.chamber_pc", "stand.thrust", "engine.throat_wall_temp", "oxygen.level", "alcohol.level"];

fn channels<'a>(part: &'a str, rows: &'a [Row], order: &'a [&'a [&'a str]], sensors: Sensors) -> impl Iterator<Item = ChannelAnchor> + 'a {
    rows.iter().map(move |Row(name, face, critical, watched, fitted)| {
        let address = format!("{part}.{name}");
        let place = |row: &&[&str]| row.iter().position(|other| other == name);
        ChannelAnchor {
            part: part.into(),
            face: *face,
            critical: *critical,
            watched: *watched,
            fitted: match (sensors, fitted) {
                (Sensors::Most, _) | (_, None) => true,
                (Sensors::Fewest, Some([fewest, _])) => *fewest != 0,
                (Sensors::Supplied, Some([_, supplied])) => *supplied != 0,
            },
            row: order.iter().enumerate().find_map(|(i, row)| Some((i as u32, place(row)? as u32))),
            answers: answers(&address).iter().map(ToString::to_string).collect(),
            wider: false,
            address,
        }
    })
}

/// What the Console of the article of the Stand is laid out from.
pub fn article(sensors: Sensors) -> ConsoleOf {
    let gauges = |all: &[(&str, u32)]| all.iter().map(|(name, cells)| ((*name).into(), *cells)).collect();
    let bank = |id: &str, family: &str, all: &[(&str, u32)]| BankOf { id: id.into(), family: family.into(), gauges: gauges(all) };
    let parts = [("oxygen", &TANK[..], &TANK_ROWS[..]), ("alcohol", &TANK, &TANK_ROWS), ("engine", &ENGINE, &ENGINE_ROWS), ("stand", &STAND, &STAND_ROWS)];
    ConsoleOf {
        banks: vec![
            bank("oxygen", "base.tank", &[("Gauge", 2)]),
            bank("alcohol", "base.tank", &[("Gauge", 2)]),
            bank("engine", "base.liquid-engine", &[]),
            bank("stand", "base.test-stand", &[("Bottles", 3), ("Air", 2)]),
        ],
        channels: parts.into_iter().flat_map(|(part, rows, order)| channels(part, rows, order, sensors)).collect(),
        moved: MOVED.map(Into::into).to_vec(),
        strips: STRIPS.map(Into::into).to_vec(),
        changes: Changes::default(),
    }
}

/// The same with the channels of one part in no row, as if its file had no `[console]`.
pub fn without_rows(mut of: ConsoleOf, part: &str) -> ConsoleOf {
    of.channels.iter_mut().filter(|channel| channel.part == part).for_each(|channel| channel.row = None);
    of
}
