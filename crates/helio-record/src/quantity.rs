//! What a number in a row measures, and in which unit (docs/design/record/03-the-log.md, section 3.9).

use alloc::format;
use alloc::string::String;

use helio_math::digest::Digest;
use helio_math::state::Hashed;

use crate::{Condition, Mechanism};

/// SI, except where a document counts otherwise. Shares go from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Pascal,
    Newton,
    RadianPerSecond,
    Kelvin,
    KilogramPerSecond,
    /// A share, such as of a full tank.
    Fraction,
    /// A plain number.
    Number,
    /// The number of a name, in the list of names.
    Name,
    Second,
    Day,
    Kilogram,
    Meter,
    SquareMeter,
    CubicMeter,
    AstronomicalUnit,
    MeterPerSecond,
    MeterPerSecondSquared,
    Radian,
    Watt,
    WattPerSquareMeter,
    Joule,
    Ampere,
    Volt,
    Hertz,
    PascalRadian,
    Sievert,
    SievertPerSecond,
    Decibel,
    Tesla,
    PerCubicMeter,
}

impl Unit {
    pub fn symbol(self) -> &'static str {
        match self {
            Unit::Pascal => "Pa",
            Unit::Newton => "N",
            Unit::RadianPerSecond => "rad/s",
            Unit::Kelvin => "K",
            Unit::KilogramPerSecond => "kg/s",
            Unit::Fraction | Unit::Number | Unit::Name => "",
            Unit::Second => "s",
            Unit::Day => "d",
            Unit::Kilogram => "kg",
            Unit::Meter => "m",
            Unit::SquareMeter => "m²",
            Unit::CubicMeter => "m³",
            Unit::AstronomicalUnit => "au",
            Unit::MeterPerSecond => "m/s",
            Unit::MeterPerSecondSquared => "m/s²",
            Unit::Radian => "rad",
            Unit::Watt => "W",
            Unit::WattPerSquareMeter => "W/m²",
            Unit::Joule => "J",
            Unit::Ampere => "A",
            Unit::Volt => "V",
            Unit::Hertz => "Hz",
            Unit::PascalRadian => "Pa rad",
            Unit::Sievert => "Sv",
            Unit::SievertPerSecond => "Sv/s",
            Unit::Decibel => "dB",
            Unit::Tesla => "T",
            Unit::PerCubicMeter => "1/m³",
        }
    }

    /// A value in the unit a person reads on a dial, and that unit's symbol.
    pub fn shown(self, value: f64) -> (f64, &'static str) {
        match self {
            Unit::Pascal => (value / 1e5, "bar"),
            Unit::Newton => (value / 1e3, "kN"),
            Unit::RadianPerSecond => (value * 60.0 / core::f64::consts::TAU, "rpm"),
            Unit::Kelvin => (value - 273.15, "°C"),
            Unit::Fraction => (value * 100.0, "%"),
            Unit::Radian => (value * 180.0 / core::f64::consts::PI, "°"),
            other => (value, other.symbol()),
        }
    }
}

/// What a number measures. The numbers are frozen, because rows with them are stored for as long as a campaign lives.
///
/// | From | |
/// |---|---|
/// | 1 | Plain: what a channel reads, a control sets or a plan chooses |
/// | 101 | The lines of the Margin Sheet |
/// | 201 | What the events add |
/// | 301 | The conditions: 300 and the number of the condition |
/// | 10,001 | The failures: 10,000 and the number of the mechanism |
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quantity(u16);

const CONDITIONS: u16 = 300;
const MECHANISMS: u16 = 10_000;

macro_rules! quantities {
    ($($name:ident = ($number:literal, $id:literal, $unit:ident),)*) => {
        impl Quantity {
            $(pub const $name: Quantity = Quantity($number);)*

            /// Those with a number of their own, without conditions and failures.
            pub const ALL: &[Quantity] = &[$(Quantity::$name,)*];

            fn row(self) -> Option<(&'static str, Unit)> {
                match self.0 {
                    $($number => Some(($id, Unit::$unit)),)*
                    _ => None,
                }
            }
        }
    };
}

