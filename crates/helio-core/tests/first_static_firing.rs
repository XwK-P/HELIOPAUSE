//! The targets of missions/first-static-firing.md, section 7, run as a headless mission. Expected values and
//! tolerances are the page's. Time 0 is the ignition command.

use helio_core::seen::{EngineFx, Seen};
use helio_core::*;

/// Armed at 1 s and fired at 2 s, so the ignition command comes at 12 s.
const ZERO: i64 = 12_000;
const BURN: f64 = 30.0;

struct Firing(Runner);

impl Firing {
    fn new() -> Firing {
        let mut r = Runner::new(World::night_stand(1));
        for (seq, at, cmd) in [(0, 1000, Command::Arm { seconds: BURN }), (1, 2000, Command::Fire)] {
            r.apply(Stamped { at: SimTime::from_millis(at), source: SourceId::PLAYER, seq, cmd }).unwrap();
        }
        Firing(r)
    }

    /// Goes on to `ms` after the ignition command.
    fn at(&mut self, ms: i64) -> Seen {
        self.0.advance(SimTime::from_millis(ZERO + ms));
        (*self.0.publish().seen).clone()
    }

    fn engine(&mut self, ms: i64) -> EngineFx {
        self.at(ms).engines[0]
    }

    /// Every 10 ms from one time to another.
    fn every(&mut self, from: i64, to: i64) -> Vec<(f64, EngineFx)> {
        (from / 10..=to / 10).map(|k| (0.01 * k as f64, self.engine(10 * k))).collect()
    }
}

fn mean(rows: &[(f64, EngineFx)], value: impl Fn(&EngineFx) -> f64) -> f64 {
    rows.iter().map(|(_, e)| value(e)).sum::<f64>() / rows.len() as f64
}

/// `allowed` in the quantity's own unit.
fn near(name: &str, got: f64, expected: f64, allowed: f64) {
    println!("{name}: {got:.4}, expected {expected}, allowed {allowed}");
    assert!((got - expected).abs() <= allowed, "{name}: {got}, expected {expected} within {allowed}");
}

#[test]
fn fir_v7_steady_burn() {
    let rows = Firing::new().every(8_000, 29_000);
    near("thrust, kN", mean(&rows, |e| e.plume.thrust) / 1e3, 93.0, 0.93);
    near("propellant flow, kg/s", mean(&rows, |e| e.plume.mass_flow), 44.9, 0.449);
    near("exit pressure, atm", mean(&rows, |e| e.plume.exit_pressure) / 101_325.0, 0.767, 0.05 * 0.767);
    near("expanded jet speed, m/s", mean(&rows, |e| e.plume.expanded().speed), 2275.0, 0.03 * 2275.0);
    near("throat wall, K", mean(&rows, |e| e.wall_temperature[0]), 835.0, 10.0);
}

/// Section 4 and the PLUME packet of PRP section 5 give more digits than FIR-V7 asks for.
#[test]
fn prp_m21_exit_state_of_the_worked_engine() {
    let plume = Runner::new(World::night_stand(1)).rated_exhaust();
    near("exit Mach", plume.exit_mach, 2.51, 0.005);
    near("exit temperature, K", plume.exit_temperature, 2196.0, 1.0);
    near("exit speed, m/s", plume.exit_velocity, 2363.0, 1.0);
    near("ratio of specific heats", plume.gamma, 1.171, 0.001);
    near("gas constant, J/(kg K)", plume.gas_constant, 345.0, 0.5);
    near("exit radius, m", plume.exit_radius, 0.240, 0.0005);
    let jet = plume.expanded();
    near("expanded Mach", jet.mach, 2.37, 0.005);
    near("expanded temperature, K", jet.temperature, 2283.0, 2.0);
    assert_eq!(plume.soot_fraction, 2e-6);
}

