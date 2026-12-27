//! The software driver's settings. It reads them when it is loaded, so they belong to a whole program.

use std::process::{Command, ExitCode, ExitStatus};

/// Instructions that every 64-bit processor for a computer has had since about 2008, and shaders built afresh each time.
const SETTINGS: [(&str, &str); 2] = [("GALLIUM_OVERRIDE_CPU_CAPS", "sse4.1"), ("MESA_SHADER_CACHE_DISABLE", "true")];

fn is_pinned() -> bool {
    SETTINGS.iter().all(|(name, value)| std::env::var(name).is_ok_and(|v| v == *value))
}

fn this_program() -> Command {
    Command::new(std::env::current_exe().expect("a program knows where it is"))
}

fn again(args: impl IntoIterator<Item = String>) -> ExitStatus {
    this_program().args(args).envs(SETTINGS).status().expect("a program can start itself again")
}

/// Runs this program again with the settings and says how that ended, or None if it has them already.
pub fn rerun_pinned() -> Option<ExitCode> {
    let ended = |status: ExitStatus| {
        // Killed, as by a driver that crashes. Nothing else would say so.
        if status.code().is_none() {
            eprintln!("the drawing ended early: {status}");
        }
        if status.success() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    };
    (!is_pinned()).then(|| ended(again(std::env::args().skip(1))))
}

/// Runs the body of the test `name` with the settings, by starting that one test again in a program of its own.
///
/// # Panics
/// If the test fails there, or if no test has this name.
pub fn pinned(name: &str, body: impl FnOnce()) {
    if is_pinned() {
        return body();
    }
    // A program of tests that finds none to run ends well.
    let list = this_program().args(["--exact", name, "--list"]).output().expect("a program can start itself again");
    if !String::from_utf8_lossy(&list.stdout).lines().any(|line| line == format!("{name}: test")) {
        panic!("no test is named {name}");
    }
    if !again([name, "--exact", "--nocapture"].map(str::to_owned)).success() {
        panic!("{name} failed with the pinned driver. What it printed says why");
    }
}
