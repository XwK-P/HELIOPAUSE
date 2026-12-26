//! Saves a take picture by picture at a fixed rate, with its sound, on a computer of any speed.
//!
//! Not built yet: a Record key that saves a clip while playing (TOOL-04).

use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use helio_audio::Synth;

use crate::desk::{Desk, DeskSystems};
use crate::picture::Shown;
use crate::sound::listener;

pub const RATE: u32 = 30;
const SOUND_RATE: u32 = 48_000;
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
    saved: usize,
    synth: Option<Synth>,
    sound: Vec<f32>,
}

fn record(desk: Res<Desk>, shown: Res<Shown>, mut recording: ResMut<Recording>, mut commands: Commands) {
    let (Some(folder), Some(take), true) = (&desk.options.save_frames, desk.session.take(), desk.ready) else {
        return;
    };
    if shown.dt == 0.0 {
        return;
    }
    let recording = &mut *recording;
    let synth = recording.synth.get_or_insert_with(|| Synth::new(SOUND_RATE));
    synth.set_scene(&shown.seen, &listener(&shown, &desk), f64::from(shown.dt));
    let mut heard = vec![0.0; (SOUND_RATE / RATE * 2) as usize];
    synth.render(&mut heard);
    if take.time < 0.0 {
        return;
    }
    recording.sound.extend(heard);
    let path = PathBuf::from(folder).join(format!("{:04}.png", recording.asked));
    recording.asked += 1;
    commands.spawn(Screenshot::primary_window()).observe(move |captured: On<ScreenshotCaptured>, mut recording: ResMut<Recording>| {
        if let Err(problem) = save(&captured.image, &path) {
            error!("{}: {problem}", path.display());
        }
        recording.saved += 1;
    });
}

impl Recording {
    /// The scene waits until earlier pictures have come back.
    pub fn is_behind(&self) -> bool {
        self.asked - self.saved >= MOST_WAITING
    }
}

fn quit(desk: Res<Desk>, recording: Res<Recording>, mut exit: MessageWriter<AppExit>) {
    let (Some(folder), None, true) = (&desk.options.save_frames, desk.session.take(), recording.asked > 0) else {
        return;
    };
    if recording.saved == recording.asked {
        let sound = Path::new(folder).join("sound.wav");
        exit.write(match wav(&sound, &recording.sound) {
            Ok(()) => AppExit::Success,
            Err(problem) => {
                error!("{}: {problem}", sound.display());
                AppExit::error()
            }
        });
        info!("saved {} pictures and their sound in {folder}", recording.saved);
    }
}

fn save(image: &Image, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let mut pixels = image.data.clone().ok_or("an empty picture")?;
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
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), image.width(), image.height());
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
