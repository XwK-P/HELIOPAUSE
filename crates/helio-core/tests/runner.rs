//! The core's promises: repeatability, commands and the test sequence.

use helio_core::command::{EventKind, LONGEST_TEST, Refusal};
use helio_core::seen::EnginePhase;
use helio_core::view::{Channel, Step};
use helio_core::*;

const PLAYER: SourceId = SourceId::PLAYER;

fn ms(t: i64) -> SimTime {
    SimTime::from_millis(t)
}

fn stamp(at: i64, seq: u64, cmd: Command) -> Stamped {
    Stamped { at: ms(at), source: PLAYER, seq, cmd }
}

/// Arm at 1 s, fire at 6 s, so the ignition command comes at 16 s.
fn firing(seconds: f64) -> Runner {
    let mut r = Runner::new(World::night_stand(1));
    r.apply(stamp(1000, 0, Command::Arm { seconds })).unwrap();
    r.apply(stamp(6000, 1, Command::Fire)).unwrap();
    r
}

fn refusals(r: &Runner) -> Vec<Refusal> {
    let events = &r.publish().view.events;
    events.iter().filter_map(|e| if let EventKind::Refused { why, .. } = e.kind { Some(why) } else { None }).collect()
}

fn time_of(r: &Runner, kind: EventKind) -> Option<f64> {
    r.publish().view.events.iter().find(|e| e.kind == kind).map(|e| e.at.seconds())
}

#[test]
fn run_01_the_split_between_calls_changes_nothing() {
    let end = 34_000;
    let mut whole = firing(12.0);
    assert_eq!(whole.advance(ms(end)), Progress::Reached(ms(end)));
    let mut tiny = firing(12.0);
    for k in 1..=end / 10 {
        tiny.advance(ms(10 * k));
    }
    assert_eq!(whole.hash(), tiny.hash());
    // Uneven steps that do not fall on the grid, like a program's frames.
    for seed in 1..6u64 {
        let mut r = firing(12.0);
        let (mut t, mut x) = (0i64, seed);
        while t < end * 10_000 {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            t = (t + 1 + (x >> 33) as i64 % 9_000_000).min(end * 10_000);
            r.advance(SimTime(t));
            r.publish();
        }
        assert_eq!(whole.hash(), r.hash(), "seed {seed}");
    }
}

#[test]
fn the_clock_waits_on_the_grid() {
    let mut r = Runner::new(World::night_stand(1));
    assert_eq!(r.advance(SimTime(199_999)), Progress::Reached(ms(10)));
    assert_eq!(r.advance(ms(5)), Progress::Reached(ms(10)));
}

/// The campaign's first firing is in 1951, and the clock counts from the year 2000. The wind follows the clock too, so it
/// isn't compared.
#[test]
fn a_clock_before_2000_changes_nothing_but_the_noise() {
    let start = ms(-1_530_000_000_000);
    let mut then = World::night_stand(1);
    then.clock = start;
    let mut then = Runner::new(then);
    let mut now = Runner::new(World::night_stand(1));
    for (at, seq, cmd) in [(1000, 0, Command::Arm { seconds: 8.0 }), (6000, 1, Command::Fire)] {
        now.apply(stamp(at, seq, cmd)).unwrap();
        then.apply(Stamped { at: SimTime(start.0 + ms(at).0), source: PLAYER, seq, cmd }).unwrap();
    }
    for t in 1..=40 {
        now.advance(ms(1000 * t));
        then.advance(SimTime(start.0 + ms(1000 * t).0));
        let (a, b) = (now.publish(), then.publish());
        assert_eq!((&a.seen.engines, &a.seen.stand), (&b.seen.engines, &b.seen.stand), "{t} s");
        for (a, b) in a.view.readings.iter().zip(&b.view.readings) {
            // Noise is 0.08% of full scale and is cut off at three times that.
            assert!((a.value - b.value).abs() <= 0.0049 * a.full_scale, "{t} s: {a:?} {b:?}");
        }
    }
}

#[test]
fn run_04_a_command_may_be_sent_early_or_at_the_last_moment() {
    let mut early = firing(8.0);
    early.apply(stamp(20_000, 2, Command::Shutdown)).unwrap();
    early.advance(ms(30_000));
    let mut late = Runner::new(World::night_stand(1));
    for (at, seq, cmd) in [(1000, 0, Command::Arm { seconds: 8.0 }), (6000, 1, Command::Fire), (20_000, 2, Command::Shutdown)] {
        late.advance(ms(at - 10));
        late.apply(stamp(at, seq, cmd)).unwrap();
    }
    late.advance(ms(30_000));
    assert_eq!(early.hash(), late.hash());
}

