//! Design-point numbers against docs/simulation/checks/check_02_propulsion.py and period data.
mod common;

use common::close;
use sim_propulsion::*;

const G0: f64 = 9.806_65;

/// (mixture ratio, bar, area ratio), chamber values and nozzle values of the script's equilibrium solver at points
/// that are not nodes of the table. Printed by tables/make_lox_alcohol.py.
const SOLVED: [([f64; 3], [f64; 5], [f64; 7]); 5] = [
    ([1.324, 21.93, 3.61], [3082.76, 0.0233595, 2255.03, 1653.99, 1.12406], [1.60669, 0.969086, -2.87564, 2.43568, 0.741169, 0.0243158, 1.16208]),
    ([0.807, 21.93, 3.61], [2115.61, 0.0189615, 2363.13, 1475.01, 1.22034], [1.58125, 0.994432, -3.04359, 2.58411, 0.568789, 0.0189659, 1.22646]),
    ([1.475, 7.3, 2.2], [3010.96, 0.0238302, 2189.77, 1624.0, 1.11459], [1.49724, 0.969604, -2.13508, 2.07074, 0.845082, 0.0249276, 1.10915]),
    ([0.93, 1.7, 3.6], [2441.26, 0.0201577, 2353.33, 1553.29, 1.17878], [1.58335, 0.989861, -3.01317, 2.55158, 0.599026, 0.0202564, 1.22126]),
    ([2.12, 33.0, 5.1], [3088.35, 0.0262748, 2012.39, 1560.81, 1.12455], [1.67553, 0.96412, -3.32808, 2.66269, 0.712783, 0.0275208, 1.15109]),
];

#[test]
fn prp_v2_the_table_matches_the_solver_between_its_nodes() {
    for ([ratio, bar, area], c, n) in SOLVED {
        let gas = chamber_gas(ratio, bar * 1e5);
        close("temperature", gas.temperature, c[0], 2e-3);
        close("molar mass", gas.molar_mass, c[1], 1e-3);
        close("heat capacity", gas.frozen_heat_capacity, c[2], 1e-3);
        close("c*", gas.cstar, c[3], 1e-3);
        close("exponent", gas.gamma, c[4], 5e-3);
        let nozzle = ideal_nozzle(ratio, bar * 1e5, area);
        close("thrust coefficient", nozzle.vacuum_thrust_coefficient, n[0], 1e-3);
        close("frozen share", nozzle.frozen_share, n[1], 2e-3);
        close("exit pressure", nozzle.pressure_ratio, n[2].exp(), 1.5e-2);
        close("Mach", nozzle.mach, n[3], 1e-2);
        close("temperature ratio", nozzle.temperature_ratio, n[4], 1.5e-2);
        close("exit molar mass", nozzle.molar_mass, n[5], 2e-3);
        close("exit exponent", nozzle.gamma, n[6], 1.5e-2);
    }
}

fn redstone() -> EngineDesign {
    EngineDesign { vacuum_thrust: 416.2e3, chamber_pressure: 21.93e5, mixture_ratio: 1.324, area_ratio: 3.61, ..EngineDesign::alcohol_93_kn() }
}

#[test]
fn prp_v3_v4_the_redstone_a7_comes_out_as_in_the_script() {
    let design = redstone();
    let throat = design.throat_radius();
    close("throat diameter", 2.0 * throat, 0.3986, 1e-3);
    let losses = Losses { combustion_efficiency: 0.975, film: 0.10, throat_radius: throat };
    let d = deliver(&losses, 1.324, 21.93e5, 3.61);
    close("c*", d.cstar, 1573.0, 1e-3);
    close("vacuum impulse", d.vacuum_impulse(), 250.25, 1e-3);
    let flow = 416.2e3 / (G0 * d.vacuum_impulse());
    let exit_area = std::f64::consts::PI * throat * throat * 3.61;
    close("sea level impulse", d.vacuum_impulse() - 101_325.0 * exit_area / (flow * G0), 222.81, 1e-3);
    close("exit pressure", d.pressure_ratio * 21.93e5, 1.2491e5, 5e-3);
    close("exit Mach", d.mach, 2.45, 5e-3);
}

