//! Years between the planets.

use conformance_ground::kepler::State;
use conformance_ground::probe::{Probe, Scenario};
use conformance_ground::table::{cell, rows, vector};
use conformance_ground::vector::distance;
use conformance_ground::{DAY, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

/// The flights of oracles/ground and where they end, from the Sun.
fn flights() -> Vec<(Scenario, Ticks, conformance_ground::vector::Vector)> {
    let columns = "flight,mass,area,start,end,x0,y0,z0,vx0,vy0,vz0,x,y,z";
    let read = |row: Vec<String>| {
        let first = State { r: vector(&row, 5), v: vector(&row, 8) };
        let scenario = Scenario { mass: cell(&row, 1), sunlit_area: cell(&row, 2), ..Scenario::new(cell(&row, 3), "sun", first) };
        (scenario, cell(&row, 4), vector(&row, 11))
    };
    rows("flights.csv", columns).into_iter().map(read).collect()
}

#[test]
fn cruises_for_a_year() {
    let miss = |(scenario, end, there): (Scenario, Ticks, _)| {
        let mut probe = Probe::fly(&scenario);
        probe.advance(end);
        distance(probe.truth("sun").r, there) / 1e3
    };
    report("ORB-V24", "largest distance from the reference flights after a year of cruise", largest(flights().into_iter().map(miss)));
}

/// How many calls the driver needs for this time: 60 for each real second, each to a grid time.
fn calls(time: Ticks, warp: u32) -> Ticks {
    let each = (Ticks::from(warp) * SECOND / 60 + GRID - 1) / GRID * GRID;
    (time + each - 1) / each
}

/// Whether slow warps take as many calls as they should. In a year at a fast warp nobody notices when each call goes one grid
/// time too far.
fn slow_warps_go_as_far_as_they_should(scenario: &Scenario) -> bool {
    // Times before noon on 1 January 2000 are negative, so a program may round them the other way. All of this fits into a day.
    [-DAY, DAY].into_iter().all(|start| {
        let mut probe = Probe::fly(&Scenario { start, ..scenario.clone() });
        let mut clock = start;
        [1, 60, 1_000].into_iter().all(|warp| {
            let time = 50 * SECOND * Ticks::from(warp);
            clock += time;
            probe.advance_at_warp(clock, warp) == calls(time, warp)
        })
    })
}

/// Voyager 1 from seven weeks after Saturn, past 120 au, to 2 January 2016.
#[test]
fn arrives_at_the_same_place_at_every_warp() {
    let years = 35;
    let (scenario, _, _) = flights().pop().expect("the second flight starts as Voyager 1 did");
    let fly = |warp: u32| {
        let mut probe = Probe::fly(&scenario);
        let (mut clock, mut wrong) = (scenario.start, 0);
        for year in 1..=years {
            // With a leap day in every fourth year.
            let until = scenario.start + (year * 365 + year / 4) * DAY;
            wrong += usize::from(probe.advance_at_warp(until, warp) != calls(until - clock, warp));
            clock = until;
        }
        // A program that ignores the warp would arrive at the same place, too.
        if wrong == 0 { probe.truth("sun").r } else { [f64::NAN; 3] }
    };
    let (coast, fastest) = std::thread::scope(|s| {
        let coast = s.spawn(|| fly(100_000));
        let fastest = fly(10_000_000);
        (coast.join().expect("the flight in Coast ends"), fastest)
    });
    let apart = if slow_warps_go_as_far_as_they_should(&scenario) { distance(coast, fastest) / 1e3 / years as f64 } else { f64::NAN };
    report("ESC-T3", "distance between a flight at the fastest warp and one in Coast, for each of 35 years", apart);
}
