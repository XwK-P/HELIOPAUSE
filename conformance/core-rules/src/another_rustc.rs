//! The compiler of this machine under the name of another one. Cargo starts it when RUSTC names it. Only the version that it
//! tells is another, so a test can see what a new compiler does to the core version without having one.

use std::env;
use std::process::{Command, ExitCode, Stdio};

fn main() -> ExitCode {
    let words: Vec<_> = env::args_os().skip(1).collect();
    let mut rustc = Command::new("rustc");
    rustc.args(&words);
    if words != ["-vV"] {
        let ended = rustc.status().expect("the compiler starts");
        return if ended.success() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let said = rustc.stderr(Stdio::inherit()).output().expect("the compiler starts").stdout;
    for line in String::from_utf8(said).expect("it writes text").lines() {
        // Such as `release: 1.100.1` and `commit-hash: 20ddd01716a8…`.
        match line.split_once(": ") {
            Some(("release", number)) => println!("release: {number}-another"),
            Some(("commit-hash", id)) => println!("commit-hash: {}", id.chars().rev().collect::<String>()),
            _ => println!("{line}"),
        }
    }
    ExitCode::SUCCESS
}