#[test]
fn a_fork_is_exact_and_separate() {
    let mut a = firing(5.0);
    a.advance(ms(17_500));
    let mut b = a.fork();
    assert_eq!(a.hash(), b.hash());
    a.advance(ms(40_000));
    assert_ne!(a.hash(), b.hash());
    b.advance(ms(25_000));
    b.advance(ms(40_000));
    assert_eq!(a.hash(), b.hash());
    assert_eq!(a.publish().view, b.publish().view);
    assert_eq!(a.publish().seen, b.publish().seen);
}

#[test]
fn a_command_changes_the_hash_before_it_takes_hold() {
    let mut a = Runner::new(World::night_stand(1));
    let before = a.hash();
    a.apply(stamp(5000, 0, Command::SetFloodlights(0.5))).unwrap();
    assert_ne!(a.hash(), before);
    assert_ne!(Runner::new(World::night_stand(2)).hash(), before);
}

#[test]
fn malformed_commands_are_turned_away_at_once() {
    let mut r = Runner::new(World::night_stand(1));
    r.advance(ms(100));
    let before = r.hash();
    let mut try_one = |at, seq, cmd| r.apply(stamp(at, seq, cmd)).unwrap_err();
    assert_eq!(try_one(100, 0, Command::Fire), Malformed::TooLate);
    assert_eq!(try_one(200, 1, Command::Fire), Malformed::WrongNumber { expected: 0 });
    assert_eq!(try_one(200, 0, Command::Attend(StandId(9))), Malformed::UnknownTarget);
    for bad in [f64::NAN, 0.0, -1.0, LONGEST_TEST + 1.0, f64::INFINITY] {
        assert_eq!(try_one(200, 0, Command::Arm { seconds: bad }), Malformed::BadValue);
    }
    assert_eq!(try_one(200, 0, Command::SetFloodlights(1.5)), Malformed::BadValue);
    assert_eq!(r.hash(), before);
}

#[test]
fn a_command_in_the_wrong_state_is_refused_with_a_reason() {
    let mut r = Runner::new(World::night_stand(1));
    let plan = [
        (1000, Command::Fire, Some(Refusal::NotArmed)),
        (1100, Command::Shutdown, Some(Refusal::NothingToStop)),
        (2000, Command::Arm { seconds: 4.0 }, None),
        (2100, Command::Arm { seconds: 4.0 }, Some(Refusal::AlreadyArmed)),
        (9000, Command::Fire, None),
        (9100, Command::Fire, Some(Refusal::CountRunning)),
        (9200, Command::SetDeluge(false), Some(Refusal::DelugeNeeded)),
        (20_000, Command::Arm { seconds: 4.0 }, Some(Refusal::EngineRunning)),
        (20_100, Command::SetDeluge(false), Some(Refusal::DelugeNeeded)),
        (24_000, Command::Fire, Some(Refusal::StandNotSafe)),
        (24_100, Command::Shutdown, Some(Refusal::NothingToStop)),
    ];
    for (seq, (at, cmd, _)) in plan.iter().enumerate() {
        r.apply(stamp(*at, seq as u64, *cmd)).unwrap();
    }
    r.advance(ms(50_000));
    let wanted: Vec<_> = plan.iter().filter_map(|p| p.2).collect();
    assert_eq!(refusals(&r), wanted);
    assert!(wanted.iter().all(|w| w.reason().ends_with('.')));
}

#[test]
fn the_buttons_tell_what_a_command_would_do() {
    let mut r = Runner::new(World::night_stand(1));
    let buttons = |r: &Runner| r.publish().view.buttons;
    assert_eq!(buttons(&r).arm, Ok(()));
    assert_eq!(buttons(&r).fire, Err(Refusal::NotArmed));
    r.apply(stamp(10, 0, Command::Arm { seconds: 14.0 })).unwrap();
    r.advance(ms(5000));
    assert_eq!(buttons(&r).fire, Ok(()));
    assert_eq!(buttons(&r).arm, Err(Refusal::AlreadyArmed));
    assert_eq!(buttons(&r).shutdown, Ok(()));
}

#[test]
fn the_sequence_runs_in_order() {
    let mut r = firing(14.0);
    r.advance(ms(50_000));
    let at = |kind| time_of(&r, kind).unwrap_or_else(|| panic!("{kind:?} never happened"));
    assert_eq!(at(EventKind::CountStarted), 6.0);
    assert_eq!(at(EventKind::DelugeOn), 11.0);
    assert_eq!(at(EventKind::TanksPressurized), 13.0);
    assert_eq!(at(EventKind::IgniterLit), 16.0);
    assert_eq!(at(EventKind::MainValvesOpen), 16.3);
    assert_eq!(at(EventKind::ChamberLit), 16.31);
    assert!((17.02..17.12).contains(&at(EventKind::Mainstage)));
    assert_eq!(at(EventKind::Cutoff(command::CutoffCause::PlannedDuration)), 30.0);
    assert!((33.19..33.22).contains(&at(EventKind::ValvesClosed)));
    assert_eq!(at(EventKind::PurgeStarted), 36.5);
    assert_eq!(at(EventKind::DelugeOff), 40.0);
    assert!((42.0..45.0).contains(&at(EventKind::StandSafe)));
}

