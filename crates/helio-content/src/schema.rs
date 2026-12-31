//! What the program itself fixes for each kind of part and of fixed work (docs/tech/06, section 7.1): the values that the physics reads,
//! the names it has models for, the subsystems, and the figures that a file may name. A file has all of these values and may add others,
//! which only its own shape and hours can use.

use helio_units::Dimension;

/// What a value has to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Needs {
    Number(Dimension),
    /// The thickness of a wall that the simulation can size, so its default may be `auto`.
    Wall,
    /// One or more of these.
    OneOf(&'static [&'static str]),
    /// Entries of the material library.
    Material,
}

/// Where a figure comes from, and with that which hours may name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// The design alone.
    Design,
    /// The plan of a firing. Only what a firing itself costs may name it.
    Plan,
}

/// Whether a part has this result by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alone {
    Yes,
    /// It hangs on another part of the vehicle too, whose draft holds it.
    No,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Schema {
    pub id: &'static str,
    /// Nothing for a fixed work, which has no subsystems and no hours of its own.
    pub subsystems: &'static [&'static str],
    pub values: &'static [(&'static str, Needs)],
    /// The calculated figures that hours and the end of a gauge may name.
    pub figures: &'static [(&'static str, Dimension, From)],
    /// A result that the player can type, behind the value that is solved for it, in the order in which they are solved.
    pub solved: &'static [(&'static str, &'static str, Dimension, Alone)],
    /// The settings whose ends follow from what stands there, so that the file gives no default.
    pub set_by_article: &'static [&'static str],
}

const NUMBER: Needs = Needs::Number(Dimension::NUMBER);
const LENGTH: Needs = Needs::Number(Dimension::LENGTH);
const PRESSURE: Needs = Needs::Number(Dimension::PRESSURE);
const FLOW: Needs = Needs::Number(Dimension::FLOW);

/// docs/design/articles/03-liquid-engine.md, sections 3.1 to 3.6.
const ENGINE: Schema = Schema {
    id: "family.engine/1",
    subsystems: &["chamber", "nozzle", "cooling", "pumps", "valves"],
    values: &[
        ("propellants", Needs::OneOf(&["lox-ethanol75"])),
        ("cycle", Needs::OneOf(&["peroxide-turbine"])),
        ("cooling", Needs::OneOf(&["regenerative"])),
        ("injector", Needs::OneOf(&["like-on-like"])),
        ("wall_material", Needs::Material),
        ("damping", Needs::OneOf(&["none", "baffles", "cavities", "baffles-and-cavities"])),
        ("inducers", Needs::OneOf(&["none", "fitted"])),
        ("build", Needs::OneOf(&["sturdy", "conventional", "light"])),
        ("chamber_pressure", PRESSURE),
        ("throat_diameter", LENGTH),
        ("area_ratio", NUMBER),
        ("mixture_ratio", NUMBER),
        ("contraction_ratio", NUMBER),
        ("characteristic_length", LENGTH),
        ("bell_length", NUMBER),
        ("film_cooling", NUMBER),
        ("wall_thickness", Needs::Wall),
        ("coolant_speed", Needs::Number(Dimension::SPEED)),
        ("orifice_diameter", LENGTH),
        ("injector_drop", NUMBER),
        ("pump_inlet_pressure", PRESSURE),
        ("peroxide_time", Needs::Number(Dimension::TIME)),
    ],
    figures: &[
        ("thrust", Dimension::FORCE, From::Design),
        ("thrust_vacuum", Dimension::FORCE, From::Design),
        ("specific_impulse", Dimension::TIME, From::Design),
        ("specific_impulse_vacuum", Dimension::TIME, From::Design),
        ("total_flow", Dimension::FLOW, From::Design),
        ("oxygen_flow", Dimension::FLOW, From::Design),
        ("fuel_flow", Dimension::FLOW, From::Design),
        ("turbine_flow", Dimension::FLOW, From::Design),
        ("dry_mass", Dimension::MASS, From::Design),
        ("peroxide_mass", Dimension::MASS, From::Design),
        ("length", Dimension::LENGTH, From::Design),
        ("chamber_length", Dimension::LENGTH, From::Design),
        ("chamber_diameter", Dimension::LENGTH, From::Design),
        ("exit_diameter", Dimension::LENGTH, From::Design),
        ("chamber_area", Dimension::AREA, From::Design),
        ("nozzle_area", Dimension::AREA, From::Design),
        ("coolant_gap", Dimension::LENGTH, From::Design),
        ("wall_temperature", Dimension::TEMPERATURE, From::Design),
        ("wall_needed", Dimension::LENGTH, From::Design),
        ("wall_load", Dimension::PRESSURE, From::Design),
        ("wall_holds", Dimension::PRESSURE, From::Design),
        ("outer_wall", Dimension::LENGTH, From::Design),
        ("heat_flux", HEAT_FLUX, From::Design),
        ("burnout_flux", HEAT_FLUX, From::Design),
        ("coolant_temperature", Dimension::TEMPERATURE, From::Design),
        ("coolant_boiling", Dimension::TEMPERATURE, From::Design),
        ("oxygen_pump_pressure", Dimension::PRESSURE, From::Design),
        ("fuel_pump_pressure", Dimension::PRESSURE, From::Design),
        ("pump_power", Dimension::POWER, From::Design),
        ("pump_speed", Dimension::TURN, From::Design),
        ("oxygen_inlet_needed", Dimension::PRESSURE, From::Design),
        ("fuel_inlet_needed", Dimension::PRESSURE, From::Design),
        ("chug_limit", Dimension::NUMBER, From::Design),
        ("tone_frequency", Dimension::FREQUENCY, From::Design),
        ("tone_index", Dimension::NUMBER, From::Design),
        ("separation_margin", Dimension::NUMBER, From::Design),
        ("injector_holes", Dimension::NUMBER, From::Design),
        ("sensor_count", Dimension::NUMBER, From::Design),
    ],
    solved: &[
        ("throat_diameter", "thrust", Dimension::FORCE, Alone::Yes),
        ("area_ratio", "exit_diameter", Dimension::LENGTH, Alone::Yes),
        ("characteristic_length", "chamber_length", Dimension::LENGTH, Alone::Yes),
    ],
    set_by_article: &[],
};

