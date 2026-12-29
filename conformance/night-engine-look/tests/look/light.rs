//! ART-02, ART-17, ART-19: how much light the fire throws on a white card, and when.

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine_look::look::{Card, blocked, light_on_card, mean, solids};
use conformance_register::{largest, not_here, report};
use conformance_views::studio::{LONGEST_STEP, Stage, Studio};
use glam::DVec3;
use helio_render::{Exposure, Flicker};
use helio_seen::Seen;
use helio_shape::{Mesh, StandLayout};
use helio_ui::camera::{CLOSE, OBSERVATION, SHOTS};

use crate::{check, let_the_cloud_rise, quantities};

/// Pixels of a picture that shows nothing but a card.
const SMALL: [u32; 2] = [64, 36];
/// Pictures whose light is averaged.
const DOZEN: usize = 12;

fn layout() -> [DVec3; 2] {
    let layout = StandLayout::default();
    [layout.nozzle_exit, layout.impact].map(DVec3::from_array)
}

/// White cards that face the middle of the jet: at A, in front of the bunker's wall at B, and at C.
fn cards() -> [Card; 3] {
    let faces = (layout()[0] + layout()[1]) / 2.0;
    let bunker = DVec3::from_array(StandLayout::default().bunker_eye);
    let outside = bunker + (faces - bunker).normalize() * 2.0;
    [SHOTS[CLOSE].pose().position, outside, SHOTS[OBSERVATION].pose().position].map(|place| Card { place, faces })
}

/// The night without its stars, its glow and its lamps, and with these cards in it.
fn dark_stand(studio: &Studio, cards: &[Card]) -> Stage {
    let mut props = Mesh::default();
    cards.iter().for_each(|card| card.stand(&mut props));
    let mut stage = studio.night_stand(SMALL, Some(&props));
    stage.renderer.night = 0.0;
    stage
}

fn without_lamps(trace: Trace) -> Trace {
    trace.with(|seen| seen.stand.floodlights = 0.0)
}

/// The same firing with nothing that makes a cloud but the exhaust itself.
fn without_steam(trace: Trace) -> Trace {
    trace.with(|seen| {
        (seen.stand.deluge_flow, seen.stand.tank_vent) = (0.0, 0.0);
        seen.engines.iter_mut().for_each(|engine| (engine.turbine_exhaust, engine.chill_flow) = (0.0, 0.0));
    })
}

/// Light on a card at the moment that `seen` shows, lux, after the cloud has moved on for `dt` seconds.
fn lux(stage: &mut Stage, card: &Card, seen: &Seen, dt: f64) -> f64 {
    stage.advance(seen, dt);
    stage.draw(&card.camera());
    light_on_card(stage)
}

/// Runs of the check on the real engine at steady burn begin this many seconds after the first flame.
pub const SETTLED: usize = 6;

/// Light on the cards at A, B and C at this step, lux. The engine never burns quite steadily, so a dozen moments are averaged.
fn steady_light(stage: &mut Stage, cards: &[Card; 3], trace: &Trace, step: usize) -> [f64; 3] {
    let exposures = [1.0, 10.0, 200.0];
    [0, 1, 2].map(|i| {
        stage.renderer.exposure = Exposure::Fixed(exposures[i]);
        mean((0..DOZEN).map(|k| lux(stage, &cards[i], &trace.0[step + 2 * k], 0.0)))
    })
}

#[test]
fn the_light_on_a_card_is_what_the_simulation_says() {
    let missing = |why: &str| quantities("ART-02").for_each(|row| not_here("ART-02", &row, why));
    check("light::the_light_on_a_card_is_what_the_simulation_says", missing, |studio| {
        let trace = without_lamps(Trace::new(14, 10));
        let flame = trace.first_flame();
        let steady = flame + SETTLED * STEPS;
        let cards = cards();
        let mut stage = dark_stand(studio, &cards);
        // No time passes here, so there is no cloud yet that could take light away or throw some of its own.
        let [a, b, c] = steady_light(&mut stage, &cards, &trace, steady);
        report("ART-02", "light on a white card at A from the plume alone", a);
        report("ART-02", "light on a white card at B from the plume alone", b);
        report("ART-02", "light on a white card at C from the plume alone", c);
        report("ART-02", "places where the jet strikes that the card at B sees", strike_seen_from(&cards[1]));
        let_the_cloud_rise(&mut stage, &trace, flame..steady);
        let [a, _, c] = steady_light(&mut stage, &cards, &trace, steady);
        report("ART-02", "light on the card at A once the cloud stands", a);
        report("ART-02", "light on the card at C once the cloud stands", c);
    });
}

