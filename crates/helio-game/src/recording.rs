//! Saves a take as numbered pictures and its sound: slowly and complete on a computer of any speed, or live,
//! as it was on the screen.
//!
//! Not built yet: a Record key that saves a clip while playing (TOOL-04).

use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use helio_audio::Synth;

use crate::canvas::Canvas;
use crate::desk::{Desk, DeskSystems};
use crate::picture::Shown;
use crate::sound::listener;

pub const RATE: u32 = 30;
const SOUND_RATE: u32 = 48_000;
const SOUND: &str = "sound.wav";
/// Pictures that may be on their way back from the graphics card at once.
const MOST_WAITING: usize = 8;

pub struct RecordingPlugin;

impl Plugin for RecordingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Recording>().add_systems(Update, (record.after(DeskSystems), quit));
    }
}

#[derive(Resource, Default)]
pub struct Recording {
    asked: usize,
    saved: Arc<AtomicUsize>,
    /// Number of the last picture asked for, in thirtieths of a second.
    last: Option<u32>,
    synth: Option<Synth>,
    /// Seconds heard so far, and the samples made for them.
    clock: f64,
    rendered: u64,
    sound: Vec<f32>,
}

/// Steps a live take by whole pictures, whatever the game's own rate is, so that the camera moves as evenly in the clip
/// as it did for the eye. In between, the game draws the same moment again.
#[derive(Default)]
pub struct Beat {
    /// Time that has passed on the clock and not in the take yet, s.
    owed: f32,
}

/// A hitch up to this long, s, is made up for one picture at a time. After a longer one the clip leaves pictures out.
const LONGEST_HITCH: f32 = 0.2;

impl Beat {
    /// The next step of a take, `passed` seconds after the last one.
    pub fn step(&mut self, passed: f32) -> f32 {
        let picture = 1.0 / RATE as f32;
        self.owed += passed;
        let late = (self.owed * RATE as f32 + 0.01).floor();
        let step = if self.owed > LONGEST_HITCH { late } else { late.min(1.0) } * picture;
        self.owed = (self.owed - step).max(0.0);
        step
    }
}

/// A folder with pictures of another take would mix the two, and nothing there is ever written over.
pub fn check(folder: &str) -> Result<(), String> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    match entries.map(|e| e.file_name()).find(|name| name.to_str().is_some_and(would_write)) {
        Some(name) => Err(format!("{folder} already holds {}. Name another folder for this take.", name.display())),
        None => Ok(()),
    }
}

fn would_write(name: &str) -> bool {
    name == SOUND || name.strip_suffix(".png").is_some_and(|n| n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()))
}

fn record(desk: Res<Desk>, shown: Res<Shown>, canvas: Res<Canvas>, mut recording: ResMut<Recording>, mut commands: Commands) {
    let (Some(folder), Some(take), true) = (desk.options.recorded(), desk.session.take(), desk.ready) else {
        return;
    };
    if shown.dt == 0.0 {
        return;
    }
    let recording = &mut *recording;
    let heard = recording.listen(&shown, &desk);
    if take.time < 0.0 {
        return;
    }
    recording.sound.extend(heard);
    // A live picture that comes late leaves a gap in the numbers.
    let number = (take.time * RATE as f32 + 0.01) as u32;
    if recording.last.is_some_and(|last| number <= last) {
        return;
    }
    recording.last = Some(number);
    recording.asked += 1;
    let path = PathBuf::from(folder).join(format!("{number:04}.png"));
    let saved = recording.saved.clone();
    commands.spawn(Screenshot(canvas.0.clone())).observe(move |captured: On<ScreenshotCaptured>| {
        let (image, path, saved) = (captured.image.clone(), path.clone(), saved.clone());
        // Packing a picture takes longer than drawing it, so the game doesn't wait for that.
        std::thread::spawn(move || {
            if let Err(problem) = save(image, &path) {
                error!("{}: {problem}", path.display());
            }
            saved.fetch_add(1, Ordering::Release);
        });
    });
}

