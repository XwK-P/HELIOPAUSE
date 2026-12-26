//! The roar against the simulation's sound model: PRP-M23 of docs/simulation/02-propulsion.md, and
//! the tables and cases FIR-V13 to FIR-V15 of docs/simulation/missions/first-static-firing.md.

mod common;

use common::script::Script;
use common::*;
use helio_audio::Listener;
use helio_seen::{EngineFx, Seen};

/// Third octaves from 31.5 Hz to 8 kHz at steady burn, dB (section 4).
const AT_A: [f64; 25] = [
    115.0, 118.0, 120.0, 121.0, 123.0, 124.0, 124.0, 124.0, 124.0, 124.0, 124.0, 123.0, 122.0, 121.0, 120.0, 119.0, 118.0, 117.0, 115.0, 114.0, 113.0, 111.0,
    110.0, 107.0, 104.0,
];
const AT_B: [f64; 25] = [
    92.0, 95.0, 97.0, 98.0, 100.0, 102.0, 103.0, 104.0, 105.0, 106.0, 106.0, 106.0, 106.0, 106.0, 105.0, 104.0, 103.0, 102.0, 100.0, 99.0, 97.0, 95.0, 92.0,
    89.0, 88.0,
];
const AT_C: [f64; 25] =
    [86.0, 89.0, 91.0, 92.0, 94.0, 95.0, 96.0, 96.0, 97.0, 97.0, 96.0, 96.0, 95.0, 94.0, 93.0, 91.0, 88.0, 85.0, 82.0, 81.0, 80.0, 79.0, 78.0, 77.0, 76.0];
const IN_BUNKER: [f64; 25] =
    [57.0, 57.0, 57.0, 56.0, 56.0, 56.0, 55.0, 54.0, 53.0, 52.0, 50.0, 48.0, 46.0, 44.0, 41.0, 38.0, 35.0, 32.0, 28.0, 25.0, 21.0, 17.0, 12.0, 7.0, 4.0];

fn bunker() -> Listener {
    Listener { indoors: 1.0, ..position_b() }
}

/// The engine's part of a steady firing, Pa: what is left once the same night without it is taken
/// away. Left ear, after everything has arrived.
fn engine_alone(place: Listener, seconds: f64, change: impl Fn(&mut EngineFx)) -> Vec<f64> {
    let part = |on: f64| left(&render(seconds + 5.0, true, |t| (steady(t, on, 1.0e6, &change), place)));
    let (fired, night) = (part(0.0), part(1.0e5));
    fired.iter().zip(&night).skip(5 * RATE as usize).map(|(a, b)| a - b).collect()
}

fn at_pressure(chamber: f64) -> impl Fn(&mut EngineFx) {
    move |engine| {
        engine.chamber = chamber;
        engine.plume = common::script::plume(chamber);
    }
}

fn compare(name: &str, sound: &[f64], table: &[f64; 25], overall: f64) -> Vec<String> {
    let level = decibels(rms(sound));
    let mut misses = Vec::new();
    if (level - overall).abs() > 2.0 {
        misses.push(format!("{name}: overall {level:.1} dB, page {overall}"));
    }
    println!("{name}: overall {level:.1}, page {overall}");
    for ((hz, level), expected) in third_octaves(sound).into_iter().zip(table) {
        println!("  {hz:6.0} Hz {level:6.1} {expected:6.0} {:+.1}", level - expected);
        if (level - expected).abs() > 3.0 {
            misses.push(format!("{name}, {hz:.0} Hz: {level:.1} dB, page {expected}"));
        }
    }
    misses
}