#[test]
fn fir_v8_start_and_shutdown() {
    let mut firing = Firing::new();
    let start = firing.every(0, 2_000);
    let ninety = start.iter().find(|(_, e)| e.chamber >= 0.9).unwrap().0;
    near("command to 90%, s", ninety, 1.07, 0.05);
    let full = mean(&firing.every(10_000, 29_000), |e| e.plume.thrust);

    let end = firing.every(30_000, 34_000);
    let below = |share: f64| end.iter().find(|(_, e)| e.chamber <= share).unwrap().0 - BURN;
    near("cutoff to half pressure, s", below(0.5), 0.91, 0.1);
    near("cutoff to 10%, s", below(0.1), 2.04, 0.1);
    let impulse = end.iter().map(|(_, e)| e.plume.thrust * 0.01).sum::<f64>() / full;
    near("impulse after cutoff, s", impulse, 0.86, 0.086);
}

/// Sound leaves with the first flame and arrives over distance divided by the speed of sound in the site's air.
#[test]
fn fir_v14_sound_delay() {
    let sound = Firing::new().at(0).air.sound_speed();
    near("speed of sound, m/s", sound, 340.4, 0.1);
    near("delay at A, s", 60.0 / sound, 0.176, 0.02);
    near("delay at C, s", 1000.0 / sound, 2.938, 0.02);
}

/// Everything the renderer and the synthesizer may turn into light or into the engine's sound.
fn sources(e: &EngineFx) -> [f64; 9] {
    let p = &e.plume;
    [e.chamber, e.igniter, e.lazy_flow, e.turbine_exhaust, p.mass_flow, p.thrust, p.exit_velocity, p.expanded().speed, p.soot_fraction]
}

#[test]
fn fir_v15_no_light_and_no_sound_with_all_valves_shut() {
    let mut firing = Firing::new();
    for (t, e) in firing.every(-11_000, 0) {
        assert_eq!(sources(&e), [0.0; 9], "at {t}");
        assert_eq!((e.plume.tail_off, e.shaft_speed), (0.0, 0.0), "at {t}");
    }
    // Once the valves have shut again only the leftover alcohol burns, and then nothing does.
    for (t, e) in firing.every(33_210, 40_000) {
        assert_eq!(sources(&EngineFx { lazy_flow: 0.0, ..e }), [0.0; 9], "at {t}");
    }
    assert_eq!(sources(&firing.engine(40_000)), [0.0; 9]);
}

#[test]
fn fir_v15_ten_times_speed_changes_nothing() {
    let (mut real, mut fast) = (Firing::new(), Firing::new());
    // A picture 60 times a second, at 1x and at 10x, compared at every moment both have reached.
    for frame in 0..320 {
        let shown = |f: i64, speed: i64| SimTime(f * speed * 1_000_000 * 10 / 60);
        for f in 10 * frame + 1..=10 * frame + 10 {
            real.0.advance(shown(f, 1));
            real.0.publish();
        }
        fast.0.advance(shown(frame + 1, 10));
        let (a, b) = (real.0.publish(), fast.0.publish());
        assert_eq!(a.seen, b.seen, "frame {frame}");
        assert_eq!(a.view, b.view, "frame {frame}");
        assert_eq!(real.0.hash(), fast.0.hash(), "frame {frame}");
    }
    assert!(real.0.world().clock > SimTime::from_millis(ZERO + 40_000));
}

