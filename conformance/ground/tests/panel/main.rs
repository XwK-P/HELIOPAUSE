//! The first console panel (docs/tech/06, section 2, and docs/direction/30-interface.md).

mod controls;
mod gauges;
mod lettering;
mod places;
mod rebuilt;

use conformance_ground::Dice;
use conformance_ground::panel::{Gauge, Panel, Reading, Shown, Switch, View};

const SCREEN: [u32; 2] = [1920, 1080];
/// The four text sizes of IFC-07, and one between them.
const TEXTS: [f64; 5] = [0.75, 1.0, 1.25, 1.5, 2.0];
/// The sets of channels that `channels` knows. There are two, so that no panel passes that was drawn for one of them.
const SETS: [usize; 2] = [0, 1];

/// The gauges and switches of one set.
///
/// The first has one scale for each unit, one of them through zero and one with uneven ends. The second has two scales for one
/// unit, one that doesn't start at zero, and one whose last step is shorter than the others. A panel is found out if its focus
/// starts on the first control, which has a guard in the first set, or if it knows the guards by their place.
fn channels(set: usize) -> (Vec<Gauge>, Vec<Switch>) {
    let gauge = |address: &str, name, unit, scale| Gauge { address: address.into(), name, unit, scale };
    let switch = |address: &str, name, guarded| Switch { address: address.into(), name, guarded };
    if set == 0 {
        let gauges = vec![
            gauge("engine[1].chamber_pc", "Chamber pressure", "Pa", [0.0, 3.0e6]),
            gauge("engine[1].thrust", "Thrust", "N", [0.0, 120.0e3]),
            gauge("engine[1].pump_speed", "Pump speed", "rad/s", [0.0, 418.879_020_478_639_1]),
            gauge("tank[1].temperature", "Oxygen tank", "K", [73.15, 323.15]),
            gauge("tank[1].level", "Oxygen level", "", [0.0, 1.0]),
            gauge("stand.water_flow", "Water flow", "kg/s", [-10.0, 60.0]),
        ];
        let switches =
            [("engine[1].run", "Fire", true), ("stand.water", "Water valve", false), ("tank[1].vent", "Vent", true), ("stand.lights", "Lights", false)];
        (gauges, switches.map(|(address, name, guarded)| switch(address, name, guarded)).into())
    } else {
        let gauges = vec![
            gauge("engine[2].feed_pressure", "Feed pressure", "Pa", [0.0, 8.0e6]),
            gauge("tank[2].helium", "Helium bottle", "Pa", [0.0, 3.5e7]),
            gauge("engine[2].side_thrust", "Side thrust", "N", [-5.0e3, 20.0e3]),
            gauge("tank[2].temperature", "Fuel tank", "K", [223.15, 373.15]),
            gauge("stand.battery", "Battery", "", [0.2, 1.0]),
            gauge("engine[2].fuel_flow", "Fuel flow", "kg/s", [0.0, 12.5]),
        ];
        let switches =
            [("stand.fan", "Fan", false), ("engine[2].igniter", "Igniter", true), ("tank[2].drain", "Drain", true), ("stand.pump", "Fuel pump", false)];
        (gauges, switches.map(|(address, name, guarded)| switch(address, name, guarded)).into())
    }
}

/// Starts the program and opens a panel with one of the sets.
fn open(set: usize, text: f64) -> (Panel, Shown) {
    let (gauges, switches) = channels(set);
    Panel::open(SCREEN, text, gauges, switches)
}

/// Every set at every text size.
fn everywhere() -> impl Iterator<Item = (usize, f64)> {
    SETS.into_iter().flat_map(|set| TEXTS.map(|text| (set, text)))
}

/// A view that chance picks. A reading may be missing, past an end of its scale, or anywhere on it.
fn view(dice: &mut Dice, panel: &Panel) -> View {
    let reading = |g: &Gauge| {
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
    let readings = panel.gauges.iter().map(reading).collect();
    View { readings, on: panel.switches.iter().map(|_| dice.pick(2) == 1).collect() }
}
