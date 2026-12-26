//! The sound checks AUD-01 to AUD-09 of the direction sheet for the night engine firing.
//!
//! AUD-02 and AUD-03, levels and spectrum against PRP-M23, are in `sound_model.rs`.

mod common;

use common::script::{Script, TAKE, TAKE_SECONDS, flown};
use common::*;
use helio_audio::{Listener, Range};

/// Speed of sound at 15 °C, m/s.
const SOUND: f64 = 340.4;

#[test]
fn aud_01_roar_arrives_and_stops_at_distance_over_sound_speed() {
    for (place, distance) in [(position_a(), 60.0), (position_b(), 150.0), (position_c(), 1_000.0)] {
        // No flow of gas, because one that stops within a frame would suck at the air and hide the end.
        let (on, off) = (1.0, 3.0);
        let sound = left(&render(8.0, true, |t| (steady(t, on, off, |e| e.plume.mass_flow = 0.0), place)));
        let roar = rms(&sound[(5 * RATE as usize)..(5 * RATE as usize + 4_800)]).max(rms(&sound[2 * RATE as usize..3 * RATE as usize]));
        let first = sound.iter().position(|p| p.abs() > 0.2 * roar).unwrap() as f64 / f64::from(RATE);
        let last = sound.iter().rposition(|p| p.abs() > 0.9 * roar).unwrap() as f64 / f64::from(RATE);
        let delay = distance / SOUND;
        // One video frame of ramp and one audio block of 1,024 samples.
        println!("{distance} m: arrives {:.3} s and falls {:.3} s after, expected {delay:.3}", first - on, last - off);
        assert!((first - on - delay).abs() < 0.038, "{distance} m: first sound {:.3} s after, expected {delay:.3}", first - on);
        assert!((last - off - delay).abs() < 0.038, "{distance} m: last sound {:.3} s after, expected {delay:.3}", last - off);
    }
}

#[test]
fn aud_04_crackle_is_sudden_pressure_rises_at_full_thrust_only() {
    let measure = |throttle: f64, place: Listener| {
        let script = Script { throttle, ..Script::default() };
        let sound = left(&render(16.0, true, |_| (script.seen(20.0), place)));
        let sound = &sound[RATE as usize..];
        (skewness(sound), skewness(&slope(sound)))
    };
    let (pressure, rises) = measure(1.0, position_a());
    assert!(rises > 3.0, "skewness of the pressure's rate of change {rises:.2}, wanted above 3");
    assert!(pressure > 0.3, "skewness of the pressure {pressure:.2}, wanted above 0.3");
    // At a twentieth of the pressure the exhaust is slower than 1.4 times sound, where PRP-M23's crackle ends.
    let (_, low) = measure(0.05, position_a());
    assert!(low < 1.0, "at a twentieth of the pressure {low:.2}, wanted under 1");
    let (_, upstream) = measure(1.0, position_b());
    assert!(upstream < 0.5 * rises, "crackle belongs downstream: {upstream:.2} at 120 degrees");
}

/// How strong 1 kHz is in the 20 ms around a moment.
fn tone(sound: &[f64], t: f64) -> f64 {
    let from = ((t - 0.01) * f64::from(RATE)) as usize;
    let turn = |i: usize| std::f64::consts::TAU * 1_000.0 * i as f64 / f64::from(RATE);
    let (sin, cos) =
        sound[from..from + RATE as usize / 50].iter().enumerate().fold((0.0, 0.0), |(s, c), (i, x)| (s + x * turn(i).sin(), c + x * turn(i).cos()));
    sin.hypot(cos)
}

