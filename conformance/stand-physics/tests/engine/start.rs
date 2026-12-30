//! Start, shutdown and what the engine does in between (PRP-M7): the engine alone with rated pressure at its inlets, and the
//! same on the stand with both supplied tanks.

use conformance_register::{largest, report};
use conformance_stand_physics::engines::{Engine, RATED, REDSTONE};
use conformance_stand_physics::table::Table;
use conformance_stand_physics::{BAR, Reply, ask, question};
use helio_record::Question;

const RATED_PRESSURE: f64 = 16.0 * BAR;

fn engine_alone(duration: f64) -> Reply {
    ask(&question("PRP-M7").with("duration", duration))
}

fn named(name: &str) -> &'static Engine {
    RATED.iter().find(|engine| engine.name == name).expect("the engine is in the table")
}

/// One engine for each line of the table of start sequences.
fn cycles() -> [(&'static str, Question); 5] {
    [
        ("peroxide turbine", question("PRP-M7")),
        ("expander", named("RL10A-3-3A").ask("PRP-M7")),
        ("oxygen-rich staged", named("RD-180").ask("PRP-M7")),
        ("fuel-rich staged", named("RS-25").ask("PRP-M7")),
        ("full flow", named("Raptor 2").ask("PRP-M7")),
    ]
}

#[test]
fn small_steps_change_nothing() {
    for (cycle, engine) in cycles() {
        let run = |step: f64| ask(&engine.clone().with("duration", 12.0).with("step", step)).number("pressure_impulse");
        report("PRP-V8", &format!("impulse of 12 s with steps of 10 ms over that with 1 ms, {cycle}"), run(0.01) / run(0.001));
    }
    let run = |step: f64| ask(&question("PRP-M7").with("duration", 30.0).with("step", step));
    let (coarse, fine) = (run(0.01), run(0.001));
    report("FIR-V2", "impulse of the pressure with steps of 10 ms", coarse.number("pressure_impulse"));
    report("FIR-V2", "impulse of the pressure with steps of 1 ms", fine.number("pressure_impulse"));
    report("FIR-V2", "time to 90% with steps of 10 ms", coarse.number("time_to_90"));
    report("FIR-V2", "time to 90% with steps of 1 ms", fine.number("time_to_90"));
}

/// The table of start sequences counts from the first thrust, which comes 0.3 s after the command.
#[test]
fn every_cycle_has_its_own_start_and_stop() {
    for (cycle, engine) in cycles() {
        let run = ask(&engine.with("duration", 12.0));
        report("PRP-V42", &format!("time from the first thrust to 90%, {cycle}"), run.number("time_to_90") - 0.3);
        report("PRP-V42", &format!("impulse of the pressure after cutoff, {cycle}"), run.number("shutdown_impulse"));
    }
    let gas_generator = ask(&named("F-1").ask("PRP-M7").with("duration", 12.0));
    report("PRP-V42", "time from the first thrust to 90%, gas generator", gas_generator.number("time_to_90") - 0.3);
    report("PRP-V42", "impulse of the pressure after cutoff, gas generator", gas_generator.number("shutdown_impulse"));
}

/// The Redstone's engine after a flight, and when it was cut off as it left its pad.
#[test]
fn stops_as_the_redstone_did() {
    let stop = |schedule: &str| ask(&REDSTONE.ask("PRP-M7").with("duration", 20.0).with("shutdown_schedule", schedule));
    let (long, short) = (stop("long"), stop("short"));
    report("PRP-V31", "impulse of the Redstone A-7 after cutoff, longer schedule", long.number("shutdown_impulse"));
    report("PRP-V31", "pressure of the Redstone A-7 gone after a cutoff on its pad, shorter schedule", short.number("time_to_gone"));
    report("PRP-V31", "pressure of the Redstone A-7 gone after a cutoff on its pad, longer schedule", long.number("time_to_gone"));
}

#[test]
fn starts_and_stops_on_time() {
    let run = engine_alone(30.0);
    report("FIR-V8", "start command to 90% of the pressure, engine alone", run.number("time_to_90"));
    report("FIR-V8", "cutoff command to half the pressure, engine alone", run.number("time_to_half"));
    report("FIR-V8", "cutoff command to 10% of the pressure, engine alone", run.number("time_to_10"));
    let pressure = run.trace("chamber_pc");
    report("PRP-V42", "first pressure in the chamber after the start command", pressure.rises_to(0.0005 * RATED_PRESSURE, 0.0));
    report("PRP-V42", "highest pressure of a start over the rated one", run.number("highest_pressure_share"));
    report("PRP-V42", "highest pressure after the start command", pressure.time_of_highest());
    let settled = pressure.between(2.0, 29.9);
    let swing = largest(settled.values().map(|value| (value / RATED_PRESSURE - 1.0).abs()));
    report("PRP-V42", "farthest from the rated pressure between 2 s and the cutoff", 100.0 * swing);
    report("PRP-V42", "last flow after the cutoff command", pressure.falls_to(0.0005 * RATED_PRESSURE, 30.0) - 30.0);
}

#[test]
fn starts_and_stops_on_time_on_the_stand() {
    let run = ask(&question("firing").with("duration", 30.0));
    report("FIR-V8", "start command to 90% of the pressure, whole run on the stand", run.number("time_to_90"));
    report("FIR-V8", "cutoff command to half the pressure, whole run on the stand", run.number("time_to_half"));
    report("FIR-V8", "cutoff command to 10% of the pressure, whole run on the stand", run.number("time_to_10"));
    report("FIR-V8", "impulse of the thrust after the cutoff command, in seconds of full thrust", run.number("thrust_impulse_after_cutoff"));
}

/// A cutoff in the first 2 s of thrust, which begins 0.3 s after the command, uses the shorter schedule.
#[test]
fn an_early_cutoff_is_a_quick_one() {
    for (duration, name) in [(1.5, "1.2 s"), (2.2, "1.9 s"), (2.4, "2.1 s")] {
        let quantity = format!("pressure gone after a cutoff {name} into the thrust");
        report("PRP-V42", &quantity, engine_alone(duration).number("time_to_gone"));
    }
}

/// Asked for less or more than its rated pressure from the start, the engine settles there. Another engine settles at its own.
#[test]
fn settles_at_what_it_is_asked_for() {
    for (throttle, name) in [(0.7, "0.7"), (1.07, "1.07")] {
        let run = ask(&question("PRP-M7").with("duration", 12.0).with("throttle", throttle));
        report("PRP-V42", &format!("pressure at the end of 12 s, asked for {name}"), run.number("settled_pressure_share"));
    }
    let run = ask(&named("RS-25").ask("PRP-M7").with("duration", 12.0));
    report("PRP-V42", "pressure in the RS-25 11 s after the start command", run.trace("chamber_pc").at(11.0) / BAR);
    let run = engine_alone(30.0);
    let trace = run.trace("pump_speed");
    let speed = ask(&question("PRP-M8")).number("pump_speed");
    let highest = trace.at(trace.time_of_highest()) / speed;
    report("PRP-V42", "highest speed of the shaft over the highest of its trace", run.number("highest_speed_ratio") / highest);
}

/// A run of another length stops in the same way. The tanks are fuller then, which moves these by less than the limit.
#[test]
fn a_shorter_run_stops_alike() {
    let run = |duration: f64| ask(&question("firing").with("duration", duration));
    let (short, long) = (run(20.0), run(30.0));
    let half = |run: &Reply, cutoff: f64| run.trace("engine.chamber_pc").falls_to(0.5 * RATED_PRESSURE, 5.0) - cutoff;
    report("PRP-V42", "after a cutoff at 20 s over one at 30 s, to half the pressure", half(&short, 20.0) / half(&long, 30.0));
    for (name, quantity) in [("time_to_10", "to 10% of it"), ("thrust_impulse_after_cutoff", "impulse")] {
        report("PRP-V42", &format!("after a cutoff at 20 s over one at 30 s, {quantity}"), short.number(name) / long.number(name));
    }
}

/// The file of 412 moments. A moment counts as met if the run passes through its value within 0.02 s of it, or 0.05 s on the
/// stand, where the tanks don't give exactly the rated pressure.
#[test]
fn follows_the_file_moment_by_moment() {
    let file = Table::of_the_first_firing();
    let alone = engine_alone(30.0);
    let stand = ask(&question("firing").with("duration", 30.0));
    let worst = |run: &Reply, name: &str, column: &str, unit: f64, slip: f64| {
        let trace = run.trace(name);
        let moments = file.rows.iter().map(|row| (file.number(row, "t_s"), file.number(row, column) * unit));
        // not a limit: the first and the last moments have no room around them
        let inner = moments.filter(|&(time, _)| time >= slip && time <= 33.4);
        largest(inner.map(|(time, value)| trace.misses(value, time - slip, time + slip)))
    };
    let shaft = ask(&question("PRP-M8")).number("pump_speed");
    report("PRP-V43", "chamber pressure, engine alone, worst moment", 100.0 * worst(&alone, "chamber_pc", "pc_bar", BAR, 0.02) / RATED_PRESSURE);
    report("PRP-V43", "speed of the shaft, engine alone, worst moment", 100.0 * worst(&alone, "pump_speed", "shaft_speed", shaft, 0.02) / shaft);
    report("PRP-V43", "opening of the oxygen valve, engine alone, worst moment", 100.0 * worst(&alone, "oxygen_valve", "valve_oxygen", 1.0, 0.02));
    report("PRP-V43", "opening of the alcohol valve, engine alone, worst moment", 100.0 * worst(&alone, "fuel_valve", "valve_alcohol", 1.0, 0.02));
    report("PRP-V43", "opening of the turbine valve, engine alone, worst moment", 100.0 * worst(&alone, "turbine_valve", "valve_turbine", 1.0, 0.02));
    report("PRP-V43", "chamber pressure on the stand, worst moment", 100.0 * worst(&stand, "engine.chamber_pc", "pc_bar", BAR, 0.05) / RATED_PRESSURE);
    report("PRP-V43", "flow of oxygen on the stand, worst moment", worst(&stand, "engine.oxygen_flow", "flow_oxygen_kg_s", 1.0, 0.05));
    report("PRP-V43", "flow of alcohol on the stand, worst moment", worst(&stand, "engine.fuel_flow", "flow_alcohol_kg_s", 1.0, 0.05));
    report("PRP-V43", "thrust on the stand, worst moment", worst(&stand, "stand.thrust", "thrust_kN", 1e3, 0.05) / 1e3);
    report("PRP-V43", "throat wall on the stand, worst moment", worst(&stand, "engine.throat_wall_temp", "throat_wall_K", 1.0, 0.05));
}

/// Where the flow leaves the nozzle at the moments of the page's table, by PRP-M3: chamber pressure, mixture ratio, and what
/// the row is called.
#[test]
fn the_jet_is_narrower_while_the_pressure_is_low() {
    #[rustfmt::skip]
    let moments = [
        (0.05, 0.81, "at 5% on the way up"), (0.28, 1.13, "at 28% on the way up"), (0.40, 1.18, "at 40% on the way up"), (1.0, 1.30, "at full pressure"),
        (0.31, 1.23, "at 31% on the way down"), (0.17, 1.22, "at 17% on the way down"), (0.10, 1.19, "at 10% on the way down"),
    ];
    for (pressure, mixture, name) in moments {
        let nozzle = ask(&question("PRP-M3").with("throttle", pressure).with("mixture_ratio", mixture));
        report("PRP-V43", &format!("radius of the jet at the nozzle {name}"), nozzle.number("separated_diameter") / 2.0);
    }
}

/// The turbine valve held at 1.1, the farthest it opens: where the run settles against the root of the equations at rest.
#[test]
fn settles_where_the_equations_do() {
    let run = ask(&question("PRP-M7").with("duration", 14.0).with("turbine_valve", 1.1));
    let flow = |energy: f64| {
        let a = 1.6 - 1.0 + 0.03 + 0.25 * 1.6;
        ((1.0 + 4.0 * a * (1.25 * 1.6 * energy + 0.03)).sqrt() - 1.0) / (2.0 * a)
    };
    let power = |energy: f64| {
        let (m, z) = (flow(energy), flow(energy) / energy.sqrt());
        1.02 * 1.1 * m - m * (1.25 * energy - 0.25 * m * m) / (2.0 * z - z * z) - 0.02 * energy
    };
    let (mut low, mut high) = (0.8, 2.0);
    for _ in 0..60 {
        let energy = f64::midpoint(low, high);
        // not a limit: halves the stretch that holds the root
        (low, high) = if power(energy) > 0.0 { (energy, high) } else { (low, energy) };
    }
    report("PRP-V35", "pressure with the turbine valve at 1.1", run.number("settled_pressure_share"));
    report("PRP-V35", "pressure with the turbine valve at 1.1 over the root of the equations", run.number("settled_pressure_share") / flow(low));
}

/// Nothing flows, pushes or shows a pressure before the first valve opens and after the last one has shut.
#[test]
fn a_shut_engine_is_still() {
    let stand = ask(&question("firing").with("duration", 30.0));
    let still = [(0.0, "before the start"), (34.0, "after the last valve has shut")];
    for (time, name) in still {
        let at = |channel: &str| stand.trace(channel).at(time).abs();
        report("PRP-V42", &format!("flow of oxygen {name}"), at("engine.oxygen_flow"));
        report("PRP-V42", &format!("flow of alcohol {name}"), at("engine.fuel_flow"));
        report("PRP-V42", &format!("chamber pressure {name}"), at("engine.chamber_pc"));
        report("PRP-V42", &format!("thrust {name}"), at("stand.thrust"));
    }
    report("FIR-V15", "light of the exhaust before the start", stand.trace("light").at(0.0).abs());
}
