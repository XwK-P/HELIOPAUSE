//! The first console panel (docs/tech/06, section 2, and docs/direction/30-interface.md).

mod controls;
mod gauges;
mod lettering;
mod places;
mod rebuilt;

use conformance_ground::Dice;
use conformance_ground::panel::{Gauge, Reading, Switch, View};

const SCREEN: [u32; 2] = [1920, 1080];
/// The text sizes of IFC-07.
const TEXTS: [f64; 4] = [0.75, 1.0, 1.5, 2.0];

/// Gauges with one scale for each unit, one of them through zero and one with uneven ends.
fn gauges() -> Vec<Gauge> {
    let gauge = |address: &str, name, unit, scale| Gauge { address: address.into(), name, unit, scale };
    vec![
        gauge("engine[1].chamber_pc", "Chamber pressure", "Pa", [0.0, 3.0e6]),
        gauge("engine[1].thrust", "Thrust", "N", [0.0, 120.0e3]),
        gauge("engine[1].pump_speed", "Pump speed", "rad/s", [0.0, 418.879_020_478_639_1]),
        gauge("tank[1].temperature", "Oxygen tank", "K", [73.15, 323.15]),
        gauge("tank[1].level", "Oxygen level", "", [0.0, 1.0]),
        gauge("stand.water_flow", "Water flow", "kg/s", [-10.0, 60.0]),
    ]
}

/// Two switches with a guard and two without. The first has one, so that a panel is found out if its focus starts on the first
/// control.
fn switches() -> Vec<Switch> {
    let switch = |address: &str, name, guarded| Switch { address: address.into(), name, guarded };
    vec![
        switch("engine[1].run", "Fire", true),
        switch("stand.water", "Water valve", false),
        switch("tank[1].vent", "Vent", true),
        switch("stand.lights", "Lights", false),
    ]
}

/// A view that chance picks. A reading may be missing, past an end of its scale, or anywhere on it.
fn view(dice: &mut Dice) -> View {
    let reading = |g: &Gauge, dice: &mut Dice| {
        let [low, high] = g.scale;
        let long = high - low;
        let value = match dice.pick(8) {
            0 => None,
            1 => Some(high + long * dice.between(0.001, 3.0)),
            2 => Some(low - long * dice.between(0.001, 3.0)),
            _ => Some(dice.between(low, high)),
        };
        let plan = dice.between(low + 0.2 * long, high - 0.2 * long);
        let band = [plan - long * dice.between(0.02, 0.2), plan + long * dice.between(0.02, 0.2)];
        Reading { value, plan, band }
    };
    View { readings: gauges().iter().map(|g| reading(g, dice)).collect(), on: switches().iter().map(|_| dice.pick(2) == 1).collect() }
}
