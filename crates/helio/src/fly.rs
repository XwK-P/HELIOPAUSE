//! `helio run` with a scenario file: flies it to a time and says whether its checks hold.

use std::process::ExitCode;
use std::time::{Duration, Instant};

use helio_frames::FrameId;
use helio_sched::Effort;
use helio_time::{SimDuration, SimTime};
use serde::Serialize;

use crate::probe::Probe;
use crate::scenario::{Check, Expected, Quantity, Scenario, body, known};

/// docs/tech/07, section 4.
const FAILED: u8 = 1;
const TOO_MUCH_WORK: u8 = 4;
const TOO_LATE: u8 = 5;

/// The limits are looked at after this many passes, each of which computes about one step of the craft.
const PASSES: u32 = 1;

#[derive(Default)]
struct Options {
    until: Option<SimTime>,
    crash_at: Option<SimTime>,
    work: Option<u64>,
    seconds: Option<Duration>,
}

/// What `docs/tech/07`, section 4, says about one quantity.
#[derive(Serialize)]
struct Outcome<'a> {
    schema: &'static str,
    check: &'a str,
    status: &'static str,
    quantity: Quantity,
    /// `null` if there is nothing left to measure.
    value: Option<f64>,
    limit: f64,
    unit: &'static str,
    /// The commit, if the build was told one.
    build: Option<&'static str>,
    hash: String,
    repeat: String,
}

pub fn run(path: &str, options: &[String]) -> Result<ExitCode, String> {
    let scenario = Scenario::read(path)?;
    let start = scenario.world.clock;
    let options = Options::read(options, start)?;
    let until = known(&scenario.data.ephemeris, options.until.ok_or("--until is missing.")?)?;
    if !until.is_on_grid() {
        return Err("The clock only stops at whole hundredths of a second.".into());
    }
    let mut probe = Probe::new(&scenario);
    if let Some(over) = fly(&mut probe, until, &options)? {
        return Ok(ExitCode::from(over));
    }
    let mut code = ExitCode::SUCCESS;
    for check in &scenario.checks {
        let outcome = judge(&probe, check, format!("helio run {path} --until {}", until.0))?;
        println!("{}", serde_json::to_string(&outcome).map_err(|e| e.to_string())?);
        if outcome.status == "fail" && check.state == Expected::Passing {
            let what = outcome.value.map_or("the craft is gone".into(), |value| format!("{value} m from {}, not below {}", check.from, check.below));
            eprintln!("{}: {what}.", check.id);
            code = ExitCode::from(FAILED);
        }
    }
    Ok(code)
}

/// Flies to the end, which must be a grid time, or returns the exit code of the limit that it broke.
fn fly(probe: &mut Probe, until: SimTime, options: &Options) -> Result<Option<u8>, String> {
    let begun = Instant::now();
    let crash = options.crash_at.unwrap_or(SimTime(i64::MAX));
    loop {
        if probe.clock() >= crash {
            panic!("The clock is at {}, and --crash-at asked for a crash.", probe.clock().0);
        }
        if options.work.is_some_and(|most| probe.runner.evaluations() > most) {
            eprintln!("The flight needs more than the work allowed. It got to {}.", probe.clock().0);
            return Ok(Some(TOO_MUCH_WORK));
        }
        if options.seconds.is_some_and(|most| begun.elapsed() > most) {
            eprintln!("The flight takes longer than allowed. It got to {}.", probe.clock().0);
            return Ok(Some(TOO_LATE));
        }
        if probe.clock() >= until {
            return Ok(None);
        }
        probe.call(crash.min(until).ceil_to_grid(), Effort { passes: PASSES, look_ahead: SimDuration(0) })?;
    }
}

fn judge<'a>(probe: &Probe, check: &'a Check, repeat: String) -> Result<Outcome<'a>, String> {
    let Quantity::Distance = check.quantity;
    let from = FrameId::Body(body(probe.sky(), &check.from)?);
    let value = probe.truth(from).ok().map(|(state, _)| state.r.length());
    Ok(Outcome {
        schema: "helio.result.1",
        check: &check.id,
        status: if value.is_some_and(|value| value < check.below) { "pass" } else { "fail" },
        quantity: check.quantity,
        value,
        limit: check.below,
        unit: "m",
        build: option_env!("HELIO_BUILD"),
        hash: format!("{:016x}", probe.runner.hash().0),
        repeat,
    })
}

