//! AUD-30: the same views give the same samples.

use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::channel;

use conformance_register::{largest, report};
use conformance_stand_picture::ear::{Frame, RATE, Sound, pressure, render_bunches, show, speakers};
use conformance_stand_picture::scene::{at_a, at_b, at_c};
use helio_audio::{Listener, Range, Synth, scene_link, scene_values};
use helio_seen_example::Recording;

const RANGES: [Range; 3] = [Range::Wide, Range::Medium, Range::Narrow];

/// Twelve seconds around the end of an example recording's flame, 60 pictures a second.
fn frames(recording: Recording, listener: Listener) -> Vec<Frame> {
    let begins = recording.flame_ends() - 3.0;
    (0..720).map(|i| (recording.at(begins + f64::from(i) / 60.0), listener, 1.0 / 60.0)).collect()
}

/// Samples that differ between two runs, at A, inside the bunker and at C together.
fn differ(recording: Recording) -> f64 {
    let bunker = Listener { indoors: 1.0, ..at_b() };
    let places = [at_a(), bunker, at_c()].map(|place| {
        let frames = frames(recording, place);
        pressure(&frames).differ(&pressure(&frames))
    });
    places.iter().sum()
}

#[test]
fn a_second_run_sounds_the_same() {
    report("AUD-30", "samples of the first firing that differ in a second run", differ(Recording::FirstFiring));
    report("AUD-30", "samples of the lost engine that differ in a second run", differ(Recording::LostEngine));
    report("AUD-30", "samples of the hard start that differ in a second run", differ(Recording::HardStart));
}

#[test]
fn a_second_run_sounds_the_same_at_the_speakers() {
    let frames = frames(Recording::HardStart, at_a());
    let ranges = RANGES.map(|range| speakers(range, &frames).differ(&speakers(range, &frames)));
    report("AUD-30", "samples of the hard start at the speakers that differ in a second run, all three ranges", ranges.iter().sum());
}

/// Tells this program, started a second time, where to leave what it hears.
const LEAVE_IT: &str = "STAND_PICTURE_LEAVE_IT";

#[test]
fn another_program_sounds_the_same() {
    let sound = speakers(Range::Wide, &frames(Recording::HardStart, at_a()));
    if let Some(path) = std::env::var_os(LEAVE_IT) {
        let bytes: Vec<u8> = sound.samples.iter().flat_map(|x| x.to_le_bytes()).collect();
        return std::fs::write(path, bytes).expect("the samples can be written");
    }
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("another-program-{}.samples", std::process::id()));
    let this = std::env::current_exe().expect("a program knows where it is");
    let ended = Command::new(this).args(["repeat::another_program_sounds_the_same", "--exact"]).env(LEAVE_IT, &path).status();
    let left = std::fs::read(&path).unwrap_or_default(); // not a limit: `differ` takes nothing for no measurement
    std::fs::remove_file(&path).ok();
    let samples = left.as_chunks::<4>().0.iter().map(|x| f32::from_le_bytes(*x)).collect();
    let differ = sound.differ(&Sound { samples, rate: RATE });
    let good = ended.is_ok_and(|ended| ended.success());
    report("AUD-30", "samples of the hard start that differ in a run of another program", if good { differ } else { f64::NAN });
}

/// The game sends its pictures to the thread that makes the sound. Whatever is left out on the way is missing in the game,
/// and in no other test, because those hand the pictures over directly. Up to three pictures wait at once, as they do for a sound
/// card that asks for its samples 50 times a second while the screen shows 144 pictures.
const BUNCHES: [usize; 2] = [1, 3];

fn differ_on_the_way(way: impl Fn(&[Frame], Range, usize) -> Sound) -> f64 {
    largest(Recording::ALL.into_iter().zip(RANGES).flat_map(|(recording, range)| {
        let frames = frames(recording, at_a());
        BUNCHES.map(|bunch| {
            let mut synth = Synth::new(RATE);
            synth.range = range;
            let direct = render_bunches(&mut synth, &frames, bunch, |synth, bunch| bunch.iter().for_each(|frame| show(synth, frame)), Synth::render);
            direct.differ(&way(&frames, range, bunch))
        })
    }))
}

/// One thread sends each bunch, and only when it is done does this one take them.
fn sent(frames: &[Frame], range: Range, bunch: usize) -> Sound {
    let (mut sender, mut receiver) = scene_link();
    sender.range = range;
    std::thread::scope(|threads| {
        let ((go, turn), (done, sent)) = (channel(), channel());
        threads.spawn(move || {
            for bunch in frames.chunks(bunch) {
                turn.recv().expect("somebody waits for the pictures");
                bunch.iter().for_each(|(seen, listener, seconds)| {
                    sender.send(seen, listener, *seconds);
                });
                done.send(()).expect("somebody waits for the pictures");
            }
        });
        let take = |synth: &mut Synth, _: &[Frame]| {
            go.send(()).expect("the other thread sends");
            sent.recv().expect("the other thread sends");
            synth.receive(&mut receiver);
        };
        render_bunches(&mut Synth::new(RATE), frames, bunch, take, Synth::render)
    })
}

fn as_numbers(frames: &[Frame], range: Range, bunch: usize) -> Sound {
    let take = |synth: &mut Synth, bunch: &[Frame]| {
        bunch.iter().for_each(|(seen, listener, seconds)| synth.set_scene_values(scene_values(seen, listener, range, *seconds)));
    };
    render_bunches(&mut Synth::new(RATE), frames, bunch, take, Synth::render)
}

#[test]
fn a_picture_that_is_sent_sounds_the_same() {
    report("AUD-30", "samples of the recordings that differ if another thread sends the pictures", differ_on_the_way(sent));
    report("AUD-30", "samples of the recordings that differ if the pictures come as plain numbers", differ_on_the_way(as_numbers));
}
