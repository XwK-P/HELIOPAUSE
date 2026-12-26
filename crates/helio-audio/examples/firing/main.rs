//! Renders one scripted test firing to a WAV file.
//!
//! `cargo run --release -p helio-audio --example firing -- out/firing.wav --distance 60`
//!
//! `--distance` takes 10, 60, 150 or 1000 m: a close camera, position A, position B inside the
//! bunker (`--outdoors` for its roof) and position C. `--take` renders the 20-second take instead,
//! `--range wide|medium|narrow` sets the listening range, and `--pressure` writes pascals.

mod script;
mod wav;

use std::path::PathBuf;
use std::time::Instant;

use helio_audio::{Listener, Range, Synth};
use script::Script;

const RATE: u32 = 48_000;
const FRAMES_PER_SECOND: u32 = 60;

struct Options {
    path: PathBuf,
    distance: f64,
    outdoors: bool,
    take: bool,
    pressure: bool,
    range: Range,
}

fn options() -> Result<Options, String> {
    let mut options = Options {
        path: PathBuf::from("out/firing.wav"),
        distance: 60.0,
        outdoors: false,
        take: false,
        pressure: false,
        range: Range::Medium,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--distance" => {
                let value = args.next().ok_or("--distance needs a number")?;
                options.distance = value.parse().map_err(|_| format!("not a distance: {value}"))?;
            }
            "--range" => {
                options.range = match args.next().as_deref() {
                    Some("wide") => Range::Wide,
                    Some("medium") => Range::Medium,
                    Some("narrow") => Range::Narrow,
                    _ => return Err("--range needs wide, medium or narrow".into()),
                }
            }
            "--outdoors" => options.outdoors = true,
            "--take" => options.take = true,
            "--pressure" => options.pressure = true,
            path if !path.starts_with("--") => options.path = PathBuf::from(path),
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

/// A listener who faces the stand, `degrees` off the exhaust's direction.
fn listener(distance: f64, degrees: f64, height: f64, indoors: f32) -> Listener {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Listener { position: [distance * cos, height, distance * sin], right: [sin, 0.0, -cos], indoors }
}

fn still(options: &Options) -> Listener {
    match options.distance {
        d if (100.0..500.0).contains(&d) => listener(d, 120.0, 1.7, if options.outdoors { 0.0 } else { 1.0 }),
        d if d >= 500.0 => listener(d, 75.0, 12.0, 0.0),
        d => listener(d, 60.0, 1.7, 0.0),
    }
}

/// The take: from position C to position A in one smooth push between 8 and 11 s.
fn flown(t: f64) -> Listener {
    let x = ((t - 8.0) / 3.0).clamp(0.0, 1.0);
    let x = x * x * x * (x * (6.0 * x - 15.0) + 10.0);
    let distance = 1_000.0 * (60.0f64 / 1_000.0).powf(0.35 * x) * (1.0 - x) + 60.0 * x;
    listener(distance, 75.0 - 15.0 * x, 12.0 - 10.3 * x, 0.0)
}

fn main() -> Result<(), String> {
    let options = options()?;
    let take = Script { deluge_on: -10.0, igniter: 2.4, first_flame: 3.0, cutoff: 17.0, deluge_off: 22.0, throttle: 1.0 };
    let script = if options.take { take } else { Script::default() };
    let seconds = if options.take { 26.0 } else { 35.0 + options.distance / 340.0 };
    let mut synth = Synth::new(RATE);
    synth.range = options.range;
    let per_frame = (2 * RATE / FRAMES_PER_SECOND) as usize;
    let mut samples = vec![0.0f32; (seconds * f64::from(FRAMES_PER_SECOND)) as usize * per_frame];
    let started = Instant::now();
    for (frame, block) in samples.chunks_mut(per_frame).enumerate() {
        let dt = 1.0 / f64::from(FRAMES_PER_SECOND);
        let t = frame as f64 * dt;
        let listener = if options.take { flown(t) } else { still(&options) };
        synth.set_scene(&script.seen(t), &listener, dt);
        if options.pressure { synth.render_pressure(block) } else { synth.render(block) }
    }
    let spent = started.elapsed().as_secs_f64();
    wav::write(&options.path, &samples, RATE, options.pressure).map_err(|e| e.to_string())?;
    println!("{}: {seconds:.1} s of sound in {spent:.3} s, {:.2}% of one core", options.path.display(), 100.0 * spent / seconds);
    Ok(())
}