quantities! {
    PRESSURE = (1, "pressure", Pascal),
    TEMPERATURE = (2, "temperature", Kelvin),
    FLOW = (3, "flow", KilogramPerSecond),
    ROTATION = (4, "rotation", RadianPerSecond),
    VIBRATION = (5, "vibration", MeterPerSecondSquared),
    FORCE = (6, "force", Newton),
    LEVEL = (7, "level", Fraction),
    POSITION = (8, "position", Fraction),
    STRAIN = (9, "strain", Number),
    TIME = (10, "time", Second),
    MASS = (11, "mass", Kilogram),
    LENGTH = (12, "length", Meter),
    RATIO = (13, "ratio", Number),
    CHOICE = (14, "choice", Name),
    SWITCH = (15, "switch", Name),
    SPEED = (16, "speed", MeterPerSecond),
    ANGLE = (17, "angle", Radian),
    POWER = (18, "power", Watt),
    ENERGY = (19, "energy", Joule),
    CURRENT = (20, "current", Ampere),
    VOLTAGE = (21, "voltage", Volt),
    COUNT = (22, "count", Number),

    DRY_MASS = (101, "dry-mass", Kilogram),
    INSTRUMENTS = (102, "instruments", Kilogram),
    LEFT = (103, "left", Kilogram),
    PUMP_POWER = (104, "pump-power", Watt),
    ELECTRIC_POWER = (105, "electric-power", Watt),
    THROAT_WALL = (106, "throat-wall", Kelvin),
    BURNOUT = (107, "burnout", WattPerSquareMeter),
    COOLANT_OUTLET = (108, "coolant-outlet", Kelvin),
    TURBINE_GAS = (109, "turbine-gas", Kilogram),
    NITROGEN = (110, "nitrogen", Kilogram),
    BOIL_OFF = (111, "boil-off", KilogramPerSecond),
    CHAMBER_PRESSURE = (112, "chamber-pressure", Pascal),
    PUMP_SPEED = (113, "pump-speed", RadianPerSecond),
    OXYGEN_SUCTION = (114, "oxygen-suction", Number),
    FUEL_SUCTION = (115, "fuel-suction", Number),
    CHUG = (116, "chug", Fraction),
    TONE = (117, "tone", Number),
    SEPARATION = (118, "separation", Number),
    WALL_STRENGTH = (119, "wall-strength", Pascal),
    WEAR = (120, "wear", Number),
    RELIEF = (121, "relief", Pascal),
    SKIN = (122, "skin", Pascal),
    OUTSIDE_PRESSURE = (123, "outside-pressure", Pascal),
    CYCLES = (124, "cycles", Number),
    THRUST_ON_STAND = (125, "thrust-on-stand", Newton),

    START_DELAY = (201, "start-delay", Second),
    RUN_TIME = (202, "run-time", Second),
    TURBINE_TEMP = (203, "turbine-temp", Kelvin),
    RINGING_FREQUENCY = (204, "ringing-frequency", Hertz),
    GAS_PRESSURE = (205, "gas-pressure", Pascal),
    TIME_BEFORE_PLAN = (206, "time-before-plan", Second),
    LOST_MASS = (207, "lost-mass", Kilogram),
    CRACK_LENGTH = (208, "crack-length", Meter),
    MOVE_DELAY = (209, "move-delay", Second),
    LOAD_OVER_LIMIT = (210, "load-over-limit", Number),
    AIR_LOAD = (211, "air-load", PascalRadian),
    BOND_TEMPERATURE = (212, "bond-temperature", Kelvin),
    OPENING_SPEED = (213, "opening-speed", MeterPerSecond),
    ATTITUDE_ERROR = (214, "attitude-error", Radian),
    POSITION_ERROR = (215, "position-error", Meter),
    BUS_CURRENT = (216, "bus-current", Ampere),
    COOLANT_FLOW = (217, "coolant-flow", KilogramPerSecond),
    CABIN_PRESSURE = (218, "cabin-pressure", Pascal),
    CARBON_DIOXIDE = (219, "carbon-dioxide", Pascal),
    OXYGEN_SHARE = (220, "oxygen-share", Pascal),
    HUMIDITY = (221, "humidity", Fraction),
    DOSE = (222, "dose", Sievert),
    DOSE_RATE = (223, "dose-rate", SievertPerSecond),
    WORKLOAD = (224, "workload", Fraction),
    TIME_AFTER_PLAN = (225, "time-after-plan", Second),
    WIND = (226, "wind", MeterPerSecond),
    CLOUD = (227, "cloud", Fraction),
    HEIGHT = (228, "height", Meter),
    PARTICLE_WIDTH = (229, "particle-width", Meter),
    CONTACT_SPEED = (230, "contact-speed", MeterPerSecond),
    LINK_MARGIN = (231, "link-margin", Decibel),
    FIELD_STRENGTH = (232, "field-strength", Tesla),
    DENSITY = (233, "density", PerCubicMeter),
    CHARGE = (234, "charge", Joule),
}

impl Quantity {
    /// Nothing if no quantity has this number.
    pub fn from_number(number: u16) -> Option<Quantity> {
        let quantity = Quantity(number);
        (quantity.row().is_some() || quantity.condition().is_some() || quantity.mechanism().is_some()).then_some(quantity)
    }

    pub fn from_id(id: &str) -> Option<Quantity> {
        let plain = Quantity::ALL.iter().copied().find(|quantity| quantity.row().is_some_and(|(name, _)| name == id));
        plain.or_else(|| Condition::from_id(id).map(Quantity::from)).or_else(|| Mechanism::from_id(id).map(Quantity::from))
    }

    pub fn number(self) -> u16 {
        self.0
    }

    pub fn id(self) -> &'static str {
        match (self.row(), self.condition(), self.mechanism()) {
            (Some((id, _)), _, _) => id,
            (_, Some(condition), _) => condition.id(),
            (_, _, Some(mechanism)) => mechanism.id(),
            _ => "",
        }
    }

    pub fn unit(self) -> Unit {
        match (self.row(), self.condition()) {
            (Some((_, unit)), _) => unit,
            (_, Some(condition)) => condition.unit(),
            _ => Unit::Number,
        }
    }

    pub fn condition(self) -> Option<Condition> {
        self.0.checked_sub(CONDITIONS).and_then(|number| Condition::from_number(u8::try_from(number).ok()?))
    }

    pub fn mechanism(self) -> Option<Mechanism> {
        self.0.checked_sub(MECHANISMS).and_then(|number| Mechanism::from_number(u8::try_from(number).ok()?))
    }

    /// Whether it is a line of the Margin Sheet.
    pub fn is_line(self) -> bool {
        (101..200).contains(&self.0)
    }

    /// The line of a part, as it stands in the Margin Sheet of an assembly: `engine.throat-wall`.
    pub fn of(self, part: &str) -> String {
        if part.is_empty() { self.id().into() } else { format!("{part}.{}", self.id()) }
    }
}

impl From<Condition> for Quantity {
    fn from(condition: Condition) -> Quantity {
        Quantity(CONDITIONS + u16::from(condition.number()))
    }
}

impl From<Mechanism> for Quantity {
    fn from(mechanism: Mechanism) -> Quantity {
        Quantity(MECHANISMS + u16::from(mechanism.number()))
    }
}

impl Hashed for Quantity {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.0));
    }
}
