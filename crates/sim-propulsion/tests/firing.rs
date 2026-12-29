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
    close("pressure", mean(&run, 4.0, 20.0, |m| m.share), 1.0, 0.01);
    close("flow", mean(&run, 4.0, 20.0, |m| m.flow), r.flow[0] + r.flow[1], 0.01);
    close("mixture", b.state.mixture, 1.30, 0.02);
}

/// PRP-M2 at any outside pressure, down to none.
#[test]
fn prp_m2_thrust_in_a_vacuum() {
    let mut b = Bench::new(Built::default());
    b.fire(4.0, 4.0);
    let [none, hardly] = [0.0, 1.0].map(|outside| b.engine.plume(&b.state, outside));
    close("thrust", none.thrust, b.engine.design.vacuum_thrust, 0.02);
    close("against 1 Pa", none.thrust, hardly.thrust, 1e-3);
    close("exit pressure", none.exit_pressure, hardly.exit_pressure, 1e-3);
    assert_eq!(b.engine.pressure(&b.state, 0.0), b.engine.pressure(&b.state, 1.0));
}

#[test]
fn prp_m2_mass_and_momentum_agree_at_the_exit() {
    let e = Bench::new(Built::default()).engine;
    let p = e.rated_plume(OUTSIDE);
    assert_eq!(p.separation_radius, p.exit_radius);
    let flow = p.exit_pressure / (p.gas_constant * p.exit_temperature) * p.exit_velocity * e.exit_area();
    close("mass through the exit plane", flow, p.mass_flow, 0.04);
    // The packet's exit state is that of complete combustion without losses (PRP-M21), so it carries more momentum
    // than the engine delivers.
    let ideal = p.mass_flow * p.exit_velocity + (p.exit_pressure - OUTSIDE) * e.exit_area();
    assert!((0.90..0.93).contains(&(p.thrust / ideal)), "{}", p.thrust / ideal);
}

#[test]
fn prp_m7_no_propellant_is_lost_or_made() {
    let mut b = Bench::new(Built::draw(3, 1));
    let before: f64 = b.tanks.iter().map(|t| t.liquid).sum();
    let mut bled = 0.0;
    for k in 0..1500 {
        b.step(k < 700, k > 1350);
        bled += b.state.bleed_flow * 0.01;
    }
    let taken = before - b.tanks.iter().map(|t| t.liquid).sum::<f64>();
    let gone = b.state.discharged + b.state.held() + bled;
    assert!((taken - gone).abs() < 1e-6, "taken {taken}, gone {gone}");
}

#[test]
fn prp_m7_the_start_goes_through_its_steps() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(4.0, 4.0);
    let first = |p: Phase| run.iter().find(|m| m.phase == p).unwrap().time;
    close("first flame", run.iter().find(|m| m.flow > 0.0).unwrap().time, 0.31, 1e-6);
    assert!(first(Phase::Spool) < first(Phase::Mainstage));
    // Pressure climbs without a pop or a pause up to the end of the starting charge.
    let climbing: Vec<_> = run.iter().filter(|m| m.time > 0.31 && m.time < 1.2).collect();
    assert!(climbing.windows(4).all(|w| w[3].share > w[0].share));
    assert!(climbing.windows(2).all(|w| w[1].speed > w[0].speed));
    let peak = run.iter().map(|m| m.share).fold(0.0, f64::max);
    close("overshoot", peak, 1.09, 0.02);
}

#[test]
fn prp_m7_combustion_is_a_little_rough_and_drifts_slowly() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(20.0, 20.0);
    let level = mean(&run, 5.0, 20.0, |m| m.share);
    let rms = mean(&run, 5.0, 20.0, |m| (m.share / level - 1.0).powi(2)).sqrt();
    assert!((0.004..0.012).contains(&rms), "{rms}");
    let early = mean(&run, 5.0, 6.0, |m| m.share);
    let late = mean(&run, 19.0, 20.0, |m| m.share);
    assert!((early / late - 1.0).abs() < 0.01);
}

#[test]
fn prp_m22_leftover_alcohol_burns_at_the_lip_once_the_valves_are_shut() {
    let mut b = Bench::new(Built::default());
    b.fire(6.0, 6.0);
    let lazy: Vec<f64> = (0..640)
        .map(|_| {
            b.step(false, false);
            b.engine.lazy_flow(&b.state)
        })
        .collect();
    let first = lazy.iter().position(|&f| f > 0.0).unwrap();
    assert!((319..=322).contains(&first), "{first}");
    close("at the last flow", lazy[first], 0.3, 0.02);
    // The page's flame falls from 9,700 cd to 1,300 cd in 3 s.
    close("after 3 s", lazy[first + 300] / lazy[first], 1300.0 / 9700.0, 0.02);
    // Nitrogen blows it out.
    for _ in 0..40 {
        b.step(false, true);
    }
    assert_eq!(b.engine.lazy_flow(&b.state), 0.0);
}

#[test]
fn prp_m7_cutoff_is_safe_at_any_moment() {
    let built = Built::draw(9, 4);
    for cut in (0..260).step_by(7) {
        let mut b = Bench::new(built);
        let run = b.fire(cut as f64 * 0.01, cut as f64 * 0.01 + 14.0);
        assert!(run.iter().all(|m| m.share.is_finite() && m.share < 1.2), "cut at {cut}");
        assert_eq!(b.state.phase, Phase::Ready, "cut at {cut}");
        assert_eq!(b.state.main_valves(), [0.0; 2]);
        assert!(b.state.walls[0] < WALL_LIMIT);
    }
}

