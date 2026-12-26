//! Whole runs of the 93 kN engine on its tanks (PRP-M7).
mod common;

use common::{Bench, OUTSIDE, close, mean};
use sim_propulsion::*;

#[test]
fn prp_m2_steady_running_holds_the_rated_point() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(20.0, 20.0);
    let r = b.engine.rated;
    close("thrust", mean(&run, 4.0, 20.0, |m| m.thrust), 93e3, 0.01);
    close("pressure", mean(&run, 4.0, 20.0, |m| m.pressure), 19e5, 0.01);
    close("flow", mean(&run, 4.0, 20.0, |m| m.flow), r.flow[0] + r.flow[1], 0.01);
    close("mixture", b.state.mixture, 1.30, 0.02);
    let weight = 9.80665 * (mean(&run, 4.0, 20.0, |m| m.flow) + r.peroxide_flow);
    close("impulse", mean(&run, 4.0, 20.0, |m| m.thrust) / weight, 216.3, 0.01);
}

#[test]
fn prp_m2_mass_and_momentum_agree_at_the_exit() {
    let mut b = Bench::new(Built::default());
    b.fire(5.0, 5.0);
    let p = b.engine.plume(&b.state, OUTSIDE);
    assert_eq!(p.separation_radius, p.exit_radius);
    let area = b.engine.exit_area();
    let flow = p.exit_pressure / (p.gas_constant * p.exit_temperature) * p.exit_velocity * area;
    close("mass through the exit plane", flow, p.mass_flow, 0.04);
    let thrust = p.mass_flow * p.exit_velocity * 0.9764 + (p.exit_pressure - OUTSIDE) * area;
    close("momentum", thrust, p.thrust, 0.03);
}

#[test]
fn prp_m7_no_propellant_is_lost_or_made() {
    let mut b = Bench::new(Built::draw(3, 1));
    let before: f64 = b.tanks.iter().map(|t| t.liquid).sum();
    let mut bled = 0.0;
    for k in 0..1500 {
        b.step(k < 700, k > 1000);
        bled += b.state.bleed_flow * 0.01;
    }
    let taken = before - b.tanks.iter().map(|t| t.liquid).sum::<f64>();
    // Gas still in the chamber at outside pressure weighs a few grams.
    let gone = b.state.discharged + b.state.held() + bled;
    assert!((taken - gone).abs() < 0.05, "taken {taken}, gone {gone}");
}

#[test]
fn prp_m7_the_start_goes_through_its_steps() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(4.0, 4.0);
    let first = |p: Phase| run.iter().find(|m| m.phase == p).unwrap().time;
    let (spool, mainstage) = (first(Phase::Spool), first(Phase::Mainstage));
    assert!((0.2..0.5).contains(&spool), "first flame at {spool}");
    assert!((0.8..1.5).contains(&mainstage), "mainstage at {mainstage}");
    // The pop at lighting, then the soft low flame before the pumps take hold.
    let pop = run.iter().filter(|m| m.time < spool + 0.05).map(|m| m.pressure).fold(0.0, f64::max);
    assert!((4e5..12e5).contains(&pop), "{pop}");
    let soft = mean(&run, spool + 0.05, spool + 0.18, |m| m.pressure);
    assert!((1.8e5..4e5).contains(&soft), "{soft}");
    // The turbine drives the shaft steadily up to 90%.
    let climbing: Vec<_> = run.iter().filter(|m| m.time > spool + 0.21 && m.time < mainstage).collect();
    assert!(climbing.windows(2).all(|w| w[1].speed > w[0].speed));
    let peak = run.iter().map(|m| m.pressure).fold(0.0, f64::max);
    assert!(peak < 1.12 * 19e5, "{peak}");
}

#[test]
fn prp_m7_combustion_is_a_little_rough_and_drifts_slowly() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(20.0, 20.0);
    let level = mean(&run, 5.0, 20.0, |m| m.pressure);
    let rms = mean(&run, 5.0, 20.0, |m| (m.pressure / level - 1.0).powi(2)).sqrt();
    assert!((0.004..0.02).contains(&rms), "{rms}");
    let early = mean(&run, 5.0, 6.0, |m| m.pressure);
    let late = mean(&run, 19.0, 20.0, |m| m.pressure);
    assert!((early / late - 1.0).abs() < 0.02);
}