#[test]
fn water_switched_by_hand_is_logged_as_it_flows() {
    let mut r = Runner::new(World::night_stand(1));
    let plan = [(500, Command::SetDeluge(true)), (1000, Command::Arm { seconds: 4.0 }), (2000, Command::Fire), (60_000, Command::SetDeluge(false))];
    for (seq, (at, cmd)) in plan.into_iter().enumerate() {
        r.apply(stamp(at, seq as u64, cmd)).unwrap();
    }
    r.advance(ms(50_000));
    assert_eq!((time_of(&r, EventKind::DelugeOn), time_of(&r, EventKind::DelugeOff)), (Some(0.5), None));
    r.advance(ms(61_000));
    assert_eq!(time_of(&r, EventKind::DelugeOff), Some(60.0));
}

#[test]
fn the_loop_calls_the_test_and_the_stand_ends_safe() {
    let mut r = firing(14.0);
    r.advance(ms(50_000));
    let view = r.publish().view;
    assert_eq!((view.step, view.tests, view.clock), (Step::Safe, 1, Some(14.0)));
    assert_eq!(view.buttons.arm, Ok(()));
    let lines: Vec<&str> = view.callouts.iter().map(|c| c.line.as_str()).collect();
    let wanted = [
        "All personnel stand clear.",
        "Recorders on.",
        "Three.",
        "Two.",
        "One.",
        "Ignition.",
        "Mainstage.",
        "Shutdown.",
        "Shutdown at fourteen seconds. All channels recorded. Good test.",
    ];
    assert_eq!(lines, wanted);
}

#[test]
fn the_vent_smokes_until_the_tanks_are_pressurized_3_s_before_zero() {
    // The second count follows a long run, so the tanks hold much more gas that has to be brought up to pressure.
    let mut r = firing(30.0);
    r.apply(stamp(60_000, 2, Command::Arm { seconds: 2.0 })).unwrap();
    r.apply(stamp(61_000, 3, Command::Fire)).unwrap();
    for zero in [16_000, 71_000] {
        let mut vapor = 0.0;
        for t in (zero - 9_000..zero - 3_000).step_by(10) {
            r.advance(ms(t));
            vapor += 0.01 * r.publish().seen.stand.tank_vent;
        }
        assert!((0.30..0.40).contains(&vapor), "{vapor} kg");
        for t in (zero - 2_990..=zero).step_by(10) {
            r.advance(ms(t));
            assert_eq!(r.publish().seen.stand.tank_vent, 0.0, "{} ms before zero", zero - t);
        }
        let view = r.publish().view;
        for channel in [Channel::OxygenTankPressure, Channel::AlcoholTankPressure] {
            let tank = view.reading(channel).unwrap();
            assert!((tank.value / tank.rated.unwrap() - 1.0).abs() < 0.03, "{tank:?}");
        }
    }
}

#[test]
fn what_is_seen_follows_the_test() {
    let mut r = firing(6.0);
    let mut soft = false;
    for k in 1..=4600 {
        r.advance(ms(10 * k));
        let p = r.publish();
        let (e, stand) = (p.seen.engines[0], p.seen.stand);
        let t = 0.01 * k as f64 - 16.0;
        let plume = e.plume;
        let all = [e.chamber, e.lazy_flow, e.turbine_exhaust, plume.exit_pressure, plume.exit_temperature, plume.exit_velocity, plume.thrust, plume.mass_flow];
        assert!(all.iter().all(|x| x.is_finite() && *x >= 0.0), "at {t}: {all:?}");
        assert!(plume.separation_radius <= plume.exit_radius && plume.exit_mach < 3.0);
        assert_eq!(stand.beacon, p.view.step != Step::Safe);
        if e.phase == EnginePhase::Mainstage {
            assert!(stand.deluge_flow == 180.0 && plume.separation_radius == plume.exit_radius);
            assert_eq!(e.lazy_flow, 0.0);
        }
        soft |= e.phase == EnginePhase::Spool && plume.soot_fraction > 5e-5 && plume.separation_radius < 0.8 * plume.exit_radius;
    }
    assert!(soft, "a soft, sooty flame before the nozzle fills");
}

