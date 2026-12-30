//! The conditions that something was tested under (docs/design/record/06-heritage.md, section 6.6).

use helio_math::digest::Digest;
use helio_math::state::Hashed;

use crate::Unit;

/// Which way a condition asks more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Harsher {
    Higher,
    Lower,
    Neither,
}

/// How far a test under one condition speaks for another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// A length in the condition's own unit.
    Plain(f64),
    /// A length in its natural logarithm.
    Logarithm(f64),
    /// It is the same or it isn't.
    Matches,
}

macro_rules! conditions {
    ($($name:ident = ($number:literal, $id:literal, $unit:ident, $scale:ident$(($length:literal))?, $harsher:ident),)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum Condition {
            $($name = $number,)*
        }

        impl Condition {
            pub const ALL: &[Condition] = &[$(Condition::$name,)*];

            pub fn id(self) -> &'static str {
                match self { $(Condition::$name => $id,)* }
            }

            pub fn unit(self) -> Unit {
                match self { $(Condition::$name => Unit::$unit,)* }
            }

            pub fn scale(self) -> Scale {
                match self { $(Condition::$name => Scale::$scale$(($length))?,)* }
            }

            pub fn harsher(self) -> Harsher {
                match self { $(Condition::$name => Harsher::$harsher,)* }
            }
        }
    };
}

conditions! {
    LowestThrust = (1, "lowest-thrust", Fraction, Plain(0.15), Lower),
    HighestThrust = (2, "highest-thrust", Fraction, Plain(0.10), Higher),
    Mixture = (3, "mixture", Fraction, Plain(0.05), Neither),
    LongestRun = (4, "longest-run", Fraction, Plain(0.25), Higher),
    OxygenInlet = (5, "oxygen-inlet", Fraction, Plain(0.15), Lower),
    FuelInlet = (6, "fuel-inlet", Fraction, Plain(0.15), Lower),
    PayloadMass = (7, "payload-mass", Fraction, Plain(0.3), Higher),
    PeakAirPressure = (8, "peak-air-pressure", Fraction, Plain(0.15), Higher),
    PeakAcceleration = (9, "peak-acceleration", Fraction, Plain(0.15), Higher),
    WindAloft = (10, "wind-aloft", MeterPerSecond, Plain(15.0), Higher),
    SurfaceWind = (11, "surface-wind", MeterPerSecond, Plain(4.0), Higher),
    AirTemperature = (12, "air-temperature", Kelvin, Plain(12.0), Neither),
    PropellantTemperature = (13, "propellant-temperature", Kelvin, Plain(5.0), Neither),
    BurnTime = (14, "burn-time", Fraction, Plain(0.25), Higher),
    Starts = (15, "starts", Fraction, Plain(0.25), Higher),
    PeakHeating = (16, "peak-heating", Fraction, Plain(0.2), Higher),
    TotalHeat = (17, "total-heat", Fraction, Plain(0.2), Higher),
    TouchdownSpeed = (18, "touchdown-speed", Fraction, Plain(0.2), Higher),
    Age = (19, "age", Day, Logarithm(0.7), Higher),
    CrewAboard = (20, "crew-aboard", Number, Matches, Neither),
    Site = (21, "site", Name, Matches, Neither),
    LandingSite = (22, "landing-site", Name, Matches, Neither),
    NearestSun = (23, "nearest-sun", AstronomicalUnit, Logarithm(0.25), Lower),
    FarthestSun = (24, "farthest-sun", AstronomicalUnit, Logarithm(0.25), Higher),
    LowestLinkMargin = (25, "lowest-link-margin", Decibel, Plain(3.0), Lower),
    DoseSoFar = (26, "dose-so-far", Fraction, Plain(0.25), Higher),
}

impl Condition {
    pub fn from_number(number: u8) -> Option<Condition> {
        Condition::ALL.iter().copied().find(|condition| condition.number() == number)
    }

    pub fn from_id(id: &str) -> Option<Condition> {
        Condition::ALL.iter().copied().find(|condition| condition.id() == id)
    }

    pub fn number(self) -> u8 {
        self as u8
    }

    /// Whether a firing on a test stand has it. All that flies has the others and `site`.
    pub fn is_of_a_firing(self) -> bool {
        self <= Condition::FuelInlet || self == Condition::Site
    }
}

impl Hashed for Condition {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.number()));
    }
}
