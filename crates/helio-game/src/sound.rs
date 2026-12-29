//! The sound of the stand on the computer's own speakers. Without any, the game goes on in silence.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig, SupportedStreamConfig};
use helio_audio::{Listener, SceneReceiver, SceneSender, Synth, scene_link};
use helio_ui::camera::Pose;

use crate::desk::{Desk, DeskSystems};
use crate::picture::Shown;

/// How long to wait before looking for speakers again, s.
const RETRY: f32 = 10.0;
/// Samples a second, for speakers whose own rate the synthesizer can't make.
const USUAL_RATE: u32 = 48_000;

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

/// One stream for all scenes: the synthesizer fades from one to the next.
struct Playing {
    /// Sound stops when this is dropped.
    _stream: Stream,
    link: SceneSender,
    muted: Arc<AtomicBool>,
    lost: Arc<AtomicBool>,
}

pub fn listener(shown: &Shown, desk: &Desk) -> Listener {
    let eye = Pose { position: shown.eye.position, target: shown.eye.target, fov: shown.eye.fov };
    Listener { position: eye.position.to_array(), right: eye.right().to_array(), indoors: f32::from(u8::from(desk.slit)) }
}

fn play(mut speakers: NonSendMut<Speakers>, desk: Res<Desk>, shown: Res<Shown>, time: Res<Time>) {
    if desk.options.save_frames.is_some() {
        return;
    }
    if !desk.ready {
        // The last scene mustn't sound on while the next one is prepared.
        if let Some(playing) = &speakers.playing {
            playing.muted.store(true, Ordering::Relaxed);
        }
        return;
    }
    if speakers.playing.as_ref().is_some_and(|p| p.lost.load(Ordering::Relaxed)) {
        speakers.playing = None;
    }
    if speakers.playing.is_none() {
        let measuring = desk.session.benchmark().is_some();
        speakers.look_for_some(time.delta_secs(), measuring);
    }
    if let Some(playing) = &mut speakers.playing {
        playing.link.range = desk.settings.range;
        playing.link.scene = shown.scene;
        // A full link means that the speakers are behind; the next frame will do.
        playing.link.send(&shown.seen, &listener(&shown, &desk), f64::from(shown.dt));
        // Only now, or the last scene would be heard again until the first frame of the new one arrives.
        playing.muted.store(!desk.settings.sound, Ordering::Release);
    }
}

impl Speakers {
    fn look_for_some(&mut self, dt: f32, measuring: bool) {
        let Some(opening) = &self.opening else {
            self.retry_in -= dt;
            // Where there were none, a benchmark isn't disturbed by looking again.
            if self.retry_in <= 0.0 && !(self.complained && measuring) {
                let (send, receive) = channel();
                // If the game has closed meanwhile, nobody waits for them any more.
                std::thread::spawn(move || drop(send.send(open())));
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
            Ok(playing) => self.playing = Some(playing),
            Err(problem) => {
                self.retry_in = RETRY;
                if !std::mem::replace(&mut self.complained, true) {
                    info!("no sound: {problem}");
                }
            }
        }
    }
}

fn open() -> Result<Playing, String> {
    let device = cpal::default_host().default_output_device().ok_or("no speakers")?;
    let config = fitting(&device)?;
    let synth = Synth::new(config.sample_rate());
    if synth.sample_rate() != config.sample_rate() {
        return Err(format!("the speakers want {} samples a second", config.sample_rate()));
    }
    let (link, receiver) = scene_link();
    // Silent until the next frame says whether sound is switched on.
    let (muted, lost) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicBool::new(false)));
    let voice = Voice { synth, receiver, muted: muted.clone(), both: vec![0.0; 1 << 16] };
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
    Ok(Playing { _stream: stream, link, muted, lost })
}

