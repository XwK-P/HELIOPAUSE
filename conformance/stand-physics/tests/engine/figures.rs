//! What document 02 works out for its example and for the first engine: the parts of the impulse, the inlets of the pumps, the
//! cooling jacket, chug, tones and wear.

use conformance_register::{largest, report};
use conformance_stand_physics::engines::Engine;
use conformance_stand_physics::{BAR, G0, SEA_LEVEL, ask, off, question};

const RPM: f64 = std::f64::consts::PI / 30.0;

/// The worked example of PRP-M2, M9 and M10: methane, a gas generator, 1 MN in vacuum.
const EXAMPLE: Engine = Engine {
    name: "worked example",
    propellants: "lox-lch4",
    cycle: "gas-generator",
    build: "conventional",
    mixture_ratio: 3.3,
    pressure: 100.0,
    area_ratio: 20.0,
    thrust: 1e6,
    film: 0.1,
    at_sea_level: true,
};

#[test]
fn the_parts_of_the_impulse() {
    let engine = ask(&EXAMPLE.ask("PRP-M2").with("outside_pressure", SEA_LEVEL));
    let row = |quantity: &str, value: f64| report("PRP-V44", &format!("worked example, {quantity}"), value);
    row("specific impulse in vacuum", engine.number("specific_impulse_vacuum"));
    row("specific impulse at sea level", engine.number("specific_impulse"));
    row("thrust at sea level", engine.number("thrust") / 1e3);
    row("flow", engine.number("total_flow"));
    row("throat diameter", engine.number("throat_diameter"));
    row("exit diameter", engine.number("exit_diameter"));
    row("mixture ratio in the core", engine.number("mixture_ratio_core"));
    row("mixture ratio at the wall", engine.number("mixture_ratio_wall"));
    row("share of the flow in the layer at the wall", engine.number("wall_layer_share"));
    row("combustion efficiency", engine.number("combustion_efficiency"));
    row("efficiency of the kinetics", engine.number("kinetic_efficiency"));
    row("efficiency of the boundary layer", engine.number("boundary_layer_efficiency"));
    row("efficiency of the divergence", engine.number("divergence_efficiency"));
    // The pressures are the defaults of PRP-M5 for an engine that is only a list of numbers.
    let pumps = EXAMPLE.ask("PRP-M5").with("oxygen_pump_pressure", 145.25 * BAR).with("fuel_pump_pressure", 165.25 * BAR);
    let turbine = ask(&pumps);
    row("share of the flow through the turbine", turbine.number("turbine_flow") / engine.number("total_flow"));
    row("impulse of the turbine's exhaust", turbine.number("turbine_impulse"));
}

/// The table of the page of the first firing, and the figures under it that count the turbine's exhaust.
#[test]
fn the_first_engine_at_full_thrust() {
    let engine = ask(&question("PRP-M2").with("outside_pressure", SEA_LEVEL));
    let row = |quantity: &str, value: f64| report("PRP-V44", &format!("first engine, {quantity}"), value);
    row("Mach number at the exit", engine.number("exit_mach"));
    row("temperature at the exit", engine.number("exit_temperature"));
    row("specific impulse at sea level", engine.number("specific_impulse"));
    row("specific impulse in vacuum", engine.number("specific_impulse_vacuum"));
    row("thrust with the turbine's exhaust", engine.number("thrust") / 1e3);
    row("thrust with the turbine's exhaust in vacuum", engine.number("thrust_vacuum") / 1e3);
    let power = ask(&question("PRP-M5"));
    let push = power.number("turbine_impulse") * power.number("turbine_flow") * G0;
    row("push of the turbine's exhaust", push / 1e3);
    let all = engine.number("oxygen_flow") + engine.number("fuel_flow") + power.number("turbine_flow");
    row("flow over the sum of its three parts", engine.number("total_flow") / all);
    row("pressure of the oxygen pump", power.number("oxygen_pump_pressure") / BAR);
    row("pressure of the alcohol pump", power.number("fuel_pump_pressure") / BAR);
    row("power of both pumps", power.number("pump_power") / 1e3);
    let drawn = ask(&question("PRP-M4"));
    row("mass", drawn.number("dry_mass"));
    row("peroxide aboard", drawn.number("peroxide_mass"));
    row("peroxide aboard for 30 s", ask(&question("PRP-M4").with("peroxide_time", 30.0)).number("peroxide_mass"));
    row("length from the injector to the throat", drawn.number("chamber_length"));
    row("outer wall at the throat", drawn.number("outer_wall") * 1e3);
    row("holes in the injector", drawn.number("injector_holes"));
    row("hot wall above the throat", drawn.number("chamber_area"));
    row("hot wall below the throat", drawn.number("nozzle_area"));
    row(
        "load on the pumps over their power by their speed",
        drawn.number("turbopump_torque") / (power.number("pump_power") / ask(&question("PRP-M8")).number("pump_speed")),
    );
}