#[test]
fn aud_05_a_flying_camera_bends_no_pitch() {
    // The pump's blade tone, seven per turn of a 166 Hz shaft, set to 1 kHz. It starts before the
    // move and stops after it.
    let pitch = 1_000.0 / (7.0 * 166.0);
    let (on, off) = (1.0, 9.0);
    let sound = left(&render(10.0, true, |t| {
        let distance = 1_000.0 - 940.0 * ((t - 5.0) / 3.0).clamp(0.0, 1.0);
        let seen = steady(t, 0.0, 100.0, |engine| {
            engine.plume.thrust = 0.0;
            engine.chamber = 0.0;
            engine.shaft_speed = if (on..off).contains(&t) { pitch } else { 0.0 };
        });
        (seen, listener(distance, 75.0, 3.0))
    }));
    for start in [6.0, 6.5, 7.0, 7.5] {
        let from = (start * f64::from(RATE)) as usize;
        let power = spectrum(&sound[from..from + 16_384]);
        let bin = (250..450).max_by(|a, b| power[*a].total_cmp(&power[*b])).unwrap();
        assert!((bin_hz(bin) - 1_000.0).abs() < 5.0, "{start} s: {} Hz", bin_hz(bin));
    }
    // The delay is right at both ends of the move, within a video frame and an audio block.
    let steps = |from: f64, to: f64| (0..((to - from) / 0.002) as u32).map(move |i| from + 0.002 * f64::from(i));
    let usual = |from: f64, to: f64| steps(from, to).map(|t| tone(&sound, t)).sum::<f64>() / steps(from, to).count() as f64;
    let first = steps(0.1, 4.9).find(|t| tone(&sound, *t) > 0.5 * usual(4.1, 4.9)).unwrap() - on;
    let last = steps(8.5, 9.9).rfind(|t| tone(&sound, *t) > 0.5 * usual(8.3, 8.9)).unwrap() - off;
    println!("heard {first:.3} s late at 1,000 m, {last:.3} s at 60 m");
    assert!((first - 1_000.0 / SOUND).abs() < 0.038, "{first:.3} s late at 1,000 m");
    assert!((last - 60.0 / SOUND).abs() < 0.038, "{last:.3} s late at 60 m");
}

#[test]
fn aud_06_true_peak_stays_under_minus_1_db() {
    for range in [Range::Wide, Range::Medium, Range::Narrow] {
        let mut sounds = vec![render_for(range, TAKE_SECONDS, |t| (TAKE.seen(t), flown(t)))];
        for place in [listener(10.0, 60.0, 1.7), position_a(), position_c()] {
            sounds.push(render_for(range, 36.0, |t| (Script::default().seen(t), place)));
        }
        let peaks: Vec<f64> = sounds.iter().map(|sound| true_peak(sound)).collect();
        println!("{range:?}: {peaks:.2?} dBTP");
        assert!(peaks.iter().all(|peak| *peak <= -1.0), "{range:?}: {peaks:.2?} dBTP");
    }
}

#[test]
fn aud_07_the_night_returns_8_to_15_seconds_after_shutdown() {
    let script = Script { deluge_off: 26.0, ..Script::default() };
    for (place, delay) in [(position_a(), 0.2), (position_c(), 2.9)] {
        let sound = render(44.0, false, |t| (script.seen(t), place));
        let pressure = render(44.0, true, |t| (script.seen(t), place));
        // What the ear adds, which leaves out the flame, the vent and whatever else still sounds.
        let gain = |from: f64| loudness(between(&sound, from, from + 1.5)) - loudness(between(&pressure, from, from + 1.5));
        let over = script.cutoff + delay;
        let (rested, soon, late) = (gain(0.4), gain(over + 6.3), gain(over + 13.5));
        println!("7 s after the cutoff the ear hears {:.1} dB less than at night, after 14 s {:.1} dB", rested - soon, rested - late);
        assert!(rested - soon > 3.0, "back too early: {:.1} dB less after 7 s", rested - soon);
        assert!((rested - late).abs() < 3.0, "{:.1} dB less after 14 s", rested - late);
        let night = loudness(between(&sound, 0.6, 1.9));
        let after = |t: f64| loudness(between(&sound, script.cutoff + delay + t - 0.75, script.cutoff + delay + t + 0.75));
        let back = after(14.2);
        assert!((back - night).abs() < 3.0, "15 s after, {back:.1} LUFS against {night:.1}");
        let roar = loudness(between(&sound, script.cutoff - 5.0, script.cutoff - 1.0));
        println!("night {night:.1}, back {back:.1}, roar {roar:.1} LUFS");
    }
}

#[test]
fn aud_08_nothing_of_the_engine_is_heard_before_it_arrives() {
    let script = Script::default();
    let fired = render(12.3, true, |t| (script.seen(t), position_c()));
    let idle = render(12.3, true, |t| {
        let mut seen = script.seen(t);
        if t >= script.first_flame() {
            seen.engines[0] = script.engine(script.command - 0.1);
        }
        (seen, position_c())
    });
    let (from, to) = (script.first_flame(), script.first_flame() + 2.9);
    for (a, b) in between(&fired, from, to).iter().zip(between(&idle, from, to)) {
        assert!((a - b).abs() < 1.0e-6);
    }
}

