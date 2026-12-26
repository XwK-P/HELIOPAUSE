//! What the synthesizer promises whatever it is told.

mod common;

use common::script::Script;
use common::*;
use helio_audio::{Listener, Range, Synth, scene_link};
use helio_seen::{EnginePhase, Seen};

/// Cheap repeatable numbers, among them the worst ones.
struct Awkward(u64);

impl Awkward {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let x = (self.0 >> 33) as f64 / f64::from(1u32 << 31);
        match (self.0 >> 40) % 11 {
            0 => f64::NAN,
            1 => f64::INFINITY,
            2 => f64::NEG_INFINITY,
            3 => -1.0e300,
            4 => 1.0e300,
            5 => 0.0,
            6 => 1.0e6 * x,
            _ => x,
        }
    }
}

fn nonsense(chance: &mut Awkward) -> (Seen, Listener) {
    let mut seen = Script::default().seen(20.0);
    let phases = [EnginePhase::Off, EnginePhase::Ignition, EnginePhase::Spool, EnginePhase::Mainstage, EnginePhase::Shutdown];
    for engine in &mut seen.engines {
        engine.phase = phases[(chance.next().abs().min(1.0) * 4.0) as usize % 5];
        engine.chamber = chance.next();
        engine.shaft_speed = chance.next();
        engine.igniter = chance.next();
        engine.lazy_flow = chance.next();
        engine.plume.exit_radius = chance.next();
        engine.plume.exit_velocity = 2_000.0 * chance.next();
        engine.plume.thrust = 1.0e5 * chance.next();
        engine.plume.mass_flow = chance.next();
        engine.plume.exit_pressure = chance.next();
    }
    seen.stand.deluge_flow = 200.0 * chance.next();
    seen.stand.tank_vent = chance.next();
    seen.air.pressure = 1.0e5 * chance.next();
    seen.air.temperature = 288.0 * chance.next();
    seen.air.relative_humidity = chance.next();
    seen.air.wind = [chance.next(), chance.next()];
    let listener = Listener {
        position: [100.0 * chance.next(), chance.next(), 100.0 * chance.next()],
        right: [chance.next(), chance.next(), chance.next()],
        indoors: chance.next() as f32,
    };
    (seen, listener)
}

#[test]
fn any_input_gives_finite_samples_under_full_scale() {
    for (seed, rate) in [(1, 48_000), (2, 44_100), (3, 96_000), (4, 192_000), (5, 1)] {
        let mut chance = Awkward(seed);
        let mut synth = Synth::new(rate);
        let mut block = [0.0f32; 734];
        for frame in 0..3_000 {
            if frame % 3 != 2 {
                let (seen, listener) = nonsense(&mut chance);
                synth.range = [Range::Wide, Range::Medium, Range::Narrow][frame % 3];
                synth.set_scene(&seen, &listener, chance.next());
            }
            synth.render(&mut block);
            assert!(block.iter().all(|x| x.is_finite() && x.abs() < 0.9), "frame {frame} at {rate} Hz");
        }
    }
}

#[test]
fn the_size_of_audio_blocks_changes_nothing() {
    let script = Script { deluge_on: 0.0, command: 0.1, cutoff: 1.6, deluge_off: 2.0, throttle: 1.0 };
    let play = |sizes: &[usize]| {
        let mut synth = Synth::new(RATE);
        let mut samples = Vec::new();
        let mut size = sizes.iter().cycle();
        for frame in 0..150 {
            // A cut, so that crossfades are covered too.
            let place = if frame < 70 { position_a() } else { position_b() };
            synth.set_scene(&script.seen(f64::from(frame) * FRAME), &place, FRAME);
            let mut left = 1_600;
            while left > 0 {
                let count = (2 * size.next().unwrap()).min(left);
                let mut block = vec![0.0; count];
                synth.render(&mut block);
                samples.extend(block);
                left -= count;
            }
        }
        samples
    };
    let whole = play(&[800]);
    assert!(whole == play(&[1]) && whole == play(&[64]) && whole == play(&[17, 256, 3, 511]));
}