/// The table "Three builds".
#[test]
fn what_each_build_bears() {
    for build in ["sturdy", "conventional", "light"] {
        let engine = ask(&question("PRP-M4").with("build", build));
        report("PRP-V44", &format!("chamber bursts at, over the rated pressure, {build}"), engine.number("burst_pressure_ratio"));
        report("PRP-V44", &format!("shaft bursts at, over the rated speed, {build}"), engine.number("burst_speed_ratio"));
    }
}

/// What the jet does to the nozzle when it leaves the wall early: 30% of the outside pressure on the ring that it no longer
/// touches, from one side.
#[test]
fn a_jet_off_the_wall_pushes_sideways() {
    let nozzle = ask(&question("PRP-M3").with("throttle", 0.17).with("mixture_ratio", 1.22).with("outside_pressure", SEA_LEVEL));
    let throat = std::f64::consts::PI / 4.0 * 0.24 * 0.24;
    let ring = throat * (4.0 - nozzle.number("separated_area_ratio"));
    report(
        "PRP-V44",
        "side force at 17% pressure over 0.3 times the outside pressure on the bare ring",
        nozzle.number("side_force") / (0.3 * SEA_LEVEL * ring),
    );
    let area = (nozzle.number("separated_diameter") / 0.24).powi(2);
    report("PRP-V44", "area ratio where the jet leaves over that of its diameter", nozzle.number("separated_area_ratio") / area);
    report(
        "PRP-V44",
        "pressure at the edge of the first engine's nozzle over that at which the jet leaves",
        ask(&question("PRP-M3")).number("separation_margin"),
    );
}

#[test]
fn what_the_pumps_need_at_their_inlets() {
    let needs = ask(&question("PRP-M8").with("pump_speed", 10_000.0 * RPM));
    report("PRP-V45", "pressure that the oxygen pump needs at 10,000 rpm", needs.number("oxygen_inlet_needed") / 1e3);
    report("PRP-V45", "pressure that the alcohol pump needs at 10,000 rpm", needs.number("fuel_inlet_needed") / 1e3);
    for (inlet, name) in [(1.5, "1.5"), (2.0, "2"), (2.5, "2.5"), (3.0, "3")] {
        let speed = ask(&question("PRP-M8").with("pump_inlet_pressure", inlet * BAR)).number("pump_speed");
        report("PRP-V45", &format!("speed that a lowest inlet pressure of {name} bar allows"), speed / RPM);
    }
}