impl Recording {
    /// The sound of the time that has passed since the last call.
    fn listen(&mut self, shown: &Shown, desk: &Desk) -> Vec<f32> {
        let synth = self.synth.get_or_insert_with(|| Synth::new(SOUND_RATE));
        synth.set_scene(&shown.seen, &listener(shown, desk), f64::from(shown.dt));
        self.clock += f64::from(shown.dt);
        let due = (self.clock * f64::from(SOUND_RATE)).round() as u64;
        let mut heard = vec![0.0; (due - self.rendered) as usize * 2];
        self.rendered = due;
        synth.render(&mut heard);
        heard
    }

    /// The scene waits until earlier pictures have been saved.
    pub fn is_behind(&self) -> bool {
        self.asked - self.saved.load(Ordering::Acquire) >= MOST_WAITING
    }
}

fn quit(desk: Res<Desk>, recording: Res<Recording>, mut exit: MessageWriter<AppExit>) {
    let (Some(folder), None, true) = (desk.options.recorded(), desk.session.take(), recording.asked > 0) else {
        return;
    };
    if recording.saved.load(Ordering::Acquire) == recording.asked {
        let sound = Path::new(folder).join(SOUND);
        exit.write(match wav(&sound, &recording.sound) {
            Ok(()) => AppExit::Success,
            Err(problem) => {
                error!("{}: {problem}", sound.display());
                AppExit::error()
            }
        });
        info!("saved {} pictures and their sound in {folder}", recording.asked);
    }
}

fn save(image: Image, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let (width, height) = (image.width(), image.height());
    let mut pixels = image.data.ok_or("an empty picture")?;
    let swapped = match image.texture_descriptor.format.remove_srgb_suffix() {
        TextureFormat::Rgba8Unorm => false,
        TextureFormat::Bgra8Unorm => true,
        other => return Err(format!("pictures of kind {other:?} can't be saved").into()),
    };
    for pixel in pixels.as_chunks_mut::<4>().0 {
        if swapped {
            pixel.swap(0, 2);
        }
        pixel[3] = 255;
    }
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), width, height);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder.write_header()?.write_image_data(&pixels)?;
    Ok(())
}

/// Two channels of 16 bits.
fn wav(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let bytes = (samples.len() * 2) as u32;
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    for half in [1, 2] {
        out.write_all(&u16::to_le_bytes(half))?;
    }
    out.write_all(&SOUND_RATE.to_le_bytes())?;
    out.write_all(&(SOUND_RATE * 4).to_le_bytes())?;
    for half in [4, 16] {
        out.write_all(&u16::to_le_bytes(half))?;
    }
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    for s in samples {
        out.write_all(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_take_leaves_no_picture_out() {
        let one = 1.0 / RATE as f32;
        for rate in [35.0, 41.0, 50.0, 60.0, 93.0] {
            let (mut beat, mut at) = (Beat::default(), 0.0);
            for frame in 0..(10.0 * rate) as u32 {
                // Every second or so the computer is busy with something else.
                let passed = if frame % 60 == 59 { 0.1 } else { 1.0 / rate };
                let step = beat.step(passed);
                assert!(step == 0.0 || (step - one).abs() < 1e-6, "{rate} a second: a step of {step} s");
                at += step - passed;
            }
            assert!(at.abs() < 0.2, "{rate} a second: {at} s behind");
        }
    }

    #[test]
    fn a_live_take_on_a_slow_computer_keeps_to_the_clock() {
        let mut beat = Beat::default();
        let at: f32 = (0..100).map(|_| beat.step(0.1)).sum();
        assert!((at - 10.0).abs() < 0.25, "{at} s after 10");
    }

    #[test]
    fn an_older_take_is_never_written_over() {
        let folder = std::env::temp_dir().join(format!("heliopause-take-{}", std::process::id()));
        let name = folder.to_str().unwrap();
        assert_eq!(check(name), Ok(()));
        for (file, taken) in [("photo.png", false), ("12345.png", false), ("0123.jpg", false), ("0123.png", true), ("sound.wav", true)] {
            create_dir_all(&folder).unwrap();
            std::fs::write(folder.join(file), "").unwrap();
            assert_eq!(check(name).is_err(), taken, "{file}");
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }
}