#[test]
fn the_link_carries_the_same_sound_as_direct_calls() {
    let script = Script { deluge_on: 0.0, command: 0.1, cutoff: 1.6, deluge_off: 2.0, throttle: 1.0 };
    let (mut sender, mut receiver) = scene_link();
    let (mut direct, mut linked) = (Synth::new(RATE), Synth::new(RATE));
    for frame in 0..120 {
        let seen = script.seen(f64::from(frame) * FRAME);
        direct.set_scene(&seen, &position_a(), FRAME);
        assert!(sender.send(&seen, &position_a(), FRAME));
        let (mut a, mut b) = ([0.0; 1_600], [0.0; 1_600]);
        direct.render(&mut a);
        linked.receive(&mut receiver);
        linked.render(&mut b);
        assert_eq!(a, b);
    }
}

#[test]
fn vacuum_is_silent() {
    let sound = render(3.0, false, |t| {
        let mut seen = Script { command: 0.2, ..Script::default() }.seen(t);
        seen.air.pressure = 0.0;
        (seen, position_a())
    });
    assert!(sound.iter().all(|x| x.abs() < 1.0e-6));
}

#[test]
fn with_the_engine_off_only_the_night_is_left() {
    let sound = render(12.0, true, |t| (steady(t, 100.0, 101.0, |_| {}), position_a()));
    let level = decibels(rms(&left(between(&sound, 2.0, 12.0))));
    assert!((25.0..42.0).contains(&level), "{level:.1} dB");
}

/// Largest jump in the slope between neighboring samples. A click is one large jump.
fn roughest(x: &[f64]) -> f64 {
    x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f64::max)
}

#[test]
fn sudden_parameters_make_no_clicks() {
    type Change = fn(&mut Seen, &mut Listener);
    let changes: [(&str, Change); 5] = [
        ("vent", |s, _| s.stand.tank_vent = 0.5),
        ("water", |s, _| s.stand.deluge_flow = 300.0),
        ("walk", |_, l| l.position[0] -= 9.0),
        ("cut", |_, l| l.position = [-300.0, 2.0, 40.0]),
        ("turn", |_, l| l.right = [-1.0, 0.0, 0.0]),
    ];
    for (name, change) in changes {
        let sound = left(&render(6.0, true, |t| {
            let mut seen = steady(t, 100.0, 101.0, |_| {});
            seen.stand.tank_vent = 0.05;
            seen.stand.deluge_flow = 100.0;
            let mut place = position_a();
            if t >= 3.0 {
                change(&mut seen, &mut place);
            }
            (seen, place)
        }));
        let part = |from: f64, to: f64| roughest(&sound[(from * 48_000.0) as usize..(to * 48_000.0) as usize]);
        let usual = part(1.0, 2.9).max(part(4.0, 6.0));
        let change = part(2.95, 3.5);
        assert!(change < 1.35 * usual, "{name}: {change:.2e} against {usual:.2e}");
    }
}

/// Two seconds of full thrust, then two of the quiet night of a new scene.
fn into_the_next_scene(first: Listener, then: Listener) -> Vec<f64> {
    let mut synth = Synth::new(RATE);
    let mut samples = Vec::new();
    for frame in 0..240 {
        let (seen, place) = if frame < 120 { (Script::default().seen(20.0), first) } else { (steady(0.0, 1.0, 2.0, |_| {}), then) };
        synth.scene = 7 + frame / 120;
        synth.set_scene(&seen, &place, FRAME);
        let mut block = [0.0; 1_600];
        synth.render(&mut block);
        samples.extend(block);
    }
    left(&samples)
}

