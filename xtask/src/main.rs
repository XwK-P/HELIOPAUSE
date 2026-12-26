//! The project's own commands: `cargo xtask verify`, `verify --fast`, `deps` and `web`.

mod deps;
mod run;
mod size;
mod table;
mod verify;
mod web;

use std::process::ExitCode;

const HELP: &str = "\
cargo xtask verify          every check a change must pass
cargo xtask verify --fast   the checks that take seconds
cargo xtask deps            only the table of who may depend on whom
cargo xtask web [FOLDER]    the browser version, as a folder of files (target/web)";

fn main() -> ExitCode {
    // Every check reads the whole repository, wherever it was started from.
    if let Err(e) = std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/..")) {
        eprintln!("the repository has moved since xtask was built: {e}");
        return ExitCode::from(2);
    }
    let words: Vec<String> = std::env::args().skip(1).collect();
    let passed = match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["verify"] => verify::run(false),
        ["verify", "--fast"] => verify::run(true),
        ["deps"] => report(&deps::check()),
        ["web"] => finished(web::build(&run::root().join("target/web"))),
        ["web", folder] => finished(web::build(&std::env::current_dir().unwrap_or_default().join(folder))),
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    if passed { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn finished(done: Result<(), String>) -> bool {
    report(&done.err().into_iter().collect::<Vec<_>>())
}

/// Prints what is wrong and says whether nothing was.
fn report(problems: &[String]) -> bool {
    for p in problems {
        eprintln!("{p}");
    }
    problems.is_empty()
}
