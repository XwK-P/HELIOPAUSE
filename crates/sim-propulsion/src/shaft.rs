//! PRP-M7 and M8: one turbopump shaft in rated units. Pressures are over rated chamber pressure,
//! and `energy` is shaft speed squared.

use helio_math::{clamp, max, min, pow, sqrt};

use crate::design::DENSITY;

/// Below this share of rated flow a gas generator goes out.
const FLAME_OUT: f64 = 0.05;
const FRICTION: f64 = 0.02;
/// Suction specific speed of the 1950s' pumps in rpm, gallons per minute and feet, over 2733 for SI (PRP-M8).
const SUCTION: [f64; 2] = [28_000.0 / 2733.0, 11_000.0 / 2733.0];
/// Vapor pressure of oxygen at 90.2 K and of 75% alcohol at 285 K, Pa.
const VAPOR_PRESSURE: [f64; 2] = [101_325.0, 4_500.0];

/// Rated pressure rise of the pumps.
pub(crate) const RISE: f64 = 1.6;
/// Rated pressure at the pump inlets.
pub(crate) const INLET: f64 = 0.03;
/// What lines, valve and injector take at rated flow.
pub(crate) const RESISTANCE: f64 = RISE - 1.0 + INLET;

/// Flow through the engine, which is also its chamber pressure, both over rated. The pumps' head is
/// RISE (1.25 energy - 0.25 flow²), and `head` is the share of it that cavitation leaves.
pub(crate) fn flow(energy: f64, inlet: f64, resistance: f64, open: f64, head: f64) -> f64 {
    if open < 0.001 {
        return 0.0;
    }
    let a = resistance / (open * open) + 0.25 * RISE * head;
    let push = max(0.0, head * 1.25 * RISE * energy + inlet);
    (sqrt(1.0 + 4.0 * a * push) - 1.0) / (2.0 * a)
}

/// The same flow when short suction takes a share of the head (PRP-M8). `left` says what share a flow leaves. More flow
/// leaves less, so exactly one flow fits, and 30 halvings find it. Next to no flow at all the share jumps up
/// to the full head, so the share is taken at the upper end.
pub(crate) fn settled_flow(energy: f64, inlet: f64, resistance: f64, open: f64, left: impl Fn(f64) -> f64) -> f64 {
    let with = |head: f64| flow(energy, inlet, resistance, open, head);
    let full = with(1.0);
    if left(full) >= 1.0 {
        return full;
    }
    let (mut low, mut high) = (0.0, full);
    for _ in 0..30 {
        let middle = 0.5 * (low + high);
        if with(left(middle)) > middle { low = middle } else { high = middle }
    }
    with(left(high))
}

/// Power the pumps take, over their rated power.
pub(crate) fn load(energy: f64, flow: f64) -> f64 {
    let z = flow / sqrt(max(energy, 1e-6));
    let efficiency = min(1.0, max(0.3, 2.0 * z - z * z));
    flow * (1.25 * energy - 0.25 * flow * flow) / efficiency
}

/// Turbine power over rated, without the starting charge.
pub(crate) fn turbine_power(valve: f64, flow: f64) -> f64 {
    if flow < FLAME_OUT { 0.0 } else { (1.0 + FRICTION) * valve * flow }
}

pub(crate) fn energy_rate(energy: f64, power: f64, load: f64, spool_time: f64) -> f64 {
    2.0 / spool_time * (power - load - FRICTION * energy)
}

