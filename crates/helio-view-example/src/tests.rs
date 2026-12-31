use alloc::string::String;

use helio_view::console::{Live, Panel, TestState};
use helio_view::pages::Page;

use super::*;

/// Every moment that an interface may ask for.
fn moments(recording: Recording) -> impl Iterator<Item = f64> {
    let times = recording.times();
    let count = ((times.last_picture - times.begins) / 2.5) as u32;
    (0..=count).map(move |i| times.begins + 2.5 * f64::from(i))
}

#[test]
fn every_channel_stands_on_the_console_at_every_moment() {
    let channels: usize = article().parts.iter().map(|part| part.channels.len()).sum();
    for recording in Recording::ALL {
        for t in moments(recording) {
            let given = recording.at(t);
            let console = given.view.console(STAND).expect("there is one Console");
            assert_eq!(console.readings.len() + console.controls.len(), channels, "{recording:?} at {t} s");
            assert_eq!(console.lines.len(), console.readings.len(), "each reading has its Line");
        }
    }
}

#[test]
fn readings_stay_on_their_scales() {
    let article = article();
    for recording in Recording::ALL {
        for t in moments(recording) {
            let given = recording.at(t);
            for reading in &given.view.consoles[0].readings {
                let channel = article.parts.iter().flat_map(|part| &part.channels).find(|channel| channel.address == reading.channel);
                let [low, high] = channel.expect("it is a channel of the article").scale;
                let slack = 0.01 * high;
                if let Some(number) = reading.live.number() {
                    assert!((low - slack..=high + slack).contains(&number), "{} reads {number} at {t} s", reading.channel);
                }
            }
        }
    }
}

#[test]
fn a_recording_goes_from_the_filling_to_the_result() {
    for recording in Recording::ALL {
        let times = recording.times();
        let panel = |t: f64| recording.at(t).view.consoles[0].panel.clone();
        assert!(matches!(panel(times.begins), Panel::Gate(gate) if gate.state == helio_view::console::GateState::Shut));
        assert!(matches!(panel(times.gate_opens), Panel::Gate(gate) if gate.state == helio_view::console::GateState::Go));
        assert!(matches!(panel(times.go), Panel::Gate(gate) if gate.answer.is_some()));
        assert!(matches!(panel(times.test_ends), Panel::Result(_)));
        assert_eq!(recording.at(times.last_picture).view.consoles[0].state, TestState::Ended);
    }
}

/// The bracket of the run stands around a control for 2 s after each order, also when the next step has begun meanwhile.
#[test]
fn the_run_has_just_moved_these() {
    let moved = |recording: Recording, t: f64| {
        let console = recording.at(t).view.consoles[0].clone();
        let just = |control: &&Control| control.moved.is_some_and(|at| moment(recording.zero(), t).since(at).seconds() < 2.0);
        console.controls.iter().filter(just).map(|control| String::from(control.channel.as_str())).collect::<Vec<_>>()
    };
    let [first, lost] = Recording::ALL;
    assert_eq!(moved(first, -209.5), ["stand.oxygen_load", "stand.alcohol_load"], "the other settings stand at the plan's values");
    assert_eq!(moved(first, 1.0), ["engine.start"]);
    assert_eq!(moved(first, 31.0), ["engine.shutdown"], "the next step has begun");
    assert_eq!(moved(first, 35.0).len(), 7);
    assert!(moved(lost, 60.0).is_empty(), "nobody has ordered it to stop");
}

#[test]
fn a_kept_firing_keeps_its_picture() {
    for recording in Recording::ALL {
        let console = recording.just_kept().view.consoles[0].clone();
        let kept = console.kept.clone().expect("it was kept");
        assert_eq!(kept.result.test, recording.test());
        assert!(matches!(console.panel, Panel::Count(_)) && console.strips.is_empty(), "the next firing is ahead");
        assert_eq!(kept.strips, recording.at(recording.times().test_ends).view.consoles[0].strips);
    }
}

#[test]
fn the_lost_engine_falls_silent() {
    let lost = |t: f64| recording_reads(Recording::LostEngine, t, "engine.chamber_pc");
    assert!(matches!(lost(58.0), Live::Value(_)));
    assert!(matches!(lost(59.3), Live::Old(_)));
    assert_eq!(lost(61.0), Live::NoReading);
}

fn recording_reads(recording: Recording, t: f64, channel: &str) -> Live {
    let given = recording.at(t);
    let reading = given.view.consoles[0].readings.iter().find(|reading| reading.channel.as_str() == channel);
    reading.expect("it is a channel of the article").live.clone()
}

#[test]
fn a_trace_leads_from_the_outcome_to_an_end() {
    for sensors in [Sensors::AsSupplied, Sensors::NoPumpSpeed] {
        let trace = trace_of_the_loss(sensors);
        for (place, event) in trace.events.iter().enumerate() {
            assert_eq!(event.causes.is_empty(), event.end.is_some(), "an event has causes or an end");
            for cause in &event.causes {
                let below = trace.events.iter().position(|other| other.event == cause.event).expect("it is in the trace");
                assert!(below > place, "a cause stands below what it led to");
            }
        }
        assert!(matches!(page_of_the_loss(sensors), Page::Test(_)));
    }
}

#[test]
fn the_bench_says_when_a_limit_is_past() {
    use helio_view::bench::Verdict;
    let verdict = |given: Given| given.bench.expect("a draft is open").verdict.clone();
    assert_eq!(verdict(bench()), Verdict::Closes);
    assert!(matches!(verdict(bench_past_a_limit()), Verdict::PastLimit(id, _) if id.part == Some(String::from("oxygen"))));
}
