//! The few numbers worth watching during a firing.

use std::fmt;

use helio_view::{Channel, View};

#[derive(Clone, Debug, PartialEq)]
pub struct Gauge {
    pub label: &'static str,
    /// The number as it is shown, without its unit.
    pub text: String,
    pub unit: &'static str,
    /// Positions along the dial, 0 to 1.
    pub fraction: f32,
    pub rated: Option<f32>,
    pub trouble: Option<Trouble>,
}

/// Label, number and unit, with any trouble in words.
impl fmt::Display for Gauge {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}  {} {}", self.label, self.text, self.unit)?;
        self.trouble.map_or(Ok(()), |t| write!(f, "  {}", t.word()))
    }
}

/// Said in words as well as color (game design, section 8: nothing by color alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Low,
    High,
}

impl Trouble {
    pub fn word(self) -> &'static str {
        match self {
            Trouble::Low => "LOW",
            Trouble::High => "HIGH",
        }
    }
}

pub const COUNT: usize = 4;
/// Oxygen to alcohol by mass in steady running, and where that dial ends.
const RATED_MIXTURE: f64 = 1.3;
const MIXTURE_SCALE: f64 = 2.0;
/// Below this alcohol flow a ratio means nothing, kg/s.
const LEAST_FLOW: f64 = 0.5;

pub fn gauges(view: &View) -> [Gauge; COUNT] {
    [dial(view, Channel::ChamberPressure, 1), dial(view, Channel::Thrust, 1), dial(view, Channel::PumpSpeed, 0), mixture(view)]
}

fn dial(view: &View, channel: Channel, decimals: usize) -> Gauge {
    let unit = channel.unit();
    let Some(r) = view.reading(channel) else {
        return Gauge { label: channel.label(), text: "\u{2013}".into(), unit: unit.shown(0.0).1, fraction: 0.0, rated: None, trouble: None };
    };
    let (value, symbol) = unit.shown(r.value);
    // No minus sign on a value that rounds to zero.
    let value = if value.abs() < 0.5 * 0.1f64.powi(decimals as i32) { 0.0 } else { value };
    let along = |v: f64| (v / r.full_scale).clamp(0.0, 1.0) as f32;
    let trouble = match r {
        _ if r.low.is_some_and(|l| r.value < l) => Some(Trouble::Low),
        _ if r.high.is_some_and(|h| r.value > h) => Some(Trouble::High),
        _ => None,
    };
    Gauge { label: channel.label(), text: format!("{value:.decimals$}"), unit: symbol, fraction: along(r.value), rated: r.rated.map(along), trouble }
}

fn mixture(view: &View) -> Gauge {
    let flow = |c| view.reading(c).map_or(0.0, |r| r.value);
    let alcohol = flow(Channel::AlcoholFlow);
    let ratio = (alcohol > LEAST_FLOW).then(|| flow(Channel::OxygenFlow) / alcohol);
    Gauge {
        label: "Mixture",
        text: ratio.map_or("\u{2013}".into(), |r| format!("{r:.2}")),
        unit: "O/F",
        fraction: (ratio.unwrap_or(0.0) / MIXTURE_SCALE).clamp(0.0, 1.0) as f32,
        rated: Some((RATED_MIXTURE / MIXTURE_SCALE) as f32),
        trouble: None,
    }
}