/// A wide, short line under half a meter of liquid, so that the gas over it sets the inlet. Both tanks have the same gas
/// pressure, so what the pumps start from falls with it, as PRP-M7 says. Oxygen at its boiling point has a
/// vapor pressure of 1.013 bar. The alcohol's pump has enough down to 40% of the oxygen's need, and below that both are short.
#[test]
fn a_starved_pump_settles_lower() {
    let at = |gas: f64| ask(&question("PRP-M8").with("gas_pressure", gas).with("outlet_diameter", 0.3).with("line_length", 1.0).with("liquid_depth", 0.5));
    let rated = at(3.0 * BAR);
    let vapor = 1.013 * BAR;
    let need = rated.number("oxygen_inlet_needed") - vapor;
    for (share, name) in [(0.9, "90%"), (0.8, "80%"), (0.7, "70%"), (0.6, "60%"), (0.5, "50%"), (0.4, "40%"), (0.2, "20%")] {
        let gas = 3.0 * BAR + vapor + share * need - rated.number("oxygen_inlet");
        let engine = at(gas);
        report("PRP-V45", &format!("pressure in the chamber with {name} of the oxygen pump's need"), engine.number("settled_pressure_share"));
    }
    report("PRP-V45", "pressure in the chamber with 3 bar in both tanks", rated.number("settled_pressure_share"));
    let margin = (rated.number("oxygen_inlet") - vapor) / need;
    report("PRP-V45", "suction margin of the oxygen pump over its inlet by its need", rated.number("oxygen_suction_margin") / margin);
}

/// The two tables of the cooling jacket, and what its liquid takes up.
#[test]
fn faster_alcohol_cools_more_and_costs_more() {
    for (speed, name) in [(8.0, "8"), (10.0, "10"), (12.0, "12"), (15.0, "15"), (18.0, "18"), (20.0, "20")] {
        let wall = ask(&question("PRP-M6").with("coolant_speed", speed));
        report("PRP-V46", &format!("gap of the jacket at {name} m/s"), wall.number("coolant_gap") * 1e3);
        report("PRP-V46", &format!("drop in the jacket over the chamber pressure at {name} m/s"), wall.number("jacket_drop") / (16.0 * BAR));
        report("PRP-V46", &format!("heat flux at which the film breaks at {name} m/s"), wall.number("burnout_flux") / 1e6);
    }
    let wall = ask(&question("PRP-M6"));
    report("PRP-V46", "alcohol leaving the jacket", wall.number("coolant_temperature"));
    let taken = ask(&question("PRP-M2")).number("fuel_flow") * 3_200.0 * (wall.number("coolant_temperature") - 293.0);
    report("PRP-V46", "heat into the walls over what the alcohol takes up", wall.number("total_heat") / taken);
    report("PRP-V46", "wall that the throat needs", wall.number("wall_needed") * 1e3);
    report("PRP-V46", "what the alcohol pushes on the throat wall with", wall.number("wall_load") / BAR);
    report("PRP-V46", "what the throat wall holds", wall.number("wall_holds") / BAR);
}

/// The highest chamber pressure of a throat with two plain walls and the thinnest that holds. A hot wall is weak and needs to be
/// thicker, which makes it hotter, so the thickness is found by asking again and again. Where it runs away, the wall fails.
#[test]
fn every_metal_has_a_highest_pressure() {
    let load = |metal: &str, speed: f64, bar: f64| {
        let (mut wall, mut hot, mut flux) = (1e-3, f64::NAN, f64::NAN);
        for _ in 0..60 {
            let asked = question("PRP-M6").with("wall_material", metal).with("coolant_speed", speed);
            let throat = ask(&asked.with("chamber_pressure", bar * BAR).with("wall_thickness", wall));
            (hot, flux) = (throat.number("wall_temperature"), throat.number("heat_flux") / throat.number("burnout_flux"));
            let needed = throat.number("wall_needed");
            // not a limit: the wall has settled, or has run away
            if (needed - wall).abs() < 1e-7 || needed > 0.02 {
                break;
            }
            wall = needed;
        }
        (hot, flux)
    };
    let cases = [
        ("nickel", "nickel", 15.0, 1_100.0),
        ("nickel", "nickel", 20.0, 1_100.0),
        ("steel-304l", "steel", 15.0, 1_100.0),
        ("copper-chromium", "copper alloy", 15.0, 800.0),
        ("copper-chromium", "copper alloy", 20.0, 800.0),
    ];
    for (metal, name, speed, most) in cases {
        let (mut low, mut high) = (10.0, 35.0);
        for _ in 0..12 {
            let bar = f64::midpoint(low, high);
            let (hot, flux) = load(metal, speed, bar);
            if hot.is_nan() || flux.is_nan() {
                (low, high) = (f64::NAN, f64::NAN);
            }
            // not a limit: halves the stretch in which the metal comes to its end
            (low, high) = if hot < most && flux < 1.0 { (bar, high) } else { (low, bar) };
        }
        report("PRP-V46", &format!("highest chamber pressure of a throat of {name} with alcohol at {speed} m/s"), f64::midpoint(low, high));
    }
    let steel = ask(&question("PRP-M6").with("wall_material", "steel-304l")).number("wall_temperature");
    report("PRP-V46", "hot side of a steel wall of the same thickness", steel);
}