#[test]
fn prp_m7_shutdown_leaves_about_0_4_s_of_thrust_and_a_slow_flame() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(6.0, 6.0);
    let level = mean(&run, 4.0, 6.0, |m| m.thrust);
    let (mut impulse, mut lazy_until, mut dark_at) = (0.0, 0.0, 0.0);
    for k in 0..1200 {
        let t = k as f64 * 0.01;
        let m = b.step(false, k > 300);
        impulse += m.thrust * 0.01 / level;
        if b.engine.lazy_flow(&b.state) > 0.05 {
            lazy_until = t;
        }
        if m.pressure > 1.2 * OUTSIDE {
            dark_at = t;
        }
    }
    // PRP-M7 gives 0.38 s. The oxygen valve closes a little sooner here.
    assert!((0.28..0.42).contains(&impulse), "{impulse}");
    assert!((0.4..0.9).contains(&dark_at), "{dark_at}");
    assert!((2.0..4.5).contains(&lazy_until), "{lazy_until}");
    assert_eq!(b.state.phase, Phase::Ready);
}

#[test]
fn prp_m7_cutoff_is_safe_at_any_moment() {
    let built = Built::draw(9, 4);
    for cut in (0..260).step_by(7) {
        let mut b = Bench::new(built);
        let run = b.fire(cut as f64 * 0.01, cut as f64 * 0.01 + 14.0);
        assert!(run.iter().all(|m| m.pressure.is_finite() && m.pressure < 1.5 * 19e5), "cut at {cut}");
        assert_eq!(b.state.phase, Phase::Ready, "cut at {cut}");
        assert_eq!(b.state.valves, [0.0; 2]);
        assert!(b.state.walls[0] < WALL_LIMIT);
    }
}

#[test]
fn prp_m7_a_dark_chamber_shuts_down_in_a_second() {
    let mut b = Bench::new(Built::default());
    b.igniter = false;
    let run = b.fire(5.0, 5.0);
    assert_eq!(b.state.trip, Some(Trip::NoIgnition));
    assert!(run.iter().all(|m| m.speed < 0.2 && m.pressure < 1.01 * OUTSIDE));
    let end = run.iter().rposition(|m| m.phase == Phase::Ignition).unwrap();
    assert!((run[end].time - 1.0).abs() < 0.03);
}

#[test]
fn prp_m8_the_engine_stops_itself_before_a_tank_runs_dry() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(80.0, 80.0);
    assert_eq!(b.state.trip, Some(Trip::PropellantLow));
    let burned = run.iter().filter(|m| m.phase == Phase::Mainstage).count() as f64 * 0.01;
    assert!((55.0..66.0).contains(&burned), "{burned} s");
    assert!(b.tanks.iter().all(|t| t.liquid > 0.0));
}

#[test]
fn prp_m6_the_wall_warms_to_a_steady_value_below_its_limit() {
    let mut b = Bench::new(Built::default());
    b.fire(20.0, 20.0);
    let [throat, lip] = b.state.walls;
    assert!((850.0..WALL_LIMIT).contains(&throat), "{throat}");
    assert!((550.0..850.0).contains(&lip), "{lip}");
    // Bartz's equation for a throat of this size and pressure: 5 to 10 MW/m².
    let flux = b.engine.throat_flux(&b.state);
    assert!((5e6..10e6).contains(&flux), "{flux}");
}

#[test]
fn prp_m18_every_built_engine_runs() {
    let mut thrusts = Vec::new();
    for serial in 0..24 {
        let mut b = Bench::new(Built::draw(77, serial));
        let run = b.fire(6.0, 6.0);
        assert_eq!(b.state.trip, None, "engine {serial}");
        thrusts.push(mean(&run, 3.0, 6.0, |m| m.thrust));
    }
    let level = thrusts.iter().sum::<f64>() / thrusts.len() as f64;
    let spread = (thrusts.iter().map(|t| (t / level - 1.0).powi(2)).sum::<f64>() / thrusts.len() as f64).sqrt();
    close("mean thrust", level, 93e3, 0.015);
    assert!((0.003..0.03).contains(&spread), "{spread}");
}
