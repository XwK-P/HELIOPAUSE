//! ORB-V48: six flights among the real planets, against flights with DE440 (oracles/ground).

use conformance_ground::kepler::State;
use conformance_ground::known::{Known, compare, is_hit, mistimed};
use conformance_ground::probe::{Probe, Scenario};
use conformance_ground::table::{cell, rows, vector};
use conformance_ground::{DAY, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

const MINUTE: Ticks = 60 * SECOND;

struct Pass {
    scenario: Scenario,
    end: Ticks,
    known: Vec<Known>,
    /// The start and the time of each of them, and the body that the numbers are kept about from then on.
    after: Vec<(Ticks, String)>,
}

fn passes() -> Vec<Pass> {
    let events = rows("events.csv", "flight,ticks,kind,body,origin");
    let pass = |row: Vec<String>| {
        let start: Ticks = cell(&row, 1);
        let first = State { r: vector(&row, 6), v: vector(&row, 9) };
        let scenario = Scenario { targets: row[3].split('+').map(String::from).collect(), ..Scenario::new(start, &row[5], first) };
        let mine: Vec<_> = events.iter().filter(|e| e[0] == row[0]).collect();
        let known = |e: &&Vec<String>| Known { at: (cell::<Ticks>(e, 1) - start) as f64 / SECOND as f64, kind: e[2].clone(), body: e[3].clone() };
        let after = [(start, row[4].clone())].into_iter().chain(mine.iter().map(|e| (cell(e, 1), e[4].clone()))).collect();
        Pass { scenario, end: cell(&row, 2), known: mine.iter().map(known).collect(), after }
    };
    rows("passes.csv", "flight,start,end,targets,origin,about,x,y,z,vx,vy,vz").into_iter().map(pass).collect()
}

/// The kind and error of each event, and how much else is wrong.
///
/// The clock stops halfway between one event and the next. A craft that hits something is there until then and gone after it. There the origin may be held for a minute and let go again,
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
        let gone = probe.is_gone();
        wrong += usize::from(gone != is_hit(&pass.known, start, stop));
        if gone {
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
    (errors, wrong + missed + usize::from(is_hit(&pass.known, start, pass.end) != probe.is_gone()))
}

#[test]
fn meets_planets_and_the_moon() {
    let flown: Vec<_> = passes().iter().flat_map(|pass| [fly(pass, false), fly(pass, true)]).collect();
    let wrong: usize = flown.iter().map(|(_, wrong)| wrong).sum();
    let (edges, others): (Vec<_>, Vec<_>) = flown.into_iter().flat_map(|(errors, _)| errors).partition(|(kind, _)| ["enter", "leave"].contains(&kind.as_str()));
    let worst = |errors: Vec<(String, f64)>| largest(errors.into_iter().map(|(_, error)| error));
    report("ORB-V48a", "largest error of an apsis, a node, a closest approach or an impact among the real planets", worst(others) / 1e3);
    report("ORB-V48b", "largest error of entering or leaving a sphere of influence among the real planets", worst(edges) / 1e6);
    report("ORB-V48c", "events missed, invented, or told too early or too late among the real planets, and times with a wrong origin", wrong as f64);
}
