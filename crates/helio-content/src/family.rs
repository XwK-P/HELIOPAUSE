//! Family files (docs/tech/06, section 7.1).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_record::{ChannelId, DefinitionHash, Value};
use helio_shape::article::ShapeDef;
use helio_units::{Expression, Step};

use crate::geometry::Design;
use crate::{Attach, Block, Chosen, Content, Detail, Shape};

/// How far something has come in the real world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    #[default]
    Flown,
    GroundTested,
    Studied,
    Speculative,
}

/// A kind of part, such as the liquid engine. Lists stand in the order of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    /// Such as `family.engine/1`.
    pub schema: String,
    pub id: String,
    pub status: Status,
    /// Who speaks for its channels on the loop.
    pub position: Option<String>,
    pub parameters: Vec<Parameter>,
    pub constants: Vec<Constant>,
    pub shape: Vec<Shape>,
    pub attach: Vec<Attach>,
    pub detail: Detail,
    pub channels: Vec<Channel>,
    /// The rows of its bank on the Console, by the names of channels.
    pub rows: Vec<Vec<String>>,
    pub work: Vec<WorkTable>,
    pub loads: Vec<LoadOf>,
    /// Each with a status of its own. A Study opens it.
    pub technologies: Vec<(String, Status)>,
    /// The file as it stands, to the letter.
    pub text: Arc<str>,
    pub hash: DefinitionHash,
}

/// What a designer chooses.
#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub offers: Offered,
    /// The subsystems that lose their Heritage when it changes. Nothing for all of them.
    pub touches: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Offered {
    Range(Range),
    OneOf {
        names: Vec<String>,
        default: String,
    },
    /// It depends on another choice, and has a line for every name of that.
    By {
        choice: String,
        lines: Vec<(String, Offered)>,
    },
}

/// Whole numbers of steps, counted from zero.
#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub step: Step,
    pub min: i64,
    pub max: i64,
    /// Nothing for `auto`: the simulation sizes it.
    pub default: Option<i64>,
}

/// A number that depends on a choice, for the expressions.
#[derive(Clone, Debug, PartialEq)]
pub struct Constant {
    pub name: String,
    pub by: String,
    pub lines: Vec<(String, f64)>,
}

/// One measured or commandable quantity.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub name: String,
    /// It is always on a fresh Console.
    pub critical: bool,
    /// Where it works: `live`, `coast`, `campaign`.
    pub regimes: Vec<String>,
    pub kind: ChannelKind,
    /// Only designs for which this holds have it.
    pub only_if: Option<Expression>,
    pub position: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelKind {
    Measured {
        instrument: Instrument,
        /// The end of the gauge. Nothing for a contact.
        full_scale: Option<Expression>,
        sensors: Option<Sensors>,
        needs_power: bool,
        /// Another unit on the screen than its kind has, such as `kPa`.
        shown_in: Option<String>,
    },
    /// An act under a guard, such as the start.
    Guarded {
        axis: Option<String>,
    },
    Switch {
        states: Vec<String>,
        default: String,
        axis: Option<String>,
    },
    Setting {
        min: Expression,
        max: Expression,
        step: Step,
        default: Option<Expression>,
        axis: Option<String>,
    },
    /// From -1 to 1, and 0 when nobody holds it.
    Stick {
        axis: Option<String>,
    },
}

/// How many may be fitted. The number chosen is a value of the block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sensors {
    pub min: u8,
    pub max: u8,
    pub default: u8,
}

macro_rules! instruments {
    ($($name:ident = ($id:literal, $quantity:literal, $shown:literal),)*) => {
        /// The kinds of measured channel. Each has one dimension and one unit on the screen, frozen with its name.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Instrument {
            $($name,)*
        }

        impl Instrument {
            pub const ALL: &[Instrument] = &[$(Instrument::$name,)*];

            /// As the file writes it, without `measure.` before it.
            pub fn id(self) -> &'static str {
                match self { $(Instrument::$name => $id,)* }
            }

            /// The name of its dimension in `helio-units`, or nothing for a contact.
            pub fn dimension(self) -> &'static str {
                match self { $(Instrument::$name => $quantity,)* }
            }

            /// The unit on the screen. A length and a speed have a second one for small values.
            pub fn shown_in(self) -> &'static str {
                match self { $(Instrument::$name => $shown,)* }
            }
        }
    };
}

instruments! {
    Pressure = ("pressure", "pressure", "bar"),
    Temperature = ("temperature", "temperature", "K"),
    Flow = ("flow", "flow", "kg/s"),
    Rotation = ("rotation", "turn", "rpm"),
    Vibration = ("vibration", "acceleration", "g"),
    Force = ("force", "force", "kN"),
    Level = ("level", "number", "%"),
    Position = ("position", "number", "%"),
    Strain = ("strain", "number", "millionths"),
    Height = ("height", "length", "km"),
    Speed = ("speed", "speed", "km/s"),
    Load = ("load", "acceleration", "g"),
    Angle = ("angle", "angle", "°"),
    Turn = ("turn", "turn", "°/s"),
    Voltage = ("voltage", "voltage", "V"),
    Power = ("power", "power", "W"),
    Signal = ("signal", "power", "dBm"),
    Dose = ("dose", "dose", "krad"),
    DoseRate = ("dose-rate", "dose", "mGy/h"),
    Field = ("field", "field", "nT"),
    CountRate = ("count-rate", "frequency", "per second"),
    State = ("state", "", ""),
}