/// A cutoff in the first two seconds of thrust closes the valves in 0.7 s, and what is left still burns. At 0.5 s
/// they have only half opened.
#[test]
fn prp_m7_an_early_cutoff_is_quick() {
    for (cut, longest) in [(0.5, 0.45), (1.5, 0.75)] {
        let mut b = Bench::new(Built::default());
        let run = b.fire(cut, cut + 1.0);
        let out = run.iter().rfind(|m| m.flow > 0.0).unwrap().time - cut;
        assert!((longest - 0.2..longest).contains(&out), "cut at {cut}: {out}");
        assert!(b.engine.lazy_flow(&b.state) > 0.0, "cut at {cut}");
    }
}

/// The packet says beforehand what a cutoff at full thrust will leave.
#[test]
fn prp_m7_tail_off_is_foretold_for_both_schedules() {
    for (cut, seconds) in [(1.5, 0.30), (10.0, 0.86)] {
        let mut b = Bench::new(Built::default());
        b.fire(cut, cut);
        let foretold = b.engine.plume(&b.state, OUTSIDE).tail_off;
        let left = (0..500).map(|_| b.step(false, false).thrust * 0.01).sum::<f64>() / b.engine.rated.thrust;
        close("tail-off", left, seconds, 0.05);
        close("foretold", foretold, left, 0.05);
    }
}

#[test]
fn prp_m7_a_dark_chamber_shuts_down_in_a_second() {
    let mut b = Bench::new(Built::default());
    b.igniter = false;
    let run = b.fire(5.0, 5.0);
    assert_eq!(b.state.trip, Some(Trip::NoIgnition));
    assert!(run.iter().all(|m| m.speed < 0.1 && m.flow == 0.0 && m.thrust == 0.0));
    let end = run.iter().rposition(|m| m.phase == Phase::Ignition).unwrap();
    assert!((run[end].time - 1.0).abs() < 0.03);
}

/// Section 6 of first-static-firing: 0.10 kg gathered unlit passes 1.5 times rated pressure.
#[test]
fn prp_m7_a_late_light_is_a_hard_start_that_trips_the_engine() {
    let mut b = Bench::new(Built::default());
    b.igniter = false;
    b.fire(0.8, 0.8);
    assert!(b.state.held() > 0.10, "{}", b.state.held());
    b.igniter = true;
    let run = b.fire(1.0, 1.0);
    assert!(run.iter().any(|m| m.share > 1.5));
    assert_eq!(b.state.trip, Some(Trip::ChamberPressureHigh));
}

/// Five seconds of running, then up to five more with one pump's suction at a share of what it needs at rated speed and
/// flow: 43 kPa above vapor pressure for the oxygen and 114 kPa for the alcohol (PRP-M8).
fn starved(pump: usize, margin: f64) -> (Vec<f64>, Option<Trip>) {
    let engine = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 11);
    let mut state = EngineState::chilled(288.15);
    let mut inlet = engine.design.inlet_pressure;
    let orders = Orders { igniter: true, run: true, ..Orders::default() };
    let mut shares = Vec::new();
    for k in 0..1000 {
        if k == 500 {
            inlet[pump] = [101_325.0, 4_500.0][pump] + margin * [43e3, 114e3][pump];
        }
        let feed = Feed { inlet, usable: [1e3; 2], peroxide: 1e3, outside: OUTSIDE, alcohol_temperature: 288.15 };
        engine.step(&mut state, &orders, &feed, 0.01);
        if state.trip.is_some() {
            break;
        }
        if k >= 500 {
            shares.push(state.chamber_share());
        }
    }
    (shares, state.trip)
}

/// Section 6 of first-static-firing. The loss is gentle, and pressure falls evenly toward it.
#[test]
fn prp_m8_a_pump_short_of_suction_loses_a_little_pressure() {
    for pump in [OXYGEN, ALCOHOL] {
        for (margin, pressure) in [(0.9, 0.94), (0.8, 0.88)] {
            let (shares, trip) = starved(pump, margin);
            assert_eq!(trip, None, "pump {pump} at {margin}");
            assert!(shares.windows(2).all(|w| (w[1] - w[0]).abs() < 0.03), "pump {pump} at {margin}: {:.3?}", &shares[..8]);
            // The page holds the feed pressure itself at its rated value. Here it is lower too, which costs up to 1.4%.
            close("pressure", shares[300..].iter().sum::<f64>() / 200.0, pressure, 0.02);
        }
    }
}

/// Low chamber pressure stops the engine (PRP-M7), however little suction is left.
#[test]
fn prp_m8_a_badly_starved_engine_stops_itself() {
    for pump in [OXYGEN, ALCOHOL] {
        for margin in [0.6, 0.4, 0.2, 0.0] {
            let (shares, trip) = starved(pump, margin);
            assert_eq!(trip, Some(Trip::ChamberPressureLow), "pump {pump} at {margin}");
            assert!(shares.len() < 100, "pump {pump} at {margin}: after {} steps", shares.len());
        }
    }
}

#[test]
fn prp_m8_the_engine_stops_itself_before_a_tank_runs_dry() {
    let mut b = Bench::new(Built::default());
    let run = b.fire(80.0, 80.0);
    assert_eq!(b.state.trip, Some(Trip::PropellantLow));
    let burned = run.iter().filter(|m| m.phase == Phase::Mainstage).count() as f64 * 0.01;
    assert!((50.0..62.0).contains(&burned), "{burned} s");
    assert!(b.tanks.iter().all(|t| t.liquid > 0.0));
}

#[test]
fn fir_v7_the_wall_warms_to_835_k() {
    let mut b = Bench::new(Built::default());
    b.fire(20.0, 20.0);
    let [throat, lip] = b.state.walls;
    close("throat", throat, 835.0, 10.0 / 835.0);
    assert!((400.0..850.0).contains(&lip), "{lip}");
    close("heat flux", b.engine.throat_flux(&b.state), 8.7e6, 0.02);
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
