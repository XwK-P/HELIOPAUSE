//! The recorded take of the night firing on film, for ART-10. Each package that measures it takes minutes, so they are apart
//! from each other and from the checks here.

use conformance_night_engine::firing::{is_burning, is_shutting_down};
use conformance_views::picture::Picture;
use conformance_views::studio::Studio;
use helio_render::Exposure;
use helio_seen::Seen;
use helio_session::{Controls, Session, USUAL_NIGHT};

use crate::flash::Film;
use crate::look::through;

/// At this size a pixel covers just under a tenth of a degree, the finest pattern that the web's rule counts.
const SIZE: [u32; 2] = [320, 180];
/// Pictures a second while anything burns and for a second after, and in the quiet before and after that.
const RATE: f32 = 60.0;
const QUIET: f32 = 25.0;

/// How the take is seen.
#[derive(Clone, Copy, PartialEq)]
pub enum Seeing {
    Usual,
    /// With reduced flash on.
    Reduced,
    /// By an eye that has had all the time it needs, and only while the light may rise or flare.
    Settled,
}

/// The parts of the take whose light reduced flash has to hold back.
#[derive(Clone, Copy, PartialEq)]
pub enum Swell {
    Ignition,
    Flare,
}

/// Clip times of the ignition command and of the cutoff command, s (direction for the night firing, section 6.2).
const COMMANDS: [f32; 2] = [3.0, 17.0];

/// Which of them this moment belongs to. The pressure is steady 2 s after the ignition command (section 4.2), and the
/// flare lasts from the cutoff until the flow ends.
fn swell(seen: &Seen, time: f32) -> Option<Swell> {
    match (is_burning(seen), is_shutting_down(seen)) {
        (true, true) => Some(Swell::Flare),
        (true, false) if time < COMMANDS[0] + 2.0 => Some(Swell::Ignition), // not a limit: what counts as the start
        _ => None,
    }
}

/// Whether a swell of light may be near. A little earlier than the command, so that the first picture of it has others
/// before it, as in the take.
fn is_near(time: f32) -> bool {
    COMMANDS.iter().any(|command| (command - 0.1..command + 4.0).contains(&time)) // not a limit: which pictures to draw
}

fn is_alight(seen: &Seen) -> bool {
    let engine = &seen.engines[0];
    [engine.igniter, engine.plume.mass_flow, engine.lazy_flow].iter().any(|flow| *flow != 0.0) // not a limit: the simulation says exactly 0
}

/// One recorded picture.
pub struct Shown {
    /// Clip time, s.
    pub time: f32,
    pub picture: Picture,
    pub swell: Option<Swell>,
}

/// Films the take as the game shows it.
///
/// # Panics
/// If there is no software driver any more.
pub fn film(seeing: Seeing) -> Vec<Shown> {
    let studio = Studio::open().expect("the driver was there a moment ago");
    let mut stage = studio.night_stand(SIZE, None);
    stage.renderer.reduced_flash = seeing == Seeing::Reduced;
    if seeing == Seeing::Settled {
        stage.renderer.exposure = Exposure::Settled(0.0);
    }
    let mut session = Session::new(USUAL_NIGHT);
    session.play_take(false);
    let mut film = Vec::new();
    let mut alight = f32::NEG_INFINITY;
    while let Some(time) = session.take().map(|take| take.time) {
        let rate = if time < alight + 1.0 { RATE } else { QUIET }; // not a limit: when to look closely
        let frame = session.update(&Controls::default(), 1.0 / rate);
        if is_alight(&frame.seen) {
            alight = time;
        }
        let (camera, swell) = (through(&frame.pose), swell(&frame.seen, time));
        stage.advance(&frame.seen, f64::from(frame.dt));
        if seeing == Seeing::Settled {
            if !is_near(time) {
                continue;
            }
            // The eye settles on the picture before, so that has to show the same moment.
            stage.draw(&camera);
            stage.advance(&frame.seen, 0.0);
        }
        stage.draw(&camera);
        let mut picture = stage.picture();
        let fade = f64::from(frame.fade);
        // not a limit: every channel of every pixel
        picture.pixels.iter_mut().flatten().for_each(|code| *code = (f64::from(*code) * (1.0 - fade)) as u8);
        film.push(Shown { time, picture, swell });
    }
    film
}

/// What was shown, to count the flashes in it.
pub fn in_order(film: Vec<Shown>) -> Film {
    let (times, pictures) = film.into_iter().map(|shown| (f64::from(shown.time), shown.picture)).unzip();
    Film { pictures, times }
}