/// `[work.build]` and the like: hours of one person's labor, entry by entry.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkTable {
    /// Such as `build`, `mount`, `firing`, `turnaround`, `teardown` or `overhaul`.
    pub name: String,
    pub entries: Vec<(String, Expression)>,
}

/// What hangs on the electric line of the part's stage.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadOf {
    pub name: String,
    pub power: Expression,
    pub priority: u8,
}

impl Family {
    pub fn parameter(&self, name: &str) -> Option<&Parameter> {
        self.parameters.iter().find(|parameter| parameter.name == name)
    }

    pub fn channel(&self, name: &str) -> Option<&Channel> {
        self.channels.iter().find(|channel| channel.name == name)
    }

    /// The range or the names that a parameter has beside the other values.
    pub fn offers(&self, name: &str, values: &BTreeMap<String, Chosen>) -> Option<&Offered> {
        let mut offers = &self.parameter(name)?.offers;
        while let Offered::By { choice, lines } = offers {
            let Some(Chosen::Name(chosen)) = values.get(choice) else { return None };
            offers = &lines.iter().find(|(line, _)| line == chosen)?.1;
        }
        Some(offers)
    }

    /// These values, and the default for each that nobody has set. One that the simulation sizes stays away.
    pub fn filled(&self, set: &BTreeMap<String, Chosen>) -> BTreeMap<String, Chosen> {
        let mut values = set.clone();
        // One that hangs on a choice comes after it, in the worst case the last after all others.
        for _ in &self.parameters {
            for Parameter { name, .. } in self.parameters.iter().filter(|parameter| !set.contains_key(&parameter.name)) {
                let chosen = match self.offers(name, &values) {
                    Some(Offered::Range(range)) => range.default.map(Chosen::Steps),
                    Some(Offered::OneOf { default, .. }) => Some(Chosen::Name(default.clone())),
                    _ => None,
                };
                values.extend(chosen.map(|chosen| (name.clone(), chosen)));
            }
        }
        values
    }

    /// A value in SI units, or the name that was chosen.
    pub fn value(&self, name: &str, values: &BTreeMap<String, Chosen>) -> Option<Value> {
        match (self.offers(name, values)?, values.get(name)?) {
            (Offered::Range(range), Chosen::Steps(count)) => Some(Value::Number(range.step.si(*count))),
            (Offered::OneOf { .. }, Chosen::Name(chosen)) => Some(Value::Name(chosen.clone())),
            _ => None,
        }
    }

    /// The channels that a design has: those whose `if` holds, and of the measured ones those that can have a sensor.
    pub fn channels_of(&self, block: &Block) -> Vec<&Channel> {
        let design = Design { family: self, block };
        let can_read = |channel: &Channel| !matches!(&channel.kind, ChannelKind::Measured { sensors: Some(sensors), .. } if sensors.max == 0);
        self.channels.iter().filter(|channel| can_read(channel) && design.has(channel.only_if.as_ref()) == Ok(true)).collect()
    }

    /// The two ends of a gauge or of a setting, for a design. SI. Nothing for a channel that has none, and nothing if the end follows from a
    /// calculated figure, such as the pump speed: only `helio-design` knows those.
    pub fn scale(&self, block: &Block, channel: &str) -> Option<[f64; 2]> {
        let design = Design { family: self, block };
        let number = |expression: &Expression| design.number(expression).ok();
        match &self.channel(channel)?.kind {
            ChannelKind::Measured { full_scale, .. } => Some([0.0, number(full_scale.as_ref()?)?]),
            ChannelKind::Setting { min, max, .. } => Some([number(min)?, number(max)?]),
            ChannelKind::Stick { .. } => Some([-1.0, 1.0]),
            ChannelKind::Guarded { .. } | ChannelKind::Switch { .. } => None,
        }
    }

    /// Where a setting starts in a design, on a whole step. SI. Nothing for other channels, and for one that begins where the thing that stands
    /// there says.
    pub fn starts(&self, block: &Block, channel: &str) -> Option<f64> {
        let ChannelKind::Setting { default, step, .. } = &self.channel(channel)?.kind else { return None };
        let starts = Design { family: self, block }.number(default.as_ref()?).ok()?;
        Some(step.si(step.nearest(starts)))
    }

    /// Its shape with every expression worked out, for `helio-shape`. `figures` are those of `helio-design`, by their ids.
    ///
    /// # Errors
    /// A sentence that names what has no value.
    pub fn shape_of(&self, block: &Block, figures: &BTreeMap<String, f64>, content: &Content) -> Result<ShapeDef, String> {
        Design { family: self, block }.shape(figures, content)
    }

    /// The address of a channel of a part with this name in the assembly.
    pub fn address(part: &str, channel: &str) -> ChannelId {
        ChannelId::new(&alloc::format!("{part}.{channel}"))
    }
}
