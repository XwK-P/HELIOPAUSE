//! The headless program: runs the simulation without a picture (docs/tech/07, section 4).

mod firing;

use std::process::ExitCode;

const HELP: &str = "\
helio run first-static-firing [--csv FILE] [--seconds N] [--seed N]
helio check [--seconds N] [--seed N]

run    writes one row every 10 ms and prints a summary
check  prints the steady values against their limits, and fails if one is outside";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match command(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("{message}\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}

fn command(args: &[String]) -> Result<bool, String> {
    let mut words = args.iter().map(String::as_str);
    let verb = words.next().ok_or("What should helio do?")?;
    if verb == "run" {
        match words.next() {
            Some("first-static-firing") => {}
            other => return Err(format!("There is no scenario called {}.", other.unwrap_or("nothing"))),
        }
    } else if verb != "check" {
        return Err(format!("helio cannot {verb}."));
    }
    let mut test = firing::Test::default();
    let mut csv = None;
    while let Some(option) = words.next() {
        let value = words.next().ok_or(format!("{option} needs a value."))?;
        match option {
            "--csv" if verb == "run" => csv = Some(value),
            "--seconds" => test.seconds = number(option, value)?,
            "--seed" => test.seed = number(option, value)?,
            _ => return Err(format!("{option} is not an option of helio {verb}.")),
        }
    }
    let trace = test.run()?;
    if let Some(path) = csv {
        trace.write(path).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(trace.report(verb == "check"))
}

fn number<T: std::str::FromStr>(option: &str, value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("{option} needs a number, not {value}."))
}
