//! A throwaway landing for experiment X-08: the same numbers on every machine? README.md says what it is and isn't.

mod landing;
mod others;
mod soil;

use std::process::Command;

use helio_math::DVec3;
use helio_math::digest::Digest;

/// The lines of the file: flight, moment, question and answer.
pub struct Sheet {
    lines: Vec<String>,
}

impl Sheet {
    fn say(&mut self, flight: &str, moment: &str, what: &str, is: &str) {
        self.lines.push(format!("{flight}\t{moment}\t{what}\t{is}"));
    }

    /// Each number with all its digits.
    pub fn numbers(&mut self, flight: &str, moment: &str, what: &str, numbers: &[f64]) {
        self.say(flight, moment, what, &format!("{numbers:?}"));
    }

    pub fn hash(&mut self, flight: &str, moment: &str, digest: Digest) {
        self.say(flight, moment, "hash", &format!("{:016x}", digest.finish()));
    }
}

/// The numbers of some vectors in one list.
pub fn list(vectors: &[DVec3]) -> Vec<f64> {
    vectors.iter().flat_map(|v| v.to_array()).collect()
}

/// As `conformance/same-bits` names its machines.
fn machine() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "aarch64") => "arm",
        ("macos", _) => "mac",
        (system, _) => system,
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the name of the file to write");
    let commit = Command::new("git").args(["rev-parse", "HEAD"]).output().ok().filter(|done| done.status.success());
    let commit = commit.map_or("unknown".into(), |done| String::from_utf8_lossy(&done.stdout).trim().to_string());
    let mut sheet = Sheet { lines: Vec::new() };
    landing::all(&mut sheet);
    others::wheels(&mut sheet);
    others::dockings(&mut sheet);
    let head = format!("same-bits 1\nmachine\t{}\nprocessor\t{}\ncommit\t{commit}\n", machine(), std::env::consts::ARCH);
    let text = format!("{head}{}\nend\t{}\n", sheet.lines.join("\n"), sheet.lines.len());
    std::fs::write(&path, text).expect("the file can be written");
    println!("{} answers in {path}", sheet.lines.len());
}