impl Options {
    fn read(words: &[String], start: SimTime) -> Result<Options, String> {
        let mut options = Options::default();
        for pair in words.chunks(2) {
            let [option, value] = pair else { return Err(format!("{} needs a value.", pair[0])) };
            let is_new = match option.as_str() {
                "--until" => options.until.replace(time(option, value, start)?).is_none(),
                "--crash-at" => options.crash_at.replace(time(option, value, start)?).is_none(),
                "--work" => options.work.replace(crate::number(option, value)?).is_none(),
                "--seconds" => options.seconds.replace(seconds(value)?).is_none(),
                _ => return Err(format!("{option} is not an option of helio run.")),
            };
            if !is_new {
                return Err(format!("{option} is there twice."));
            }
        }
        Ok(options)
    }
}

fn time(option: &str, value: &str, start: SimTime) -> Result<SimTime, String> {
    let at = SimTime(crate::number(option, value)?);
    if at < start { Err(format!("{option} is before the start of the scenario.")) } else { Ok(at) }
}

fn seconds(value: &str) -> Result<Duration, String> {
    Duration::try_from_secs_f64(crate::number("--seconds", value)?).map_err(|e| format!("--seconds: {e}."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::tests::GOOD;

    fn read(words: &str) -> Result<Options, String> {
        Options::read(&words.split(' ').map(String::from).collect::<Vec<_>>(), SimTime(100))
    }

    #[test]
    fn options_come_once_with_a_value_and_no_earlier_than_the_start() {
        assert!(read("--until 100 --crash-at 100 --work 0 --seconds 0.5").is_ok());
        for bad in ["--until", "--until 99", "--until 100 --until 100", "--work -1", "--seconds -1", "--seconds nan", "--csv file"] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_work_allowed_may_be_used_up() {
        let scenario = Scenario::from_text(GOOD).expect("it can be used");
        let until = scenario.world.clock.plus(SimDuration::from_seconds(3600)).ceil_to_grid();
        let flown = |work| {
            let mut probe = Probe::new(&scenario);
            let over = fly(&mut probe, until, &Options { work, ..Options::default() }).expect("it flies");
            (over, probe.runner.evaluations())
        };
        let (_, needed) = flown(None);
        assert!(needed > 0);
        assert_eq!([flown(Some(needed)).0, flown(Some(needed - 1)).0], [None, Some(TOO_MUCH_WORK)]);
    }

    #[test]
    fn a_check_holds_below_its_limit_and_not_at_it() {
        let probe = Probe::new(&Scenario::from_text(GOOD).expect("it can be used"));
        for (below, status) in [(2.0e6, "fail"), (2.0e6f64.next_up(), "pass")] {
            let check = Check { id: "X".into(), quantity: Quantity::Distance, from: "rock".into(), below, state: Expected::Passing };
            let outcome = judge(&probe, &check, String::new()).expect("there is a rock");
            assert_eq!((outcome.value, outcome.status), (Some(2.0e6), status));
        }
    }

    /// The clock only stops at whole hundredths of a second.
    #[test]
    #[should_panic(expected = "The clock is at 200000, ")]
    fn it_crashes_at_the_first_grid_time_that_is_not_before_the_one_asked_for() {
        let scenario = Scenario::from_text(&GOOD.replace("\"1977-09-05T12:56:00Z\"", "0")).expect("it can be used");
        // The time allowed ends the test if the clock never gets there.
        let options = Options { crash_at: Some(SimTime(100_001)), seconds: Some(Duration::from_secs(5)), ..Options::default() };
        let _ = fly(&mut Probe::new(&scenario), SimTime(10_000_000), &options);
    }

    /// One call is enough. If it said nothing, `helio` would go on calling for good.
    #[test]
    #[should_panic(expected = "The craft's numbers aren't finite soon after 0.")]
    fn a_craft_whose_numbers_are_not_finite_is_a_crash() {
        let mut scenario = Scenario::from_text(&GOOD.replace("\"1977-09-05T12:56:00Z\"", "0")).expect("it can be used");
        scenario.world.crafts.0.values_mut().for_each(|craft| craft.coast.state.r.x = f64::NAN);
        let _ = Probe::new(&scenario).call(SimTime(10_000_000), Effort { passes: 1, look_ahead: SimDuration(0) });
    }

    #[test]
    #[should_panic(expected = "--crash-at asked for a crash")]
    fn it_crashes_also_if_that_is_asked_for_at_the_start() {
        let scenario = Scenario::from_text(GOOD).expect("it can be used");
        let start = scenario.world.clock;
        let _ = fly(&mut Probe::new(&scenario), start, &Options { crash_at: Some(start), ..Options::default() });
    }
}
