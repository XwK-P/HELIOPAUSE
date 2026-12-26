//! The sound of a rocket engine test, made from arithmetic (docs/tech/06, section 8).
//!
//! `Synth` holds no audio device. The game thread describes each video frame through a
//! [`SceneSender`] (or [`Synth::set_scene`]), and an audio callback asks for samples with
//! [`Synth::render`], which never allocates, locks or panics.
//!
//! Levels are real pressures in pascals until the last step, where an ear that adapts turns them
//! into samples. Sound arrives late: every source is described when it is emitted, and heard from
//! that description `distance / speed of sound` later. An air pressure of zero is a vacuum, and
//! silent.

mod acoustics;
mod bunker;
mod cue;
mod dsp;
mod ear;
mod echo;
mod equalizer;
mod hiss;
mod jet;
mod link;
mod machinery;
mod night;
mod pulse;
mod roar;
mod shots;
mod steepen;
mod synth;
mod timeline;
mod turbulence;
mod voice;
mod water;

pub use cue::{Listener, Range};
pub use link::{SCENE_VALUES, SceneReceiver, SceneSender, scene_link, scene_values};
pub use synth::Synth;
