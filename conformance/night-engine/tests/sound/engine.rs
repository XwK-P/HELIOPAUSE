//! AUD-09: the roar is made from the state of the engine.

use conformance_night_engine::ears::{RATE, at_a, pressure};
use conformance_night_engine::firing::{BEFORE, Trace};
use conformance_night_engine::signal::{LONG, level, middle, spectrum};
use conformance_register::report;
use helio_math::{log10, sqrt};
use helio_seen::Seen;

/// Half a minute of steady burn at A with a changed engine: the spectrum of what both ears hear together.
fn roar(change: impl Fn(&mut Seen)) -> Vec<f64> {
    let ears = pressure(&Trace::new(40, 36).with(change).0, at_a()).ears();
    let [left, right] = ears.map(|ear| spectrum::<LONG>(&ear[(BEFORE + 4) * RATE..]));
    left.iter().zip(right).map(|(a, b)| a + b).collect()
}

#[test]
fn the_roar_follows_the_engine() {
    let usual = roar(|_| {});
    let narrow = roar(|seen| {
        let plume = &mut seen.engines[0].plume;
        plume.exit_radius /= 2.0;
        plume.separation_radius /= 2.0;
    });
    let strong = roar(|seen| {
        let plume = &mut seen.engines[0].plume;
        plume.thrust *= 2.0;
        plume.mass_flow *= 2.0;
    });
    let loudness = |power: &[f64]| level(sqrt(power.iter().sum()));
    report("AUD-09", "octaves by which half the exit diameter raises the roar", log10(middle(&narrow) / middle(&usual)) / log10(2.0));
    report("AUD-09", "rise of the level with twice the thrust", loudness(&strong) - loudness(&usual));
}
