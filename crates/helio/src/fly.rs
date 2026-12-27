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
            eprintln!("{} is {:?} {} from {} and not below {}.", check.id, outcome.value, outcome.unit, check.from, check.below);
            code = ExitCode::from(FAILED);
        }
    }
    Ok(code)
}

/// Flies to the end, or returns the exit code of the limit that it broke.
fn fly(probe: &mut Probe, until: SimTime, options: &Options) -> Result<Option<u8>, String> {
    let begun = Instant::now();
    let crash = options.crash_at.unwrap_or(SimTime(i64::MAX));
    while probe.clock() < until {
        probe.call(until.min(crash.min(until).ceil_to_grid()), Effort { passes: PASSES, look_ahead: SimDuration(0) })?;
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
    }
    Ok(None)
}

fn judge<'a>(probe: &Probe, check: &'a Check, repeat: String) -> Result<Outcome<'a>, String> {
    let Quantity::Distance = check.quantity;
    let from = FrameId::Body(body(probe.sky(), &check.from)?);
    let value = probe.truth(from).map(|(state, _)| state.r.length());
    Ok(Outcome {
        schema: "helio.result.1",
        check: &check.id,
        status: if value.is_some_and(|value| value < check.below) { "pass" } else { "fail" },
        quantity: check.quantity,
        value,
        limit: check.below,
        unit: "m",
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