/// Time s, chamber pressure bar, thrust kN and radius m at which the flow leaves the wall (0 where the page has no
/// jet), from reference/first-static-firing.csv.
const MOMENTS: [[f64; 4]; 28] = [
    [0.31, 0.11, 0.2, 0.0],
    [0.35, 0.86, 1.5, 0.147],
    [0.4, 2.04, 5.2, 0.147],
    [0.45, 3.28, 10.8, 0.178],
    [0.5, 4.46, 15.2, 0.216],
    [0.55, 5.51, 20.1, 0.237],
    [0.6, 6.41, 26.0, 0.240],
    [0.7, 8.14, 38.4, 0.240],
    [0.8, 9.51, 48.0, 0.240],
    [0.9, 11.17, 59.5, 0.240],
    [1.0, 13.04, 72.5, 0.240],
    [1.07, 14.43, 82.1, 0.240],
    [1.18, 16.36, 95.5, 0.240],
    [1.3, 17.44, 103.0, 0.240],
    [1.5, 16.48, 96.3, 0.240],
    [1.9, 16.06, 93.4, 0.240],
    [20.0, 16.00, 93.0, 0.240],
    [30.3, 14.46, 82.1, 0.240],
    [30.6, 11.28, 60.0, 0.240],
    [30.9, 8.01, 37.3, 0.240],
    [31.2, 4.98, 16.9, 0.234],
    [31.4, 3.54, 11.5, 0.192],
    [31.6, 2.67, 8.1, 0.163],
    [31.8, 2.08, 5.5, 0.147],
    [32.0, 1.66, 4.7, 0.147],
    [32.4, 1.06, 1.8, 0.147],
    [33.0, 0.26, 0.5, 0.147],
    [33.4, 0.0, 0.0, 0.0],
];

/// The page gives no tolerance for single moments, so these are ours: 1% of the value, for combustion roughness,
/// plus 1% of rated pressure or 0.75% of rated thrust, and 5 mm.
#[test]
fn first_static_firing_follows_the_reference_run() {
    let mut firing = Firing::new();
    for [t, bar, kilonewtons, radius] in MOMENTS {
        let e = firing.engine((1000.0 * t).round() as i64);
        near(&format!("pressure at {t} s, bar"), 16.0 * e.chamber, bar, 0.16 + 0.01 * bar);
        near(&format!("thrust at {t} s, kN"), e.plume.thrust / 1e3, kilonewtons, 0.7 + 0.01 * kilonewtons);
        if radius > 0.0 {
            near(&format!("separation radius at {t} s, m"), e.plume.separation_radius, radius, 0.005);
        } else {
            assert!(e.plume.mass_flow < 0.01 * 44.9, "at {t} s");
        }
    }
}

/// The alcohol in the jacket boils at a lower temperature as its pressure falls (PRP-M6). The tolerance is that of
/// FIR-V7 for the steady wall.
#[test]
fn prp_m6_the_throat_cools_as_in_the_reference_run() {
    let mut firing = Firing::new();
    for (t, wall) in [(30.5f64, 812.0), (31.0, 730.0), (31.5, 619.0), (32.0, 529.0), (32.4, 478.0), (33.0, 417.0), (33.2, 407.0)] {
        near(&format!("throat wall at {t} s, K"), firing.engine((1000.0 * t).round() as i64).wall_temperature[0], wall, 10.0);
    }
}

/// Mixture ratio and light depend on the leads of the valves and on soot (section 4 and PRP-M22).
#[test]
fn prp_m22_mixture_and_soot_follow_the_pressure() {
    let mut firing = Firing::new();
    for (t, mixture) in [(0.35f64, 0.81), (0.5, 1.13), (0.6, 1.18), (0.8, 1.30), (30.6, 1.25), (31.2, 1.23), (32.0, 1.19), (32.4, 1.14)] {
        let e = firing.engine((1000.0 * t).round() as i64);
        near(&format!("mixture at {t} s"), e.plume.mixture_ratio, mixture, 0.02);
        let low = ((0.5 - e.chamber) / 0.4).clamp(0.0, 1.0);
        near(&format!("soot at {t} s"), e.plume.soot_fraction, 2e-6 * 50f64.powf(low), 1e-12);
    }
}

#[test]
fn prp_m7_tail_off_counts_down_to_zero() {
    let mut firing = Firing::new();
    near("before cutoff, s", firing.engine(29_000).plume.tail_off, 0.86, 0.086);
    let rows = firing.every(30_010, 33_300);
    assert!(rows.windows(2).all(|w| w[1].1.plume.tail_off <= w[0].1.plume.tail_off));
    assert!(rows[0].1.plume.tail_off > 0.8);
    assert_eq!(rows[rows.len() - 1].1.plume.tail_off, 0.0);
}