#[test]
fn the_flare_and_the_leftover_flame_are_as_bright_as_the_simulation_says() {
    let missing = |why: &str| quantities("ART-17").for_each(|row| not_here("ART-17", &row, why));
    check("light::the_flare_and_the_leftover_flame_are_as_bright_as_the_simulation_says", missing, |studio| {
        let trace = without_steam(without_lamps(Trace::new(14, 22)));
        let (steady, cutoff, last) = (trace.first_flame() + SETTLED * STEPS, trace.cutoff(), trace.leftover());
        let cards = cards();
        // Time has to pass, because the picture lets the leftover flame grow and die. So the cloud is left out another way.
        let mut stage = dark_stand(studio, &cards);
        let usual = steady_light(&mut stage, &cards, &trace, steady)[0];
        stage.renderer.exposure = Exposure::Fixed(1.0);
        let dying: Vec<_> = (cutoff..last).step_by(STEPS / 20).map(|i| (i, lux(&mut stage, &cards[0], &trace.0[i], LONGEST_STEP))).collect();
        let highest = largest(dying.iter().map(|(_, light)| *light));
        let at = dying.iter().position(|(_, light)| *light == highest).map_or(f64::NAN, |i| (dying[i].0 - cutoff) as f64 / STEPS as f64);
        report("ART-17", "highest light on the card at A after the cutoff command over steady", highest / usual);
        report("ART-17", "time of the highest light after the cutoff command", at);
        // The flame hangs in the place of the jet's light: what falls on the card times the distance squared. A picture's
        // light is the mean of two moments, so the second one of the same moment counts.
        let squared = cards[0].place.distance_squared(cards[0].faces);
        let candela = |stage: &mut Stage, step: usize| [LONGEST_STEP, 0.0].map(|dt| lux(stage, &cards[0], &trace.0[step], dt))[1] * squared;
        report("ART-17", "leftover flame at the last flow", candela(&mut stage, last));
        let_the_cloud_rise(&mut stage, &trace, last + 1..last + 3 * STEPS);
        report("ART-17", "leftover flame 3 s after the last flow", candela(&mut stage, last + 3 * STEPS));
    });
}

/// How many of the two bright places just off the plate are in the card's sight.
fn strike_seen_from(card: &Card) -> f64 {
    let (solids, impact) = (solids(), layout()[1]);
    let from = card.place + (card.faces - card.place).normalize() * 0.05;
    let places = [DVec3::new(0.1, 0.1, 0.0), DVec3::new(0.4, -0.2, 0.0)];
    places.iter().filter(|off| !blocked(&solids, from, impact + **off)).count() as f64
}

/// How far the light is made to swing, up and down, as a share of it.
const SHARE: f64 = 0.25;

/// Mean of 1 + `SHARE` · sin(2π · `hertz` · t) from one time to another.
fn true_mean(hertz: f64, from: f64, to: f64) -> f64 {
    let turn = std::f64::consts::TAU * hertz;
    1.0 + SHARE * (helio_math::cos(turn * from) - helio_math::cos(turn * to)) / (turn * (to - from))
}

#[test]
fn a_picture_shows_the_mean_of_a_fast_flicker() {
    let missing = |why: &str| quantities("ART-19").for_each(|row| not_here("ART-19", &row, why));
    check("light::a_picture_shows_the_mean_of_a_fast_flicker", missing, |studio| {
        let trace = without_lamps(Trace::new(14, 10));
        // The engine holds still, so that the forced flicker is the only one.
        let mut seen = trace.0[trace.first_flame() + SETTLED * STEPS].clone();
        seen.stand.deluge_flow = 0.0;
        // As far from the fire as A, but upwind, where the cloud throws neither shadow nor light on the card.
        let faces = cards()[0].faces;
        let card = Card { place: faces + DVec3::new(-42.0, 0.0, 42.0), faces };
        let mut stage = dark_stand(studio, &[card]);
        stage.renderer.exposure = Exposure::Fixed(1.0);
        let mut frame = |stage: &mut Stage, rate: i64| {
            let from = seen.time.seconds();
            seen.time = seen.time.plus_ticks(helio_time::TICKS_PER_SECOND / rate);
            let to = seen.time.seconds();
            stage.advance(&seen, to - from);
            stage.draw(&card.camera());
            (from, to, light_on_card(stage))
        };
        let steady = mean((0..DOZEN).map(|_| frame(&mut stage, 60).2));
        let mut errors = |hertz: f64, rate: i64| {
            stage.renderer.flicker = Some(Flicker { share: SHARE, hertz });
            let error = |(from, to, shown): (f64, f64, f64)| (shown / steady - true_mean(hertz, from, to)).abs() * 100.0;
            largest((0..DOZEN).map(|_| error(frame(&mut stage, rate))))
        };
        report("ART-19", "largest error of a frame's brightness, 100 Hz at 30 frames a second", errors(100.0, 30));
        report("ART-19", "largest error of a frame's brightness, 230 Hz at 30 frames a second", errors(230.0, 30));
        report("ART-19", "largest error of a frame's brightness, 100 Hz at 60 frames a second", errors(100.0, 60));
        report("ART-19", "largest error of a frame's brightness, 230 Hz at 60 frames a second", errors(230.0, 60));
    });
}
