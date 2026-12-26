use conformance_night_engine::ears::*;
use conformance_night_engine::firing::*;
use conformance_night_engine::signal::*;
use helio_audio::Listener;

fn first_difference(a: &Sound, b: &Sound) -> f64 {
    let at = a.0.iter().zip(&b.0).position(|(a, b)| a != b);
    at.map_or(f64::NAN, |i| (i / 2) as f64 / RATE as f64)
}

#[test]
fn arrival() {
    let trace = Trace::new(8, 12);
    let (flame, cutoff) = (trace.first_flame(), trace.cutoff());
    println!("flame {} cutoff {}", seconds(flame), seconds(cutoff));
    for (name, place) in [("A", at_a()), ("B", at_b()), ("C", at_c())] {
        for from in [flame, cutoff] {
            let (all, frozen) = (pressure(&trace.0, place), pressure(&trace.frozen(from).0, place));
            println!("{name} {:.4}", first_difference(&all, &frozen) - from as f64 / STEPS as f64);
        }
    }
}

#[test]
fn levels() {
    let trace = Trace::new(40, 36);
    let one = |name: &str, place: Listener| {
        let sound = pressure(&trace.0, place).left();
        let steady = &sound[(BEFORE + 6) * RATE..];
        let bands = third_octaves(steady);
        println!("{name} level {:.2} skewness {:.2} bands {bands:.1?}", level(strength(steady)), skewness(&changes(steady)));
    };
    std::thread::scope(|s| {
        for (name, place) in [("A", at_a()), ("B", at_b()), ("C", at_c()), ("bunker", in_the_bunker())] {
            s.spawn(move || one(name, place));
        }
    });
}
#[test]
fn look() {
    let trace = Trace::new(8, 34);
    let mut last = None;
    for (i, s) in trace.0.iter().enumerate() {
        let e = &s.engines[0];
        if Some(e.phase) != last { println!("{:.2} {:?}", seconds(i), e.phase); last = Some(e.phase); }
        if (980..1060).contains(&i) && i % 4 == 0 || i % 100 == 0 { println!("{:.2} mf {:.3} pc {:.4} ign {:.2} lazy {:.4} deluge {:.1} vent {:.3} shaft {:.3} thrust {:.0} steam {:.3}", seconds(i), e.plume.mass_flow, e.chamber, e.igniter, e.lazy_flow, s.stand.deluge_flow, s.stand.tank_vent, e.shaft_speed, e.plume.thrust, e.turbine_exhaust); }
    }
}