#[test]
fn cutoff_at_any_moment_leads_back_to_a_safe_stand() {
    // From the count, through ignition and spool-up, into steady running.
    for at in (6500..19_000).step_by(430) {
        let mut r = firing(20.0);
        r.apply(stamp(at, 2, Command::Shutdown)).unwrap();
        r.advance(ms(at + 20_000));
        let p = r.publish();
        assert_eq!(p.view.step, Step::Safe, "cut at {at} ms");
        assert!(p.seen.engines[0].chamber < 1e-9);
        assert!(refusals(&r).is_empty());
        assert_eq!(time_of(&r, EventKind::StoodDown).is_some(), at < 16_000);
    }
}

#[test]
fn a_long_plan_after_a_long_run_waits_for_loading() {
    let mut r = firing(50.0);
    r.apply(stamp(90_000, 2, Command::Arm { seconds: 50.0 })).unwrap();
    r.apply(stamp(350_000, 3, Command::Arm { seconds: 50.0 })).unwrap();
    r.apply(stamp(355_000, 4, Command::Fire)).unwrap();
    r.advance(ms(400_000));
    assert_eq!(refusals(&r), [Refusal::NotEnoughPropellant]);
    assert_eq!(r.publish().view.tests, 2);
}

/// A quick cutoff leaves the pumps spinning. They have stopped by the time the stand can be armed again.
#[test]
fn a_test_after_an_early_cutoff_fires() {
    let mut r = firing(20.0);
    r.apply(stamp(17_500, 2, Command::Shutdown)).unwrap();
    while r.publish().view.step != Step::Safe {
        r.advance(SimTime(r.publish().view.time.0 + ms(10).0));
    }
    let after = |t: i64| SimTime(r.publish().view.time.0 + ms(t).0);
    let (arm, fire, look) = (after(10), after(20), after(14_000));
    r.apply(Stamped { at: arm, ..stamp(0, 3, Command::Arm { seconds: 4.0 }) }).unwrap();
    r.apply(Stamped { at: fire, ..stamp(0, 4, Command::Fire) }).unwrap();
    r.advance(look);
    assert_eq!(r.publish().seen.engines[0].phase, EnginePhase::Mainstage);
}

/// The World's digest tells apart two refusals at the same moment.
#[test]
fn what_an_event_said_is_in_the_digest() {
    let after = |command: Command| {
        let mut r = Runner::new(World::night_stand(1));
        r.apply(stamp(1000, 0, command)).unwrap();
        r.advance(ms(2000));
        assert_eq!(refusals(&r).len(), 1);
        r.hash()
    };
    assert_ne!(after(Command::Fire), after(Command::Shutdown));
}

/// Full tanks hold the longest test there is.
#[test]
fn full_tanks_allow_the_longest_test() {
    let mut r = firing(LONGEST_TEST);
    r.advance(ms(20_000));
    assert!(refusals(&r).is_empty());
    assert_eq!(r.publish().view.step, Step::Mainstage);
}

#[test]
fn instruments_read_close_to_the_truth_but_not_exactly() {
    let mut r = firing(10.0);
    r.advance(ms(22_000));
    let p = r.publish();
    let truth = p.seen.engines[0].chamber_pressure;
    let reading = p.view.reading(Channel::ChamberPressure).unwrap();
    assert!((reading.value / truth - 1.0).abs() < 0.025);
    assert_ne!(reading.value, truth);
    assert!(p.view.readings.iter().all(|r| !r.outside_limits()), "{:?}", p.view.readings);
    let thrust = p.view.reading(Channel::Thrust).unwrap();
    assert!((85e3..101e3).contains(&thrust.value));
}

#[test]
fn the_rated_exhaust_is_what_steady_running_settles_to() {
    let mut r = firing(20.0);
    let rated = r.rated_exhaust();
    r.advance(ms(24_000));
    let (mut pressure, mut flow, mut thrust) = (0.0, 0.0, 0.0);
    for k in 1..=1000 {
        r.advance(ms(24_000 + 10 * k));
        let plume = r.publish().seen.engines[0].plume;
        pressure += plume.exit_pressure / 1000.0;
        flow += plume.mass_flow / 1000.0;
        thrust += plume.thrust / 1000.0;
        assert_eq!(plume.exit_angle, rated.exit_angle);
        assert_eq!(plume.separation_radius, rated.separation_radius);
        assert!((plume.exit_mach / rated.exit_mach - 1.0).abs() < 0.01);
        assert!((plume.exit_temperature / rated.exit_temperature - 1.0).abs() < 0.02);
    }
    for (got, wanted) in [(pressure, rated.exit_pressure), (flow, rated.mass_flow), (thrust, rated.thrust)] {
        assert!((got / wanted - 1.0).abs() < 0.005, "{got}, rated {wanted}");
    }
    assert_eq!(rated, r.rated_exhaust());
}
