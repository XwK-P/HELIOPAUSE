//! AUD-02, AUD-03, AUD-04: loudness, spectrum and crackle at steady burn, against the worked page.

use conformance_night_engine::ears::{RATE, at_a, at_b, at_c, in_the_bunker, pressure};
use conformance_night_engine::firing::{BEFORE, Trace};
use conformance_night_engine::signal::{LONG, changes, level, skewness, strength, third_octaves};
use conformance_register::{largest, report};
use helio_audio::Listener;

const PAGE: &str = include_str!("../../../../docs/simulation/missions/first-static-firing.md");

/// A column of the page's table of third octaves, from 31.5 Hz to 8 kHz, dB. Column 1 is position A.
fn on_the_page(column: usize) -> Vec<f64> {
    let table = PAGE.lines().skip_while(|line| !line.starts_with("| Band, Hz |"));
    let rows = table.skip_while(|line| !line.starts_with("| 31.5 |")).take(25);
    rows.map(|row| row.split('|').nth(column + 1).and_then(|cell| cell.trim().parse().ok()).unwrap_or(f64::NAN)).collect()
}

/// Half a minute of steady burn in each ear, after everything has arrived at C.
fn steady(place: Listener) -> [Vec<f64>; 2] {
    pressure(&Trace::new(40, 38).0, place).ears().map(|mut ear| ear.split_off((BEFORE + 6) * RATE))
}

/// The largest error of a third octave in either ear.
fn worst_band(ears: &[Vec<f64>; 2], column: usize) -> f64 {
    let page = on_the_page(column);
    let errors = ears.iter().map(|ear| {
        let heard = third_octaves::<LONG>(ear);
        println!("column {column}: heard {heard:.1?}, page {page:?}");
        largest(heard.iter().zip(&page).map(|(a, b)| (a - b).abs()))
    });
    largest(errors)
}

#[test]
fn sixty_meters_away() {
    let sound = steady(at_a());
    let [left, right] = &sound;
    report("AUD-02", "level at A, left ear", level(strength(left)));
    report("AUD-02", "level at A, right ear", level(strength(right)));
    report("AUD-03", "largest error of a third octave at A", worst_band(&sound, 1));
    report("AUD-04", "skewness of the pressure's rate of change at A, left ear", skewness(&changes(left)));
    report("AUD-04", "skewness of the pressure's rate of change at A, right ear", skewness(&changes(right)));
}

#[test]
fn in_front_of_the_bunker() {
    let sound = steady(at_b());
    let [left, right] = &sound;
    report("AUD-02", "level at B, outside, left ear", level(strength(left)));
    report("AUD-02", "level at B, outside, right ear", level(strength(right)));
    report("AUD-03", "largest error of a third octave at B", worst_band(&sound, 2));
    report("AUD-04", "skewness of the pressure's rate of change at B, larger of the two ears", largest(sound.iter().map(|ear| skewness(&changes(ear)))));
}

#[test]
fn a_kilometer_away() {
    let sound = steady(at_c());
    let [left, right] = &sound;
    report("AUD-02", "level at C, left ear", level(strength(left)));
    report("AUD-02", "level at C, right ear", level(strength(right)));
    report("AUD-03", "largest error of a third octave at C", worst_band(&sound, 3));
    report("AUD-04", "skewness of the pressure's rate of change at C, left ear", skewness(&changes(left)));
    report("AUD-04", "skewness of the pressure's rate of change at C, right ear", skewness(&changes(right)));
}

#[test]
fn inside_the_bunker() {
    let [left, right] = steady(in_the_bunker());
    report("AUD-02", "level inside the bunker, left ear", level(strength(&left)));
    report("AUD-02", "level inside the bunker, right ear", level(strength(&right)));
}
