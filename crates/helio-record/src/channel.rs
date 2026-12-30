//! Channels by their address, and what can stand on one.

use alloc::string::String;
use alloc::sync::Arc;
use core::fmt;

use helio_math::digest::Digest;
use helio_math::state::Hashed;

/// The address of a channel: one measured or commandable quantity of a vehicle or Site, such as `engine[3].chamber_pc`.
/// Consoles, Procedures and commands name it the same way (docs/tech/05, section 6). A copy costs nothing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChannelId(Arc<str>);

impl ChannelId {
    pub fn new(address: &str) -> ChannelId {
        ChannelId(address.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Hashed for ChannelId {
    fn walk(&self, d: &mut Digest) {
        d.text(&self.0);
    }
}

/// What a control is told, a plan holds, or a design chooses.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// In SI units, with angles in radians. Which quantity it is, the channel or the parameter says.
    Number(f64),
    /// One of several names, such as the state `open` of a vent or a metal.
    Name(String),
}

impl Value {
    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Number(number) => Some(*number),
            Value::Name(_) => None,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Value::Number(_) => None,
            Value::Name(name) => Some(name),
        }
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Value {
        Value::Number(number)
    }
}

impl From<&str> for Value {
    fn from(name: &str) -> Value {
        Value::Name(name.into())
    }
}

impl Hashed for Value {
    fn walk(&self, d: &mut Digest) {
        match self {
            Value::Number(number) => {
                d.word(1);
                d.number(*number);
            }
            Value::Name(name) => {
                d.word(2);
                d.text(name);
            }
        }
    }
}

/// The lower and the upper edge of what is likely.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Band {
    pub low: f64,
    pub high: f64,
}

impl Band {
    pub fn holds(self, value: f64) -> bool {
        self.low <= value && value <= self.high
    }
}

/// What somebody believes a number to be. An estimate is never the truth, also not its center.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Estimate {
    pub center: f64,
    /// Nothing if the number is counted and not believed (docs/design/articles/05, section 5.5).
    pub band: Option<Band>,
}