/// Watts for each square meter.
const HEAT_FLUX: Dimension = Dimension([0, 1, -3, 0, 0, 0, 0]);

/// docs/design/articles/04-tank.md, sections 4.1 to 4.6, and 05, section 5.2.
const TANK: Schema = Schema {
    id: "family.tank/1",
    subsystems: &["shell", "gas", "insulation", "outlet"],
    values: &[
        ("contents", Needs::OneOf(&["lox", "ethanol75"])),
        ("material", Needs::Material),
        ("construction", Needs::OneOf(&["plain"])),
        ("pressurization", Needs::OneOf(&["site-gas"])),
        ("insulation", Needs::OneOf(&["none", "foam"])),
        ("diameter", LENGTH),
        ("barrel_length", LENGTH),
        ("barrel_skin", Needs::Wall),
        ("dome_skin", Needs::Wall),
        ("relief_pressure", PRESSURE),
        ("outlet_diameter", LENGTH),
        ("line_length", LENGTH),
    ],
    // Not `rated_cycles`, which a file may not name.
    figures: &[
        ("volume", Dimension::VOLUME, From::Design),
        ("capacity", Dimension::MASS, From::Design),
        ("surface_area", Dimension::AREA, From::Design),
        ("length", Dimension::LENGTH, From::Design),
        ("dry_mass", Dimension::MASS, From::Design),
        ("skin_needed", Dimension::LENGTH, From::Design),
        ("burst_pressure", Dimension::PRESSURE, From::Design),
        ("crush_pressure", Dimension::PRESSURE, From::Design),
        ("boil_off", Dimension::FLOW, From::Design),
        ("sensor_count", Dimension::NUMBER, From::Design),
        ("loaded_mass", Dimension::MASS, From::Plan),
    ],
    solved: &[("barrel_length", "capacity", Dimension::MASS, Alone::Yes), ("barrel_length", "burn_time", Dimension::TIME, Alone::No)],
    set_by_article: &[],
};

