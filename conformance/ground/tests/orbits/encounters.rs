//! ORB-V48: three flights among the real planets, against flights with DE440 (oracles/ground).

use conformance_ground::kepler::State;
use conformance_ground::known::{Known, compare, mistimed};
use conformance_ground::probe::{Probe, Scenario};
use conformance_ground::table::{cell, rows, vector};
use conformance_ground::{DAY, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

const MINUTE: Ticks = 60 * SECOND;

struct Pass {
    scenario: Scenario,
    end: Ticks,
    known: Vec<Known>,
    /// When each of them happens, and the body that the numbers are kept about after it.
    after: Vec<(Ticks, String)>,
}

fn passes() -> Vec<Pass> {
    let events = rows("events.csv", "flight,ticks,kind,body,origin");
    let pass = |row: Vec<String>| {
        let start: Ticks = cell(&row, 1);
        let first = State { r: vector(&row, 3), v: vector(&row, 6) };
        let scenario = Scenario { targets: vec!["earth", "moon"], ..Scenario::new(start, "earth", first) };
        let mine: Vec<_> = events.iter().filter(|e| e[0] == row[0]).collect();
        let known = |e: &&Vec<String>| Known { at: (cell::<Ticks>(e, 1) - start) as f64 / SECOND as f64, kind: e[2].clone(), body: e[3].clone() };
        Pass { scenario, end: cell(&row, 2), known: mine.iter().map(known).collect(), after: mine.iter().map(|e| (cell(e, 1), e[4].clone())).collect() }
    };
    rows("passes.csv", "flight,start,end,x,y,z,vx,vy,vz").into_iter().map(pass).collect()
}

/// The kind and error of each event, and how much else is wrong.
///
/// The clock stops halfway between one event and the next. There the origin may be held for a minute and let go again,
/// which gives it back to the spheres of influence.
fn fly(pass: &Pass, let_go: bool) -> (Vec<(String, f64)>, usize) {
    let mut probe = Probe::fly(&pass.scenario);
    let (start, mut wrong) = (pass.scenario.start, 0);
    let ends = pass.after.iter().skip(1).map(|(at, _)| *at).chain([pass.end]);
    for ((at, origin), next) in pass.after.iter().zip(ends) {
        // A closest approach to the origin is an apsis, too, and nothing lies between the two.
        let stop = (at + next) / 2 / GRID * GRID;
        let at_once = stop - at < MINUTE; // not a limit: whether there is time to stop
        if at_once {
            continue;
        }
        probe.advance_looking_ahead(stop, 30 * DAY);
        wrong += mistimed(&pass.known, start, stop, &probe.events());
        if probe.is_gone() {
            continue;
        }
        if let_go {
            probe.hold(Some("sun"));
            probe.advance(stop + MINUTE);
            wrong += usize::from(probe.origin() != "sun");
            probe.hold(None);
            probe.advance(stop + 2 * MINUTE);
        }
        wrong += usize::from(probe.origin() != *origin);
    }
    probe.advance(pass.end);
    let (errors, missed) = compare(&pass.known, start, &probe.events());
    let hits = pass.known.iter().any(|k| k.kind == "impact");
    (errors, wrong + missed + usize::from(hits != probe.is_gone()))
}

#[test]
fn meets_the_moon_and_the_earth() {
    let flown: Vec<_> = passes().iter().flat_map(|pass| [fly(pass, false), fly(pass, true)]).collect();
    let wrong: usize = flown.iter().map(|(_, wrong)| wrong).sum();
    let (edges, others): (Vec<_>, Vec<_>) = flown.into_iter().flat_map(|(errors, _)| errors).partition(|(kind, _)| ["enter", "leave"].contains(&kind.as_str()));
    let worst = |errors: Vec<(String, f64)>| largest(errors.into_iter().map(|(_, error)| error));
    report("ORB-V48a", "largest error of an apsis, a node, a closest approach or an impact among the real planets", worst(others) / 1e3);
    report("ORB-V48b", "largest error of entering or leaving a sphere of influence among the real planets", worst(edges) / 1e6);
    report("ORB-V48c", "events missed, invented, or told too early or too late among the real planets, and times with a wrong origin", wrong as f64);
}
