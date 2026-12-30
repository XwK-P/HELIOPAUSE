//! What goes wrong in an engine by PRP-M7: a late flame, a missing starter, a pump without liquid, a warm pump.

use conformance_register::{largest, report};
use conformance_stand_physics::{BAR, Reply, ask, question};

const RATED_PRESSURE: f64 = 16.0 * BAR;

/// Propellant that gathers in a dark chamber burns at once when the igniter lights.
#[test]
fn a_late_flame_hits_hard() {
    let lit = |delay: f64| ask(&question("PRP-M7").with("duration", 5.0).with("igniter_delay", delay));
    for (delay, name) in [(0.05, "0.05"), (0.07, "0.07"), (0.08, "0.08"), (0.10, "0.10"), (0.12, "0.12")] {
        let run = lit(delay);
        report("PRP-V47", &format!("highest pressure with a flame {name} s late, over the rated one"), run.number("ignition_spike"));
    }
    report("PRP-V47", "propellant gathered in 0.08 s", lit(0.08).number("unburned_mass"));
    report("PRP-V47", "propellant gathered in 0.9 s", lit(0.9).number("unburned_mass"));
    report("PRP-V47", "propellant gathered with the flame there first", lit(-0.2).number("unburned_mass"));
    let (early, late) = (lit(-0.2), lit(0.12));
    report("PRP-V47", "highest pressure of the whole run with a flame 0.12 s late", late.number("highest_pressure_share"));
    report("PRP-V47", "highest pressure of the whole run with the flame there first", early.number("highest_pressure_share"));
}

/// A chamber that isn't lit within a second shuts down, with the shorter times of the valves.
#[test]
fn a_dark_chamber_shuts_down() {
    let run = ask(&question("PRP-M7").with("duration", 8.0).with("igniter_delay", 1.5));
    let highest = largest(run.trace("chamber_pc").values().map(|value| value.abs()));
    report("PRP-V47", "highest pressure of a chamber that never lights", highest);
    for (valve, name) in [("oxygen_valve", "oxygen valve"), ("fuel_valve", "alcohol valve"), ("turbine_valve", "turbine valve")] {
        report("PRP-V47", &format!("{name} 3 s after the start command, never lit"), run.trace(valve).at(3.0));
    }
}

/// Without a starter only the pressure of the tanks can set the shaft turning. The rated inlets stand 1 bar above the lowest.
#[test]
fn tank_pressure_starts_it_only_when_it_is_high() {
    let run = |above: f64| {
        let inlet = 2.57 * BAR + above * RATED_PRESSURE;
        let asked = question("PRP-M7").with("starter", "no").with("duration", 14.0);
        ask(&asked.with("oxygen_inlet", inlet).with("fuel_inlet", inlet)).number("settled_pressure_share")
    };
    report("PRP-V47", "flow without a starter", run(0.0));
    report("PRP-V47", "flow without a starter, inlets 1.5% of the chamber pressure higher", run(0.015));
    report("PRP-V47", "flow without a starter, inlets 3% of the chamber pressure higher", run(0.03));
}

/// The table of the free peroxide turbine. A pump loses its liquid 10 s after the start command.
#[test]
fn a_dry_pump_lets_the_shaft_race() {
    let rated = ask(&question("PRP-M8")).number("pump_speed");
    let lost = |pump: &str, duration: f64| question("PRP-M7").with("lost_pumps", pump).with("lost_at", 10.0).with("duration", duration).with("step", 0.001);
    let highest = |run: &Reply| largest(run.trace("pump_speed").between(10.0, 14.0).values()) / rated;
    for (pump, name) in [("oxygen", "oxygen"), ("fuel", "alcohol"), ("both", "both")] {
        let run = ask(&lost(pump, 14.0));
        report("PRP-V47", &format!("time to 1.2 times rated speed without {name}"), run.number("time_to_overspeed"));
        report("PRP-V47", &format!("pressure in the chamber a hundredth of a second after losing {name}"), run.trace("chamber_pc").at(10.01));
        for (schedule, valve) in [("short", "0.25 s"), ("long", "1.2 s")] {
            let stopped = ask(&lost(pump, 10.0).with("shutdown_schedule", schedule));
            report("PRP-V47", &format!("highest speed without {name}, turbine valve shut in {valve} from then on"), highest(&stopped));
        }
    }
    // Without a load the shaft's equation has a solution in closed form.
    let free = 0.35 / 0.02 * (1.0f64 / (1.02 - 0.02 * 1.2)).ln();
    let run = ask(&lost("both", 14.0));
    report("PRP-V35", "time to 1.2 times rated speed without a load over the closed form", run.number("time_to_overspeed") / free);
}

#[test]
fn a_warm_pump_needs_a_minute() {
    let run = ask(&question("PRP-M7").with("duration", 5.0).with("pump_temp", 285.0).with("outside_temp", 285.0));
    report("PRP-V47", "time to cool the pump from 285 K", run.number("chilldown_time"));
    report("PRP-V47", "oxygen to cool the pump from 285 K", run.number("chilldown_oxygen"));
    let cold = ask(&question("PRP-M7").with("duration", 5.0).with("pump_temp", 110.0));
    report("PRP-V47", "time to cool a pump that is cold already", cold.number("chilldown_time"));
}