/// docs/design/articles/05-a-firing.md, section 5.3.
const TEST_STAND: Schema = Schema {
    id: "work.test-stand/1",
    subsystems: &[],
    values: &[
        ("thrust", Needs::Number(Dimension::FORCE)),
        ("engine_length", LENGTH),
        ("engine_diameter", LENGTH),
        ("tank_length", LENGTH),
        ("tank_diameter", LENGTH),
        ("electric_power", Needs::Number(Dimension::POWER)),
        ("deluge_flow", FLOW),
        ("fill_flow", FLOW),
        ("bottle_pressure", PRESSURE),
        ("gas_flow", FLOW),
    ],
    figures: &[],
    solved: &[],
    // They end at the capacity of the tank that they fill, and start there when that tank is mounted.
    set_by_article: &["oxygen_load", "alcohol_load"],
};

/// Watts for each meter and kelvin.
const CONDUCTIVITY: Dimension = Dimension([1, 1, -3, 0, -1, 0, 0]);

/// What an entry of the material library can say of its metal, by the names of docs/tech/10, section 7 (STR-M1), and with them what PRP-M6
/// asks of the hot wall of a chamber.
pub const PROPERTIES: [(&str, Dimension); 7] = [
    ("stiffness", Dimension::PRESSURE),
    ("ultimate_strength", Dimension::PRESSURE),
    ("yield_strength", Dimension::PRESSURE),
    ("use_limit", Dimension::TEMPERATURE),
    ("fatigue_strength", Dimension::PRESSURE),
    ("fatigue_exponent", Dimension::NUMBER),
    ("conductivity", CONDUCTIVITY),
];
/// The bodies of `helio-ephemeris`, by their names there.
pub const EPHEMERIS: [&str; 11] = [
    "sun",
    "mercury",
    "venus",
    "earth",
    "mars system",
    "jupiter system",
    "saturn system",
    "uranus system",
    "neptune system",
    "pluto system",
    "moon",
];
/// The models of an atmosphere.
pub const ATMOSPHERES: [&str; 1] = ["earth"];
/// Beside the names of its other jobs, what a job of a Site can follow.
pub const FIRING: &str = "firing";

/// Where a channel can work.
pub const REGIMES: [&str; 3] = ["live", "coast", "campaign"];
/// What a control on board is flown with. One without it belongs to the systems.
pub const AXES: [&str; 5] = ["pitch", "yaw", "roll", "engine", "sequence"];
/// Who can speak on the loop (docs/design/procedures/10, section 10.1).
pub const POSITIONS: [&str; 7] = ["control", "pad", "propulsion", "guidance", "cabin", "recovery", "home"];
/// Words that a Procedure already reads as something else, so that no channel can have them (docs/tech/05, section 6).
pub const TAKEN: [&str; 6] = ["design", "loads", "sigma", "age", "valid", "wanted"];
/// The tables of work and what their hours are for. Those of the last three are for a unit that is there already.
pub const WORK: [&str; 6] = ["build", "mount", "firing", "turnaround", "teardown", "overhaul"];

impl Schema {
    pub const ALL: [&Schema; 3] = [&ENGINE, &TANK, &TEST_STAND];

    pub fn of(id: &str) -> Option<&'static Schema> {
        Schema::ALL.into_iter().find(|schema| schema.id == id)
    }

    /// Whether it is of a fixed work of a Site, and not of an Article.
    pub fn is_work(&self) -> bool {
        self.id.starts_with("work.")
    }

    pub fn needs(&self, value: &str) -> Option<Needs> {
        self.values.iter().find(|(name, _)| *name == value).map(|(_, needs)| *needs)
    }

    /// Which kind of quantity a result is that this value can be solved for.
    pub fn solves(&self, value: &str, result: &str, alone: Alone) -> Option<Dimension> {
        self.solved.iter().find(|(of, figure, _, own)| (*of, *figure, *own) == (value, result, alone)).map(|(_, _, dimension, _)| *dimension)
    }

    pub fn figure(&self, name: &str) -> Option<(Dimension, From)> {
        self.figures.iter().find(|(figure, ..)| *figure == name).map(|(_, dimension, from)| (*dimension, *from))
    }
}