#[test]
fn prp_m2_streams_split_as_in_the_script() {
    let [(core, _), (wall, share)] = streams(1.324, 0.10);
    close("core", core, 1.471, 1e-3);
    close("wall", wall, 0.807, 1e-3);
    close("wall share", share, 0.4 / 2.324, 1e-12);
}

#[test]
fn prp_m5_peroxide_turbine_drives_the_a7_pumps() {
    let (work, impulse) = turbine();
    close("work", work, 208.8e3, 5e-3);
    // The real engine used 3.0 kg/s.
    close("A-7 peroxide flow", 758.0 * 745.7 / work, 2.7, 5e-3);
    close("exhaust impulse", impulse, 102.7, 5e-3);
}

#[test]
fn prp_m3_the_a7_flows_full_at_sea_level_and_separates_when_throttled() {
    let d = redstone();
    let margin = |p: f64| separation_margin(d.mixture_ratio, p, 101_325.0, d.area_ratio, d.area_ratio);
    assert!(margin(d.chamber_pressure) > 1.0);
    let mut last = 1.0;
    for bar in 2..22 {
        let at = separation_area(d.mixture_ratio, bar as f64 * 1e5, 101_325.0, d.area_ratio);
        assert!(at >= last && at <= d.area_ratio);
        last = at;
    }
    assert_eq!(last, d.area_ratio);
    // Where it separates, the wall is exactly at the limit.
    let at = separation_area(d.mixture_ratio, 3e5, 101_325.0, d.area_ratio);
    assert!(at < 0.8 * d.area_ratio);
    close("margin", separation_margin(d.mixture_ratio, 3e5, 101_325.0, at, d.area_ratio), 1.0, 1e-4);
}

#[test]
fn fir_v7_the_design_gives_93_kn_from_an_exit_0_480_m_across() {
    let e = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 0);
    close("throat", e.throat_radius, 0.120, 2e-3);
    close("exit", e.exit_radius, 0.240, 2e-3);
    close("chamber", e.chamber_volume, 0.045, 2e-3);
    close("thrust", e.rated.thrust, 93e3, 2e-3);
    close("flow", e.rated.flow[0] + e.rated.flow[1], 44.9, 2e-3);
    close("impulse", e.rated.thrust / G0 / 44.9, 211.0, 2e-3);
    close("mixture", e.rated.flow[0] / e.rated.flow[1], 1.30, 1e-9);
    // 0.6 kg/s for 131 kW of pumps (PRP-M22).
    close("peroxide", e.rated.peroxide_flow, 131e3 / 208.8e3, 0.01);
}

/// The model gives a nearly ideal engine. The real XLR10-RM-2 is published at 179.6 s at sea level and 214.5 s in
/// vacuum (Wikipedia, "Viking (rocket)"), 14% below ours both times. This fails when that gap changes.
#[test]
fn documented_miss_the_real_xlr10_was_less_efficient() {
    let e = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 0);
    assert!((1.15..1.19).contains(&(e.rated.impulse / 179.6)), "{}", e.rated.impulse / 179.6);
    assert!((1.14..1.17).contains(&(e.rated.vacuum_impulse / 214.5)), "{}", e.rated.vacuum_impulse / 214.5);
}

#[test]
fn prp_m18_built_engines_differ_by_about_a_percent() {
    let nominal = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 0).rated.exit.cstar;
    let drawn: Vec<Built> = (0..400).map(|serial| Built::draw(5, serial)).collect();
    let deviation = |f: fn(&Built) -> f64| (drawn.iter().map(|b| f(b) * f(b)).sum::<f64>() / drawn.len() as f64).sqrt();
    close("combustion", deviation(|b| b.combustion), 0.005, 0.1);
    close("throat", deviation(|b| b.throat_area), 0.005, 0.1);
    close("mixture", deviation(|b| b.mixture), 0.015, 0.1);
    close("spool time", deviation(|b| b.spool_time), 0.05, 0.1);
    assert_eq!(Built::draw(5, 1), Built::draw(5, 1));
    assert!(nominal > 1500.0);
}
