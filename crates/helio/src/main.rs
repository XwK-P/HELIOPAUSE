//! The headless program: runs the simulation without a picture (docs/tech/07, section 4).

mod drive;
mod firing;
mod fly;
mod probe;
mod scenario;

use std::io::Write;
use std::process::ExitCode;

const HELP: &str = "\
helio run FILE --until TICKS [--crash-at TICKS] [--work N] [--seconds S]
helio drive FILE
helio run first-static-firing [--csv FILE] [--seconds N] [--seed N]
helio check [--seconds N] [--seed N]

run    flies the craft of a scenario file to a time and prints whether its checks hold, or fires the
       engine, writes one row every 10 ms and prints a summary
drive  reads requests about a scenario from standard input and answers them, in lines of JSON
check  prints the steady values of the firing against their limits, and fails if one is outside

It ends with 0 if all is well, 1 if a check fails, 2 if the file or the command can't be used, 3 after a
crash, 4 over the work allowed and 5 over the time allowed.";

/// docs/tech/07, section 4.
const BAD_INPUT: u8 = 2;
const CRASH: u8 = 3;

fn main() -> ExitCode {
    // The message of the panic is already written when it gets here.
    match std::panic::catch_unwind(|| command(&words()?)) {
        Ok(Ok(code)) => code,
        Ok(Err(message)) => {
            // Whether anybody reads this changes nothing.
            let _ = writeln!(std::io::stderr(), "{message}\n\nhelio help tells what it understands.");
            ExitCode::from(BAD_INPUT)
        }
        Err(_) => ExitCode::from(CRASH),
    }
}

/// What stands behind the name of the program.
fn words() -> Result<Vec<String>, String> {
    std::env::args_os().skip(1).map(|word| word.into_string().map_err(|word| format!("{} is not text.", word.display()))).collect()
}

fn command(args: &[String]) -> Result<ExitCode, String> {
    let verb = args.first().ok_or("What should helio do?")?;
    match (verb.as_str(), &args[1..]) {
        ("help" | "--help", _) => {
            println!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        ("check", options) => fire(true, options),
        ("run", [what, options @ ..]) if what == "first-static-firing" => fire(false, options),
        ("run", [file, options @ ..]) => fly::run(file, options),
        ("drive", [file]) => drive::drive(file).map(|()| ExitCode::SUCCESS),
        ("run" | "drive", _) => Err(format!("helio {verb} needs one scenario file.")),
        _ => Err(format!("helio cannot {verb}.")),
    }
}

/// The first engine on its stand. A check only prints the steady values.
fn fire(is_check: bool, options: &[String]) -> Result<ExitCode, String> {
    let mut test = firing::Test::default();
    let mut csv = None;
    for pair in options.chunks(2) {
        let [option, value] = pair else { return Err(format!("{} needs a value.", pair[0])) };
        match option.as_str() {
            "--csv" if !is_check => csv = Some(value),
            "--seconds" => test.seconds = number(option, value)?,
            "--seed" => test.seed = number(option, value)?,
            _ => return Err(format!("The firing has no option {option}.")),
        }
    }
    let trace = test.run()?;
    if let Some(path) = csv {
        trace.write(path).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(if trace.report(is_check) { ExitCode::SUCCESS } else { ExitCode::from(1) })
}

fn number<T: std::str::FromStr>(option: &str, value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("{option} needs a number, not {value}."))
}