#[test]
fn aud_09_pitch_and_loudness_follow_the_engine() {
    let measure = |change: &dyn Fn(&mut helio_seen::EngineFx)| {
        let sound = left(&render(24.0, true, |t| (steady(t, 0.0, 100.0, change), position_a())));
        let sound = &sound[RATE as usize..];
        (balance(&third_octaves(sound)), decibels(rms(sound)))
    };
    let (pitch, level) = measure(&|_| {});
    let (half_pitch, _) = measure(&|e| {
        e.plume.exit_radius *= 0.5;
        e.plume.separation_radius *= 0.5;
    });
    let octaves = (half_pitch / pitch).log2();
    assert!((octaves - 1.0).abs() < 0.33, "half the diameter moves the strongest bands by {octaves:.2} octaves");
    let (_, loud) = measure(&|e| {
        e.plume.thrust *= 2.0;
        e.plume.mass_flow *= 2.0;
    });
    assert!((loud - level - 3.0).abs() < 1.0, "twice the thrust adds {:.1} dB", loud - level);
}

/// The middle of the strongest bands, which chance moves less than the single strongest one.
fn balance(bands: &[(f64, f64)]) -> f64 {
    let top = bands.iter().map(|b| b.1).fold(f64::MIN, f64::max);
    let near = bands.iter().filter(|b| b.1 > top - 4.0).map(|b| (b.0.ln(), 10f64.powf(0.1 * b.1)));
    let (sum, weight) = near.fold((0.0, 0.0), |(s, w), (ln, p)| (s + ln * p, w + p));
    (sum / weight).exp()
}

#[test]
fn the_loudest_seconds_of_the_roar_sit_near_minus_12_lufs_and_the_night_35_to_40_below() {
    let script = Script { deluge_on: 100.0, ..Script::default() };
    let sound = render(24.0, false, |t| (script.seen(t), position_a()));
    let loudest = (11..21).map(|t| loudness(between(&sound, f64::from(t), f64::from(t) + 3.0))).fold(f64::MIN, f64::max);
    assert!((loudest + 12.0).abs() < 1.0, "{loudest:.1} LUFS");
    let far = render(3.0, false, |t| (steady(t, 100.0, 101.0, |_| {}), position_c()));
    let night = loudness(between(&far, 1.0, 3.0));
    assert!((35.0..41.0).contains(&(loudest - night)), "roar {loudest:.1}, night {night:.1} LUFS");
}

#[test]
fn both_speakers_push_together_below_200_hz() {
    let bunker = Listener { indoors: 1.0, ..position_b() };
    for (name, place) in [("A", position_a()), ("bunker", bunker)] {
        let sound = render(16.0, true, |_| (Script::default().seen(20.0), place));
        let sound = between(&sound, 1.0, 16.0);
        let (left, right) = (left(sound), left(&sound[1..]));
        let sum: Vec<f64> = left.iter().zip(&right).map(|(l, r)| 0.5 * (l + r)).collect();
        for ((one, other), both) in third_octaves(&left).iter().zip(third_octaves(&right)).zip(third_octaves(&sum)) {
            let lost = 0.5 * (one.1 + other.1) - both.1;
            assert!(one.0 > 170.0 || lost < 0.5, "{name}: mono loses {lost:.2} dB at {:.0} Hz", one.0);
        }
    }
}

#[test]
fn the_roar_survives_small_speakers_and_mono() {
    let sound = render(22.0, false, |t| (Script::default().seen(t), position_a()));
    let sound = between(&sound, 11.0, 21.0);
    let whole = loudness(sound);
    let mono: Vec<f32> = sound.chunks(2).flat_map(|f| [0.5 * (f[0] + f[1]); 2]).collect();
    // One pole at 200 Hz twice, as gentle as a laptop's speakers.
    let (mut slow, mut slower) = ([0.0f32; 2], [0.0f32; 2]);
    let keep = 1.0 - (-std::f32::consts::TAU * 200.0 / RATE as f32).exp();
    let small: Vec<f32> = mono
        .iter()
        .enumerate()
        .map(|(i, x)| {
            slow[i % 2] += keep * (x - slow[i % 2]);
            let high = x - slow[i % 2];
            slower[i % 2] += keep * (high - slower[i % 2]);
            high - slower[i % 2]
        })
        .collect();
    assert!(whole - loudness(&mono) < 1.5, "mono loses {:.1} LU", whole - loudness(&mono));
    assert!(whole - loudness(&small) < 7.0, "small speakers lose {:.1} LU", whole - loudness(&small));
}