/// The wall when part of the coolant is lost. The film breaks below 44% of the flow. The times count from the settled wall, or
/// from where a wall that starts cold passes the same temperature.
#[test]
fn a_blocked_jacket_burns_through() {
    let with = |share: f64| ask(&question("PRP-M6").with("coolant_share", share).with("duration", 12.0)).trace("throat_wall_temp");
    let (enough, little) = (with(0.46), with(0.40));
    report("PRP-V46", "hot side of the wall with 46% of the alcohol", enough.at(12.0));
    let from = little.rises_to(840.0, 0.0);
    // A wall that starts settled may begin above the mark by a degree or two.
    let from = if from.is_nan() { 0.0 } else { from };
    report("PRP-V46", "time to 1,100 K with 40% of the alcohol", little.rises_to(1_100.0, 0.0) - from);
    report("PRP-V46", "time to the melting point of nickel, 1,728 K, with 40% of the alcohol", little.rises_to(1_728.0, 0.0) - from);
}

#[test]
fn chug_has_a_need_and_a_note() {
    for (ratio, name) in [(0.5, "0.5"), (1.0, "1"), (2.0, "2"), (4.0, "4")] {
        let chug = ask(&question("PRP-M9").with("filling_time", ratio * 1e-3).with("combustion_delay", 1e-3));
        report("PRP-V48", &format!("least injector drop at a filling time of {name} combustion delays"), chug.number("injector_drop_needed"));
        report("PRP-V48", &format!("frequency by the combustion delay at a filling time of {name} combustion delays"), chug.number("chug_frequency") * 1e-3);
    }
    let example = ask(&EXAMPLE.ask("PRP-M9").with("injector_drop", 0.2));
    report("PRP-V48", "worked example, least injector drop at full thrust", example.number("injector_drop_needed"));
    report("PRP-V48", "worked example, lowest throttle", example.number("chug_limit"));
    let first = ask(&question("PRP-M9"));
    report("PRP-V48", "first engine, lowest pressure without chug", first.number("chug_limit"));
    report("PRP-V48", "first engine, frequency of the chug there", first.number("chug_frequency"));
}