/// Share of the pump's head that is left when its inlet pressure is short (PRP-M8). SI units.
pub(crate) fn suction_share(i: usize, inlet: f64, speed: f64, flow: f64) -> f64 {
    let needed = pow(speed * sqrt(flow / DENSITY[i]) / SUCTION[i], 4.0 / 3.0);
    if needed <= 0.0 {
        return 1.0;
    }
    let margin = max(0.0, inlet - VAPOR_PRESSURE[i]) / DENSITY[i] / needed;
    clamp(1.0 - 1.7 * (1.0 - margin), 0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Run {
        to_ninety: f64,
        end: f64,
        impulse: f64,
    }

    /// engine_run() of check_02_propulsion.py for a peroxide turbine.
    fn run(from: f64, starter: f64, inlet: f64, dt: f64, valves: impl Fn(f64) -> (f64, f64)) -> Run {
        let mut energy = from;
        let mut out = Run { to_ninety: f64::INFINITY, end: 0.0, impulse: 0.0 };
        let rate = |t: f64, e: f64| {
            let (main, turbine) = valves(t);
            let m = flow(e, inlet, RESISTANCE, main, 1.0);
            let start = if t < 1.0 { starter } else { 0.0 };
            energy_rate(e, turbine_power(turbine, m) + start, load(e, m), 0.35)
        };
        let steps = libm_round(12.0 / dt);
        for i in 0..=steps {
            let t = i as f64 * dt;
            out.end = flow(energy, inlet, RESISTANCE, valves(t).0, 1.0);
            if out.end >= 0.9 && out.to_ninety.is_infinite() {
                out.to_ninety = t;
            }
            // A plain sum, as in the script.
            out.impulse += out.end * dt;
            let half = max(energy + 0.5 * dt * rate(t, energy), 0.0);
            energy = max(energy + dt * rate(t + 0.5 * dt, half), 0.0);
        }
        out
    }

    fn libm_round(x: f64) -> usize {
        helio_math::floor(x + 0.5) as usize
    }

    fn start(t: f64) -> (f64, f64) {
        (min(1.0, t / 0.4), clamp((t - 0.3) / 0.5, 0.0, 1.0))
    }

    #[test]
    fn prp_m7_start_reaches_90_percent_in_0_77_s_and_holds_1() {
        let r = run(0.0, 0.25, INLET, 0.01, start);
        assert!((r.to_ninety - 0.77).abs() < 0.011, "{}", r.to_ninety);
        assert!((r.end - 1.0).abs() < 1e-4, "{}", r.end);
    }

    #[test]
    fn prp_v8_impulse_at_10_ms_matches_1_ms() {
        let coarse = run(0.0, 0.25, INLET, 0.01, start).impulse;
        let fine = run(0.0, 0.25, INLET, 0.001, start).impulse;
        assert!((coarse - 11.616).abs() < 0.001, "{coarse}");
        assert!((fine - 11.611).abs() < 0.001, "{fine}");
    }

    #[test]
    fn prp_m7_without_a_starter_the_engine_stays_at_3_percent() {
        assert!((run(0.0, 0.0, INLET, 0.01, start).end - 0.03).abs() < 0.005);
        assert!((run(0.0, 0.0, 0.06, 0.01, start).end - 1.01).abs() < 0.005);
    }

    #[test]
    fn prp_m7_shutdown_leaves_0_38_s_of_full_thrust() {
        let stop = |t: f64| (clamp(1.0 - (t - 0.3) / 0.4, 0.0, 1.0), clamp(1.0 - t / 0.25, 0.0, 1.0));
        let r = run(1.0, 0.0, INLET, 0.01, stop);
        assert!((r.impulse - 0.38).abs() < 0.006, "{}", r.impulse);
    }

    #[test]
    fn prp_m8_a_starved_pump_loses_its_head() {
        assert_eq!(suction_share(0, 3.0e5, 1047.0, 24.0), 1.0);
        assert_eq!(suction_share(0, 1.02e5, 1047.0, 24.0), 0.0);
        assert_eq!(suction_share(0, 1.0e5, 0.0, 0.0), 1.0);
    }

    /// Section 6 of first-static-firing and PRP-M8: chamber pressure at shares of the suction that the pump needs at
    /// rated speed and flow, for warm propellant. The pressure at the inlets stays the rated one here, as if only the
    /// vapor pressure had risen. Where the tanks have lost their gas the pumps also lift from less, and the engine
    /// settles lower: at 93, 86, 79, 71, 63, 53 and 31%.
    #[test]
    fn prp_m8_a_starved_engine_settles_where_the_pages_say() {
        let (speed, rated) = (1047.0, 25.4);
        let need = DENSITY[0] * pow(speed * sqrt(rated / DENSITY[0]) / SUCTION[0], 4.0 / 3.0);
        for (margin, pressure) in [(0.9, 0.94), (0.8, 0.88), (0.7, 0.81), (0.6, 0.73), (0.5, 0.65), (0.4, 0.55), (0.2, 0.33)] {
            let inlet = VAPOR_PRESSURE[0] + margin * need;
            let settled = |energy: f64| {
                let left = |m: f64| suction_share(0, inlet, speed * sqrt(energy), m * rated);
                settled_flow(energy, INLET, RESISTANCE, 1.0, left)
            };
            let mut energy = 1.0;
            for _ in 0..3000 {
                let m = settled(energy);
                energy += 0.01 * energy_rate(energy, turbine_power(1.0, m), load(energy, m), 0.35);
            }
            assert!((settled(energy) - pressure).abs() < 0.006, "{margin}: {}", settled(energy));
        }
    }

    /// The less suction, the less flow, down to vapor pressure, where none is left. An oxygen tank that has lost its
    /// pressure also pushes less than an engine at rest needs, which the inlet of -0.02 stands for.
    #[test]
    fn prp_m8_flow_falls_evenly_as_suction_goes() {
        let settled = |above: f64| {
            let left = |m: f64| suction_share(0, VAPOR_PRESSURE[0] + above, 1047.0, m * 25.4);
            settled_flow(1.0, -0.02, RESISTANCE, 1.0, left)
        };
        let mut before = settled(1e5);
        assert!(before > 0.95, "{before}");
        for k in 1..2000 {
            let above = 1e5 * pow(0.98, k as f64);
            let now = settled(above);
            assert!(now < before + 1e-4 && now > before - 0.03, "{above} Pa: {before} and then {now}");
            before = now;
        }
        assert!(before < 1e-4, "{before}");
    }
}
