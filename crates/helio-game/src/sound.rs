//! The sound of the stand on the computer's own speakers. Without any, the game goes on in silence.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use helio_audio::{Listener, SceneReceiver, SceneSender, Synth, scene_link};
use helio_ui::camera::Pose;

use crate::desk::{Desk, DeskSystems};
use crate::picture::Shown;

/// How long to wait before looking for speakers again, s.
const RETRY: f32 = 10.0;
/// How fast sound comes and goes when it is switched on and off, s.
const FADE: f32 = 0.03;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_non_send::<Speakers>().add_systems(Update, play.after(DeskSystems));
    }
}

#[derive(Default)]
struct Speakers {
    playing: Option<Playing>,
    /// Being opened on another thread, because a system can take its time over that.
    opening: Option<Receiver<Result<Playing, String>>>,
    /// Already said that there are none.
    complained: bool,
    retry_in: f32,
}

struct Playing {
    /// Sound stops when this is dropped.
    _stream: Stream,
    link: SceneSender,
    scene: u32,
    muted: Arc<AtomicBool>,
    lost: Arc<AtomicBool>,
}

pub fn listener(shown: &Shown, desk: &Desk) -> Listener {
    let eye = Pose { position: shown.eye.position, target: shown.eye.target, fov: shown.eye.fov };
    Listener { position: eye.position.to_array(), right: eye.right().to_array(), indoors: f32::from(u8::from(desk.slit)) }
}

fn play(mut speakers: NonSendMut<Speakers>, desk: Res<Desk>, shown: Res<Shown>, time: Res<Time>) {
    if desk.options.save_frames.is_some() || !desk.ready {
        return;
    }
    // A new scene starts with nothing on its way to the ear.
    if speakers.playing.as_ref().is_some_and(|p| p.scene != shown.scene || p.lost.load(Ordering::Relaxed)) {
        speakers.playing = None;
    }
    if speakers.playing.is_none() {
        let measuring = desk.session.benchmark().is_some();
        speakers.look_for_some(shown.scene, time.delta_secs(), measuring);
    }
    if let Some(playing) = &mut speakers.playing {
        playing.link.range = desk.settings.range;
        playing.muted.store(!desk.settings.sound, Ordering::Relaxed);
        // A full link means that the speakers are behind; the next frame will do.
        playing.link.send(&shown.seen, &listener(&shown, &desk), f64::from(shown.dt));
    }
}

impl Speakers {
    fn look_for_some(&mut self, scene: u32, dt: f32, measuring: bool) {
        let Some(opening) = &self.opening else {
            self.retry_in -= dt;
            // Where there were none, a benchmark isn't disturbed by looking again.
            if self.retry_in <= 0.0 && !(self.complained && measuring) {
                let (send, receive) = channel();
                std::thread::spawn(move || send.send(open(scene)));
                self.opening = Some(receive);
            }
            return;
        };
        let opened = match opening.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("the speakers could not be opened".into()),
            Ok(opened) => opened,
        };
        self.opening = None;
        match opened {
            // A new scene may have begun meanwhile; its speakers are opened next.
            Ok(playing) => self.playing = (playing.scene == scene).then_some(playing),
            Err(problem) => {
                self.retry_in = RETRY;
                if !std::mem::replace(&mut self.complained, true) {
                    info!("no sound: {problem}");
                }
            }
        }
    }
}

fn open(scene: u32) -> Result<Playing, String> {
    let device = cpal::default_host().default_output_device().ok_or("no speakers")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let (link, receiver) = scene_link();
    let (muted, lost) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let voice = Voice { synth: Synth::new(config.sample_rate()), receiver, muted: muted.clone(), volume: 0.0, both: vec![0.0; 1 << 16] };
    let format = config.sample_format();
    let stream = match format {
        SampleFormat::F32 => voice.speak::<f32>(&device, config.into(), lost.clone()),
        SampleFormat::I16 => voice.speak::<i16>(&device, config.into(), lost.clone()),
        SampleFormat::I32 => voice.speak::<i32>(&device, config.into(), lost.clone()),
        SampleFormat::U16 => voice.speak::<u16>(&device, config.into(), lost.clone()),
        other => return Err(format!("the speakers want {other} samples")),
    };
    let stream = stream.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Playing { _stream: stream, link, scene, muted, lost })
}

/// Lives on the audio thread, where nothing may wait.
struct Voice {
    synth: Synth,
    receiver: SceneReceiver,
    muted: Arc<AtomicBool>,
    volume: f32,
    both: Vec<f32>,
}

impl Voice {
    fn speak<T: SizedSample + FromSample<f32>>(mut self, device: &cpal::Device, config: StreamConfig, lost: Arc<AtomicBool>) -> Result<Stream, cpal::Error> {
        let (channels, rate) = (usize::from(config.channels), config.sample_rate as f32);
        let fill = move |out: &mut [T], _: &cpal::OutputCallbackInfo| self.fill(out, channels, rate);
        let trouble = move |e: cpal::Error| {
            if !matches!(e.kind(), ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied) {
                lost.store(true, Ordering::Relaxed);
            }
        };
        device.build_output_stream(config, fill, trouble, None)
    }

    fn fill<T: SizedSample + FromSample<f32>>(&mut self, out: &mut [T], channels: usize, rate: f32) {
        self.synth.receive(&mut self.receiver);
        let goal = if self.muted.load(Ordering::Relaxed) { 0.0 } else { 1.0 };
        let step = 1.0 / (FADE * rate);
        for out in out.chunks_mut(channels * self.both.len() / 2) {
            let both = &mut self.both[..out.len() / channels * 2];
            self.synth.render(both);
            for (frame, ears) in out.chunks_mut(channels).zip(both.as_chunks::<2>().0) {
                self.volume += (goal - self.volume).clamp(-step, step);
                for (i, sample) in frame.iter_mut().enumerate() {
                    // One speaker hears both ears; more than two leave the rest silent.
                    let heard = match (channels, i) {
                        (1, _) => 0.5 * (ears[0] + ears[1]),
                        (_, 0 | 1) => ears[i],
                        _ => 0.0,
                    };
                    *sample = T::from_sample(heard * self.volume);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_number_of_speakers_is_filled() {
        for channels in [1, 2, 6] {
            let (_, receiver) = scene_link();
            let mut voice = Voice { synth: Synth::new(48_000), receiver, muted: Arc::default(), volume: 0.0, both: vec![0.0; 64] };
            // No quiet sound comes near this.
            let mut out = vec![i16::MIN; 500 * channels];
            voice.fill(&mut out, channels, 48_000.0);
            assert!(out.iter().all(|s| *s != i16::MIN), "{channels}");
        }
    }
}
