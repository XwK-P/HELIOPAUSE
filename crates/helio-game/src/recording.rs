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
        app.init_resource::<Recording>().add_systems(Startup, clear).add_systems(Update, (record.after(DeskSystems), quit));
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

/// Takes away the last take in the folder, or its pictures would fill the gaps of this one.
fn clear(desk: Res<Desk>) {
    let entries = desk.options.recorded().and_then(|folder| std::fs::read_dir(folder).ok());
    for entry in entries.into_iter().flatten().flatten() {
        if entry.file_name().to_str().is_some_and(is_ours)
            && let Err(problem) = std::fs::remove_file(entry.path())
        {
            warn!("{}: {problem}", entry.path().display());
        }
    }
}

fn is_ours(name: &str) -> bool {
    name == SOUND || name.strip_suffix(".png").is_some_and(|n| n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()))
}

fn record(desk: Res<Desk>, shown: Res<Shown>, mut recording: ResMut<Recording>, mut commands: Commands) {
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
    commands.spawn(Screenshot::primary_window()).observe(move |captured: On<ScreenshotCaptured>| {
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
    use super::is_ours;

    #[test]
    fn only_an_older_take_is_cleared() {
        assert!(is_ours("0123.png") && is_ours("sound.wav"));
        assert!(!is_ours("photo.png") && !is_ours("12345.png") && !is_ours("0123.jpg") && !is_ours("other.wav"));
    }
}