#[test]
fn a_new_scene_fades_in_after_the_last_one() {
    let bunker = Listener { indoors: 1.0, ..position_b() };
    // At C a roar that was still on its way would be heard for three more seconds.
    for (name, first, then) in [("A to C", position_a(), position_c()), ("bunker to bunker", bunker, bunker)] {
        let sound = into_the_next_scene(first, then);
        let part = |from: f64, to: f64| &sound[(from * 48_000.0) as usize..(to * 48_000.0) as usize];
        let peak = |x: &[f64]| x.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        let steepest = |x: &[f64]| peak(&slope(x));
        assert!(peak(part(0.0, 0.002)) < 0.1 * peak(part(1.0, 2.0)), "{name}: the first sound fades in");
        assert!(peak(part(2.0, 2.01)) > 0.3 * peak(part(1.0, 2.0)), "{name}: the roar isn't cut off");
        let (roar, change) = (steepest(part(1.0, 2.0)), steepest(part(2.0, 2.1)));
        assert!(change <= roar, "{name}: a step of {change:.3} where the roar has {roar:.3}");
        let (after, night) = (decibels(rms(part(2.07, 2.5))), decibels(rms(part(3.0, 4.0))));
        println!("{name}: steps of {roar:.3} and {change:.3}; right after {after:.1} dB, later {night:.1} dB");
        assert!((after - night).abs() < 3.0, "{name}: {after:.1} dB right after, {night:.1} dB later");
    }
}

#[test]
fn muted_is_silent_and_comes_back_without_a_step() {
    let mut synth = Synth::new(RATE);
    let mut samples = Vec::new();
    for frame in 0..180 {
        synth.muted = (60..120).contains(&frame);
        synth.set_scene(&Script::default().seen(20.0), &position_a(), FRAME);
        let mut block = [0.0; 1_600];
        synth.render(&mut block);
        samples.extend(block);
    }
    let sound = left(&samples);
    let part = |from: f64, to: f64| &sound[(from * 48_000.0) as usize..(to * 48_000.0) as usize];
    assert!(part(1.04, 1.99).iter().all(|x| *x == 0.0));
    let peak = |x: &[f64]| x.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    let steepest = |x: &[f64]| peak(&slope(x));
    // The roar's own steps are as large as a cut, so look at how it fades as well.
    let roar = peak(part(0.3, 1.0));
    assert!(peak(part(1.0, 1.01)) > 0.3 * roar, "the roar is cut off");
    assert!(peak(part(2.0, 2.002)) < 0.1 * roar, "the roar comes back at once");
    assert!(steepest(part(1.0, 1.04)).max(steepest(part(1.99, 2.04))) <= steepest(part(0.3, 1.0)));
    assert!(rms(part(2.1, 3.0)) > 0.05);
}

#[test]
fn a_sound_that_begins_in_the_middle_of_a_burn_has_no_start() {
    // Nothing but the push of gas and force, and the thump of a light-up if there were one.
    let sound = render(4.0, true, |t| {
        let quiet = |e: &mut helio_seen::EngineFx| (e.plume.exit_mach, e.shaft_speed, e.turbine_exhaust) = (0.0, 0.0, 0.0);
        (steady(t, 0.0, 100.0, quiet), position_a())
    });
    let most = sound.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    println!("{most:.3} Pa");
    assert!(most < 0.1, "{most} Pa");
}

/// Seconds this thread has spent computing. Other programs on a shared computer do not count.
fn spent(since: std::time::Instant) -> f64 {
    let nanoseconds = std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|text| text.split_whitespace().next()?.parse::<f64>().ok());
    nanoseconds.map_or(since.elapsed().as_secs_f64(), |n| n * 1.0e-9)
}

#[test]
fn costs_under_a_tenth_of_one_core() {
    let script = Script::default();
    let mut synth = Synth::new(RATE);
    let mut block = [0.0f32; 1_600];
    let clock = std::time::Instant::now();
    let mut best = f64::MAX;
    for half_second in 0..24 {
        let started = spent(clock);
        for frame in 30 * half_second..30 * (half_second + 1) {
            synth.set_scene(&script.seen(12.0 + f64::from(frame) * FRAME), &position_a(), FRAME);
            synth.render(&mut block);
        }
        best = best.min(spent(clock) - started);
    }
    let share = best / 0.5;
    println!("{:.2}% of one core", 100.0 * share);
    assert!(cfg!(debug_assertions) || share < 0.10, "{:.1}% of one core", 100.0 * share);
}