/// The device's own settings, with another rate only if the synthesizer can't make its own: on some
/// systems a new rate changes the device for every program.
fn fitting(device: &Device) -> Result<SupportedStreamConfig, String> {
    let own = device.default_output_config().map_err(|e| e.to_string())?;
    if Synth::RATES.contains(&own.sample_rate()) {
        return Ok(own);
    }
    let offered = device.supported_output_configs().map_err(|e| e.to_string())?;
    let alike: Vec<_> = offered.filter(|c| c.channels() == own.channels() && c.sample_format() == own.sample_format()).collect();
    let rate = nearest_rate(alike.iter().map(|c| (c.min_sample_rate(), c.max_sample_rate())));
    let fits = rate.and_then(|rate| alike.into_iter().find_map(|c| c.try_with_sample_rate(rate)));
    fits.ok_or_else(|| format!("the speakers want {} samples a second", own.sample_rate()))
}

/// The rate nearest to the usual one that both the speakers and the synthesizer can do.
fn nearest_rate(offered: impl Iterator<Item = (u32, u32)>) -> Option<u32> {
    let (lowest, highest) = Synth::RATES.into_inner();
    let shared = offered.map(|(low, high)| (low.max(lowest), high.min(highest))).filter(|(low, high)| low <= high);
    shared.map(|(low, high)| USUAL_RATE.clamp(low, high)).min_by_key(|rate| rate.abs_diff(USUAL_RATE))
}

/// Lives on the audio thread, where nothing may wait.
struct Voice {
    synth: Synth,
    receiver: SceneReceiver,
    muted: Arc<AtomicBool>,
    both: Vec<f32>,
}

impl Voice {
    fn speak<T: SizedSample + FromSample<f32>>(mut self, device: &Device, config: StreamConfig, lost: Arc<AtomicBool>) -> Result<Stream, cpal::Error> {
        let channels = usize::from(config.channels);
        let fill = move |out: &mut [T], _: &cpal::OutputCallbackInfo| self.fill(out, channels);
        let trouble = move |e: cpal::Error| {
            if !matches!(e.kind(), ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied) {
                lost.store(true, Ordering::Relaxed);
            }
        };
        device.build_output_stream(config, fill, trouble, None)
    }

    fn fill<T: SizedSample + FromSample<f32>>(&mut self, out: &mut [T], channels: usize) {
        self.synth.muted = self.muted.load(Ordering::Acquire);
        self.synth.receive(&mut self.receiver);
        for out in out.chunks_mut(channels * self.both.len() / 2) {
            let both = &mut self.both[..out.len() / channels * 2];
            self.synth.render(both);
            for (frame, ears) in out.chunks_mut(channels).zip(both.as_chunks::<2>().0) {
                for (i, sample) in frame.iter_mut().enumerate() {
                    // One speaker hears both ears; more than two leave the rest silent.
                    let heard = match (channels, i) {
                        (1, _) => 0.5 * (ears[0] + ears[1]),
                        (_, 0 | 1) => ears[i],
                        _ => 0.0,
                    };
                    *sample = T::from_sample(heard);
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
            let mut voice = Voice { synth: Synth::new(48_000), receiver, muted: Arc::default(), both: vec![0.0; 64] };
            // No quiet sound comes near this.
            let mut out = vec![i16::MIN; 500 * channels];
            voice.fill(&mut out, channels);
            assert!(out.iter().all(|s| *s != i16::MIN), "{channels}");
        }
    }

    #[test]
    fn speakers_run_at_a_rate_that_the_synthesizer_can_make() {
        let nearest = |offered: &[(u32, u32)]| nearest_rate(offered.iter().copied());
        assert_eq!(nearest(&[(8_000, 384_000)]), Some(48_000));
        assert_eq!(nearest(&[(16_000, 16_000), (44_100, 44_100), (384_000, 384_000)]), Some(44_100));
        assert_eq!(nearest(&[(176_400, 384_000), (8_000, 32_000)]), Some(32_000));
        assert_eq!(nearest(&[(8_000, 16_000), (384_000, 768_000)]), None);
        assert_eq!(nearest(&[]), None);
    }
}
