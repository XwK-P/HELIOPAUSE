//! The first engine at full thrust: FIR-V7, the wall and its heat (PRP-M6), and the peroxide its turbine takes.

use conformance_register::report;
use conformance_stand_physics::engines::RATED;
use conformance_stand_physics::{BAR, Reply, SEA_LEVEL, ask, question};

/// The whole run of the supplied plan: 30 s with both supplied tanks.
fn firing() -> Reply {
    ask(&question("firing").with("duration", 30.0))
}

#[test]
fn the_engine_alone() {
    let engine = ask(&question("PRP-M2").with("outside_pressure", SEA_LEVEL));
    report("FIR-V7", "thrust of the nozzle, engine alone", engine.number("nozzle_thrust") / 1e3);
    let flow = engine.number("oxygen_flow") + engine.number("fuel_flow");
    report("FIR-V7", "flow of oxygen and alcohol, engine alone", flow);
    report("FIR-V7", "exit pressure", engine.number("exit_pressure") / SEA_LEVEL);
    let jet = ask(&question("PRP-M21"));
    report("FIR-V7", "speed of the jet at outside pressure", jet.number("expanded_speed"));
    let wall = ask(&question("PRP-M6"));
    report("FIR-V7", "hot side of the throat wall, engine alone", wall.number("wall_temperature"));
    report("PRP-V40", "heat into the throat wall", wall.number("heat_flux") / 1e6);
    report("PRP-V40", "heat flux at which the alcohol's film breaks", wall.number("burnout_flux") / 1e6);
    let cool = wall.number("cold_side_temperature") - wall.number("coolant_boiling");
    report("PRP-V40", "cold side of the throat wall over the boiling point of the alcohol", cool);
    let power = ask(&question("PRP-M5"));
    report("PRP-V41", "peroxide through the turbine at full thrust, by the balance of the pumps", power.number("turbine_flow"));
}

#[test]
fn the_same_on_the_stand() {
    let run = firing();
    report("FIR-V7", "thrust of the nozzle, whole run on the stand", run.number("nozzle_thrust") / 1e3);
    let flow = run.number("oxygen_flow") + run.number("fuel_flow");
    report("FIR-V7", "flow of oxygen and alcohol, whole run on the stand", flow);
    report("PRP-V40", "mixture ratio at steady burn, whole run on the stand", run.number("oxygen_flow") / run.number("fuel_flow"));
    let wall = run.trace("engine.throat_wall_temp");
    report("FIR-V7", "hot side of the throat wall, whole run on the stand", wall.at(20.0));
    let (cold, hot) = (wall.at(0.0), wall.at(20.0));
    report("PRP-V40", "throat wall has made 90% of its way, after the start command", wall.rises_to(cold + 0.9 * (hot - cold), 0.0));
}

/// The level of the peroxide shows what the turbine takes: evenly while it runs, and nothing before and after. A thousandth of
/// a second's flow tells the beginning and the end.
#[test]
fn the_turbine_drinks_from_start_to_cutoff() {
    let run = firing();
    let aboard = ask(&question("PRP-M4")).number("peroxide_mass");
    let level = run.trace("engine.peroxide_level");
    let flow = |from: f64, to: f64| aboard * (level.at(from) - level.at(to)) / (to - from);
    let steady = flow(5.0, 25.0);
    report("PRP-V41", "peroxide through the turbine at full thrust, whole run on the stand", steady);
    report("PRP-V41", "peroxide that the whole run on the stand takes", aboard * (level.at(0.0) - level.at(35.0)));
    report("PRP-V41", "the peroxide begins to flow, after the start command", level.falls_to(level.at(0.0) - 0.001 * steady / aboard, 0.0));
    let end = level.at(35.0) + 0.001 * steady / aboard;
    report("PRP-V41", "the peroxide stops, after the cutoff command", level.falls_to(end, 5.0) - 30.0);
}

/// Two engines whose heat was measured or published: the throat of the RS-25 at a wall of 850 K, and all the heat that the
/// RL10A-3-3A gives its hydrogen, with the walls at 650 K.
#[test]
fn heat_as_in_two_hydrogen_engines() {
    let rs25 = RATED.iter().find(|engine| engine.name == "RS-25").expect("the engine is in the table");
    let asked = rs25.ask("PRP-M6").with("contraction_ratio", 2.96).with("characteristic_length", 0.9).with("wall_temperature", 850.0);
    report("PRP-V7", "heat into the throat wall of the RS-25", ask(&asked).number("heat_flux") / 1e6);
    let asked = question("PRP-M6").with("propellants", "lox-lh2").with("cycle", "expander").with("build", "conventional");
    let asked = asked.with("mixture_ratio", 5.0).with("chamber_pressure", 32.75 * BAR).with("area_ratio", 61.0).with("film_cooling", 0.0);
    let asked = asked.with("thrust_vacuum", 73.4e3).with("contraction_ratio", 4.0).with("characteristic_length", 1.0);
    let heat = ask(&asked.with("wall_temperature", 650.0)).number("heat_per_coolant");
    report("PRP-V7", "heat that the hydrogen of the RL10A-3-3A takes up", heat / 1e6);
}