#[test]
fn a_chamber_rings() {
    let example = |damping: &str| ask(&EXAMPLE.ask("PRP-M10").with("injector_drop", 0.2).with("orifice_diameter", 5e-3).with("damping", damping));
    let plain = example("none");
    report("PRP-V48", "worked example, first tone across the chamber", plain.number("tone_frequency"));
    report("PRP-V48", "worked example, index of the plain chamber", plain.number("tone_index"));
    report("PRP-V48", "worked example, index with baffles and cavities", example("baffles-and-cavities").number("tone_index"));
    let first = ask(&question("PRP-M10"));
    report("PRP-V48", "first engine, first tone across the chamber", first.number("tone_frequency"));
    report("PRP-V48", "first engine, index", first.number("tone_index"));
    // The index goes with the speed of the fuel jet, so a speed can be named that gives a wanted index.
    let at_ten = ask(&question("PRP-M10").with("fuel_jet_speed", 10.0)).number("tone_index");
    let unstable = |index: f64, tests: f64| {
        let engine = ask(&question("PRP-M10").with("fuel_jet_speed", 10.0 * index / at_ten).with("disturbance_tests", tests));
        100.0 * (1.0 - (-150.0 * engine.number("instability_rate")).exp())
    };
    for (index, name) in [(0.3, "0.3"), (0.4, "0.4"), (0.5, "0.5"), (0.6, "0.6")] {
        report("PRP-V48", &format!("engines unstable in 150 s at an index of {name}"), unstable(index, 0.0));
    }
    report("PRP-V48", "engines unstable in 150 s at an index of 0.6 after one series of tests", unstable(0.6, 1.0));
    report("PRP-V48", "the same after two", unstable(0.6, 2.0));
    report("PRP-V48", "the same after three", unstable(0.6, 3.0));
}

/// The first engine has a design life of 5 starts and 2,000 s.
#[test]
fn an_engine_wears() {
    let worn = |starts: f64, time: f64| question("PRP-M11").with("starts", starts).with("run_time", time);
    let once = ask(&worn(1.0, 30.0));
    report("PRP-V48", "damage after one start and 30 s", once.number("damage_D"));
    report("PRP-V48", "damage after three starts and 300 s at 107% pressure", ask(&worn(3.0, 300.0).with("throttle", 1.07)).number("damage_D"));
    report("PRP-V48", "damage after one start and 60 s with the turbine 25 K hotter", ask(&worn(1.0, 60.0).with("turbine_temp", 691.0)).number("damage_D"));
    let old = ask(&worn(3.0, 800.0));
    report("PRP-V48", "loss of combustion efficiency at the end of the design life", old.number("combustion_loss"));
    report("PRP-V48", "loss of pump efficiency at the end of the design life", old.number("pump_loss"));
    // A bearing whose hidden life ends at a damage of 0.4: at 0.2, at 0.38 and at 0.4.
    let shakes = |time: f64, throttle: f64| ask(&worn(1.0, time).with("throttle", throttle).with("hidden_life", 0.4)).number("vibration");
    report("PRP-V48", "vibration at full flow", shakes(0.0, 1.0));
    report("PRP-V48", "vibration at half flow", shakes(0.0, 0.5));
    report("PRP-V48", "vibration in the middle of the last tenth of the bearing's life", shakes(360.0, 1.0));
    report("PRP-V48", "vibration at the end of the bearing's life", shakes(400.0, 1.0));
}

/// Five designs of the Bench's table of single changes, so that a mass that is only the fit doesn't pass.
#[test]
fn what_a_drawing_changes_in_the_mass() {
    let mass = |name: &str, value: f64| ask(&question("PRP-M4").with(name, value)).number("dry_mass");
    report("PRP-V44", "first engine, mass with a wall of 4 mm", mass("wall_thickness", 4e-3));
    report("PRP-V44", "first engine, mass with a chamber length of 1.4 m", mass("characteristic_length", 1.4));
    report("PRP-V44", "first engine, mass with a lowest inlet of 1.3 bar", mass("pump_inlet_pressure", 1.3 * BAR));
    report("PRP-V44", "first engine, mass with alcohol at 20 m/s", mass("coolant_speed", 20.0));
    let sizes = [0.12, 0.24].map(|throat| {
        let engine = ask(&question("PRP-M4").with("throat_diameter", throat));
        [off(engine.number("exit_diameter"), 2.0 * throat), off(engine.number("chamber_diameter"), 3f64.sqrt() * throat)]
    });
    let worst = largest(sizes.as_flattened().iter().copied());
    report("PRP-V44", "exit and chamber against the throat times the root of their area ratios, worst of two sizes", 100.0 * worst);
    report("PRP-V44", "first engine, length from injector to exit", ask(&question("PRP-M4")).number("length"));
}
