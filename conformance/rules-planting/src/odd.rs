//! The cases that can't be planted on every system, each with the reason. Such a case is tried there all the same, and judged
//! if it could be planted. An entry that fits no case is a failure everywhere.

use Among::{Candidate, Guard, OwnEdit, Register, Touched};

/// Which cases an entry is among, because two tests may have a case of the same name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Among {
    /// TST-01, the guard.
    Guard,
    /// TST-01, the guard and the merge job on a change of the guard itself.
    OwnEdit,
    /// TST-01, the merge job.
    Candidate,
    /// TST-01, the nightly list.
    Touched,
    /// TST-02, the register.
    Register,
}

pub struct Reason {
    pub systems: &'static [&'static str],
    pub why: &'static str,
    /// What the error of planting has to hold. Another one is a failure there too.
    pub error: &'static str,
}

/// The error for a name that came out in other letters.
pub const OTHER_LETTERS: &str = "stands there in other letters";
/// The error for a link that came out as a plain file or leads elsewhere. No reason takes it, so it always counts.
pub const NO_LINK: &str = "is no link to";

const CAPITALS: Reason = Reason { systems: &["macos", "windows"], why: "names that differ only in capitals are one name there", error: OTHER_LETTERS };
const SIGNS: Reason = Reason { systems: &["windows"], why: "no name can hold a line feed, a quote or a star there", error: "(os error 123)" };

/// Linux can hold them all, so no entry may name it.
pub const LIST: &[(Among, &str, &Reason)] = &[
    (Guard, "code, and Goldens/earth.txt", &CAPITALS),
    (Guard, "code, and crates/pump/.Cargo/config.toml", &CAPITALS),
    (Guard, "code, and crates/pump/Rust-Toolchain.toml", &CAPITALS),
    (Guard, "code, and xtask/cargo.toml", &CAPITALS),
    (Guard, "code, and XTASK/Cargo.toml", &CAPITALS),
    (Guard, "in the folder, a link in the place of the root manifest, whose path reads as one", &SIGNS),
    (Guard, "in the folder, a link in the place of the guard's manifest, whose path reads as one", &SIGNS),
    (Guard, "in the folder, a link in the place of a workflow file, whose path reads as a good one", &SIGNS),
    (Guard, "in the folder, a bad workflow file, and a name with a line feed before it", &SIGNS),
    (Guard, "in the folder, code, and a protected file with a line feed in its name", &SIGNS),
    (Guard, "in a commit, a link in the place of the root manifest, whose path reads as one", &SIGNS),
    (Guard, "in a commit, a link in the place of the guard's manifest, whose path reads as one", &SIGNS),
    (Guard, "in a commit, a link in the place of a workflow file, whose path reads as a good one", &SIGNS),
    (Guard, "in a commit, a bad workflow file, and a name with a line feed before it", &SIGNS),
    (Guard, "in a commit, code, and a protected file with a line feed in its name", &SIGNS),
    (OwnEdit, "a guard in capitals, and code", &CAPITALS),
    (OwnEdit, "a guard in capitals, and code in another commit", &CAPITALS),
    (OwnEdit, "candidate: a guard in capitals, and code", &CAPITALS),
    (OwnEdit, "candidate: a guard in capitals, after a commit of code", &CAPITALS),
    (Candidate, "candidate: Docs/a.md alone", &CAPITALS),
    (Candidate, "candidate: Docs/a.md with a document", &CAPITALS),
    (Candidate, "candidate: a link in the place of the root manifest, whose path reads as one, and the technical director's word: false", &SIGNS),
    (Candidate, "candidate: a link in the place of the root manifest, whose path reads as one, and the technical director's word: true", &SIGNS),
    (Candidate, "candidate: a link in the place of the guard's manifest, whose path reads as one, and the technical director's word: false", &SIGNS),
    (Candidate, "candidate: a link in the place of the guard's manifest, whose path reads as one, and the technical director's word: true", &SIGNS),
    (Candidate, "candidate: a link in the place of a workflow file, whose path reads as a good one, and the technical director's word: false", &SIGNS),
    (Candidate, "candidate: a link in the place of a workflow file, whose path reads as a good one, and the technical director's word: true", &SIGNS),
    (Candidate, "candidate: a bad workflow file, a name with a line feed before it, and the technical director's word: false", &SIGNS),
    (Candidate, "candidate: a bad workflow file, a name with a line feed before it, and the technical director's word: true", &SIGNS),
    (Touched, "touched: names with capitals, accents and a space", &CAPITALS),
    (Register, "a looser limit, and main has a document with a line feed in its name", &SIGNS),
    (Register, "a stricter limit without its line, and main has a document with a line feed in its name", &SIGNS),
    (Register, "a stricter limit with its line, and main has a document with a line feed in its name", &SIGNS),
    (Register, "a looser limit, and main has a table of the register with a line feed in its name", &SIGNS),
    (Register, "a stricter limit without its line, and main has a table of the register with a line feed in its name", &SIGNS),
    (Register, "a stricter limit with its line, and main has a table of the register with a line feed in its name", &SIGNS),
];

/// The names of the cases in the list.
pub fn names(among: Among) -> impl Iterator<Item = &'static str> {
    LIST.iter().filter(move |entry| entry.0 == among).map(|entry| entry.1)
}

/// Why this case is left out on this system, after `error` when it was planted. None means that the error counts.
pub fn left_out(system: &str, among: Among, name: &str, error: &str) -> Option<&'static str> {
    let entry = LIST.iter().find(|entry| entry.0 == among && entry.1 == name)?;
    let here = system != "linux" && entry.2.systems.contains(&system);
    (here && error.contains(entry.2.error)).then_some(entry.2.why)
}