#[test]
fn fir_v13_levels_at_a_b_c_and_in_the_bunker() {
    let mut misses = Vec::new();
    for (name, place, table, overall) in
        [("A", position_a(), &AT_A, 134.8), ("B", position_b(), &AT_B, 116.5), ("C", position_c(), &AT_C, 106.7), ("bunker", bunker(), &IN_BUNKER, 68.0)]
    {
        misses.extend(compare(name, &engine_alone(place, 30.0, |_| {}), table, overall));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Chamber pressure over rated, overall level at A, and its octaves from 31.5 Hz to 8 kHz.
const BY_PRESSURE: [(f64, f64, [f64; 9]); 7] = [
    (0.10, 119.0, [112.0, 114.0, 112.0, 111.0, 108.0, 105.0, 101.0, 98.0, 91.0]),
    (0.17, 124.0, [114.0, 119.0, 116.0, 116.0, 114.0, 111.0, 107.0, 103.0, 97.0]),
    (0.27, 127.0, [118.0, 122.0, 120.0, 119.0, 117.0, 114.0, 110.0, 106.0, 100.0]),
    (0.40, 129.0, [116.0, 121.0, 123.0, 122.0, 120.0, 117.0, 113.0, 109.0, 103.0]),
    (0.60, 132.0, [118.0, 124.0, 126.0, 126.0, 124.0, 121.0, 117.0, 113.0, 106.0]),
    (0.80, 133.0, [120.0, 125.0, 127.0, 127.0, 126.0, 123.0, 119.0, 115.0, 108.0]),
    (1.00, 135.0, [121.0, 126.0, 129.0, 129.0, 127.0, 124.0, 120.0, 116.0, 110.0]),
];

#[test]
fn fir_v13_levels_follow_the_chamber_pressure() {
    let mut misses = Vec::new();
    for (chamber, overall, octaves) in BY_PRESSURE {
        let sound = engine_alone(position_a(), 16.0, at_pressure(chamber));
        let level = decibels(rms(&sound));
        let power = spectrum(&sound);
        let measured = octaves.iter().enumerate().map(|(i, _)| {
            let middle = 1_000.0 * 10f64.powf(0.3 * (i as f64 - 5.0));
            10.0 * [-0.1, 0.0, 0.1].iter().map(|n| 10f64.powf(0.1 * third_octave(&power, middle * 10f64.powf(*n)))).sum::<f64>().log10()
        });
        let errors: Vec<f64> = measured.zip(octaves).map(|(a, b)| a - b).collect();
        println!("{:.0}%: {level:.1} dB, page {overall}, octaves off by {errors:.1?}, skewness {:.1}", 100.0 * chamber, skewness(&slope(&sound)));
        if (level - overall).abs() > 2.0 || errors.iter().any(|e| e.abs() > 3.0) {
            misses.push(format!("{chamber}: {level:.1} dB, {errors:.1?}"));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn fir_v14_crackle_has_the_pages_skewness() {
    let measure = |place, chamber: f64| skewness(&slope(&engine_alone(place, 30.0, at_pressure(chamber))));
    for (name, place, chamber, expected) in [("A", position_a(), 1.0, 9.6), ("C", position_c(), 1.0, 8.5), ("A at 10%", position_a(), 0.1, 4.7)] {
        let found = measure(place, chamber);
        println!("{name}: {found:.2}, page {expected}");
        assert!((found / expected - 1.0f64).abs() < 0.3, "{name}: {found:.1}, page {expected}");
    }
    for (name, place) in [("B", position_b()), ("bunker", bunker())] {
        let behind = measure(place, 1.0);
        println!("{name}: {behind:.2}, page 0.1");
        assert!(behind.abs() < 0.4, "{name}: {behind:.2}, page 0.1");
    }
}

#[test]
fn fir_v14_sound_takes_its_time() {
    for (place, delay) in [(position_a(), 0.176), (position_c(), 2.938)] {
        let sound = left(&render(6.0, true, |t| (steady(t, 1.0, 100.0, |e| e.plume.mass_flow = 0.0), place)));
        let roar = rms(&sound[5 * RATE as usize..]);
        let first = sound.iter().position(|p| p.abs() > 0.1 * roar).unwrap() as f64 / f64::from(RATE);
        println!("arrives after {:.3} s, page {delay}", first - 1.0);
        assert!((first - 1.0 - delay).abs() < 0.02, "arrives after {:.3} s, page {delay}", first - 1.0);
    }
}

/// Highest and lowest pressure of one firing, Pa, from its gas and its force alone.
fn push(place: Listener) -> (f64, f64) {
    let script = Script { deluge_on: 1.0e6, command: 1.0, cutoff: 6.0, deluge_off: 2.0e6, throttle: 1.0 };
    let sound = left(&render(12.0, true, |t| {
        let mut seen = script.seen(t);
        // An exhaust that stands still doesn't roar.
        let plume = helio_packets::Plume { exit_mach: 0.0, ..seen.engines[0].plume };
        seen.engines[0] = EngineFx { plume, ..EngineFx::default() };
        (seen, place)
    }));
    (sound.iter().fold(0.0, |a, b| a.max(*b)), sound.iter().fold(0.0, |a, b| a.min(*b)))
}

/// PRP-M23's push. Section 4 of the page gives it at A, and check_mission_static_firing.py at B too.
#[test]
fn the_start_pushes_and_the_shutdown_pulls() {
    for (name, place, start, stop) in [("A", position_a(), 3.8, -1.9), ("B", position_b(), 1.2, -0.5)] {
        let (most, least) = push(place);
        println!("{name}: {most:+.2} and {least:+.2} Pa, page {start:+} and {stop:+}");
        assert!((most - start).abs() < 0.1 && (least - stop).abs() < 0.1, "{name}: {most:.2} and {least:.2} Pa, page {start} and {stop}");
    }
}

#[test]
fn fir_v15_shut_valves_make_no_sound() {
    let off = |engines: bool| {
        render(3.0, true, |t| {
            let mut seen: Seen = steady(t, 100.0, 101.0, |_| {});
            if !engines {
                seen.engines.clear();
            }
            (seen, position_a())
        })
    };
    assert_eq!(off(true), off(false));
}

/// Seconds since the command and level at A, dB, from reference/first-static-firing.csv. The last three
/// are PRP-M23's formula for the page's thrust and speed at that moment, because below 7.5% of rated
/// pressure the page's own table is a shortcut that says 109, 104 and 100.
const OVER_TIME: [(f64, f64); 13] = [
    (0.8, 129.0),
    (1.0, 132.0),
    (1.3, 135.0),
    (2.0, 135.0),
    (30.5, 134.0),
    (31.0, 131.0),
    (31.3, 127.0),
    (31.6, 126.0),
    (32.0, 121.0),
    (32.4, 116.0),
    (32.8, 111.7),
    (33.0, 110.0),
    (33.1, 108.6),
];

#[test]
fn levels_follow_the_start_and_the_shutdown() {
    // A starting engine is uneven, so one tenth of a second of one firing says little. Sixteen
    // firings, each at another moment of the noise, give the level.
    const FIRINGS: u32 = 16;
    let mut powers = [0.0; OVER_TIME.len()];
    for firing in 0..FIRINGS {
        let command = 1.0 + 0.17 * f64::from(firing);
        let script = Script { deluge_on: 1.0e6, command, cutoff: command + 14.0, deluge_off: 2.0e6, throttle: 1.0 };
        let sound = left(&render(command + 18.0, true, |t| (script.seen(t), position_a())));
        for (power, (t, _)) in powers.iter_mut().zip(OVER_TIME) {
            // The page burns for 30 s, which is 16 s more of the same roar.
            let middle = command + if t < 30.0 { t } else { t - 16.0 };
            let at = |t: f64| (t * f64::from(RATE)) as usize;
            *power += rms(&sound[at(middle - 0.05)..at(middle + 0.05)]).powi(2) / f64::from(FIRINGS);
        }
    }
    let levels = powers.map(|p| decibels(p.sqrt()));
    println!("{levels:.1?}, page {OVER_TIME:?}");
    for (level, (t, expected)) in levels.into_iter().zip(OVER_TIME) {
        assert!((level - expected).abs() < 3.0, "{t} s: {level:.1} dB, page {expected}");
    }
}
