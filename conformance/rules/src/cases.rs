//! Runs the program on planted copies and counts where it is wrong.

use std::io::Write;
use std::ops::AddAssign;
use std::process::Command;
use std::sync::Mutex;
use std::{env, thread};

use conformance_register::REPORTS;

use crate::{Folder, Planted};

const PROGRAM: &str = "XTASK";

/// Whether there is a program to test. `cargo xtask conform` names it. A plain `cargo test` doesn't, and then a test
/// ends without a report, which counts as not measured.
pub fn ready() -> bool {
    let set = env::var_os(PROGRAM).is_some();
    if !set {
        println!("not measured: {PROGRAM} names no program. Use cargo xtask conform");
    }
    set
}

pub struct Outcome {
    code: Option<i32>,
    complaint: String,
    /// Everything it printed.
    said: String,
}

/// Runs one command of the program on a folder.
pub fn xtask(folder: &Folder, words: &[String]) -> Result<Outcome, String> {
    // Not started inside the folder, so that a check which forgets --in reads the wrong repository and is found out.
    start(words, |command| command.arg("--in").arg(folder.path()))
}

/// Runs it as `cargo xtask` does in `folder`: only Cargo's variable says which repository it is. `elsewhere` is where
/// the program must not look.
fn xtask_by_cargo(folder: &Folder, elsewhere: &Folder, words: &[String]) -> Result<Outcome, String> {
    start(words, |command| command.env("CARGO_MANIFEST_DIR", folder.path().join("xtask")).current_dir(elsewhere.path()))
}

fn start(words: &[String], place: impl Fn(&mut Command) -> &mut Command) -> Result<Outcome, String> {
    let program = env::var_os(PROGRAM).ok_or("no program to run")?;
    let mut command = Command::new(program);
    place(command.args(words));
    // The planted repository is not the one whose reports are being collected.
    command.env_remove(REPORTS).env_remove("GIT_DIR").env_remove("GIT_INDEX_FILE").env_remove("GIT_WORK_TREE");
    // The servers of these tests are on this machine, and a proxy can't reach them.
    command.env("NO_PROXY", "127.0.0.1").env("no_proxy", "127.0.0.1");
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    let complaint = String::from_utf8_lossy(&out.stderr).into_owned();
    let said = format!("{}{complaint}", String::from_utf8_lossy(&out.stdout));
    Ok(Outcome { code: out.status.code(), complaint, said })
}

impl Outcome {
    /// For a command that is part of making a case.
    pub fn worked(self) -> Planted {
        if self.code == Some(0) { Ok(()) } else { Err(format!("exit code {:?}\n{}", self.code, self.said)) }
    }
}

enum Wants {
    Nothing,
    /// Exit code 1 and one of these in what it says.
    Complaint(Vec<String>),
    /// It can't do its work, so any exit code but 0.
    NoPass,
}

type Change = Box<dyn Fn(&Folder) -> Planted + Send>;

struct Case {
    name: String,
    words: Vec<String>,
    wants: Wants,
    change: Change,
    /// Makes a second copy, in which the program is started without being told of the first.
    elsewhere: Option<Change>,
    by_commit: bool,
}

/// Cases that start from copies of one honest repository.
pub struct Cases {
    words: Vec<String>,
    by_commit: bool,
    list: Vec<Case>,
}

#[derive(Clone, Copy, Default)]
pub struct Tally {
    pub let_through: u32,
    pub refused: u32,
}

impl AddAssign for Tally {
    fn add_assign(&mut self, other: Tally) {
        self.let_through += other.let_through;
        self.refused += other.refused;
    }
}

impl Cases {
    pub fn new(words: &[&str]) -> Cases {
        let mut cases = Cases { words: Vec::new(), by_commit: false, list: Vec::new() };
        cases.use_command(words);
        cases
    }

    /// The command for the cases that follow.
    pub fn use_command(&mut self, words: &[&str]) {
        self.words = words.iter().map(ToString::to_string).collect();
    }

    /// In the cases that follow, the change is a commit that `main` doesn't have. The folder is back on `main`, and the
    /// command gets the id of the commit.
    pub fn by_commit(&mut self) {
        self.by_commit = true;
    }

    /// A copy that must be refused, with a complaint that holds one of `names`.
    pub fn fault(&mut self, name: &str, names: &[&str], change: impl Fn(&Folder) -> Planted + Send + 'static) {
        let names = names.iter().map(ToString::to_string).collect();
        self.push(name, Wants::Complaint(names), Box::new(change));
    }

    /// A copy the program can't judge, and so must not pass.
    pub fn unjudged(&mut self, name: &str, change: impl Fn(&Folder) -> Planted + Send + 'static) {
        self.push(name, Wants::NoPass, Box::new(change));
    }

    pub fn honest(&mut self, name: &str, change: impl Fn(&Folder) -> Planted + Send + 'static) {
        self.push(name, Wants::Nothing, Box::new(change));
    }

    /// Two copies, one honest and one with a fault. The program is started in one and has to judge the other, both ways
    /// round. The complaint about the faulty one holds one of `names`.
    pub fn side_by_side(&mut self, name: &str, names: &[&str], honest: fn(&Folder) -> Planted, faulty: fn(&Folder) -> Planted) {
        self.fault(&format!("{name}: the faulty copy, started in the honest one"), names, faulty);
        self.start_in(Box::new(honest));
        self.honest(&format!("{name}: the honest copy, started in the faulty one"), honest);
        self.start_in(Box::new(faulty));
    }

    /// For the case that was added last.
    fn start_in(&mut self, elsewhere: Change) {
        if let Some(case) = self.list.last_mut() {
            case.elsewhere = Some(elsewhere);
        }
    }

    fn push(&mut self, name: &str, wants: Wants, change: Change) {
        self.list.push(Case { name: name.into(), words: self.words.clone(), wants, change, elsewhere: None, by_commit: self.by_commit });
    }

    /// Runs them side by side, each on its own copy of `base`.
    ///
    /// # Panics
    /// If a worker panics, or if there are no faults or no honest copies, because a count of 0 would then prove nothing.
    pub fn run(self, base: &Folder) -> Tally {
        let honest = |case: &Case| matches!(case.wants, Wants::Nothing);
        if !self.list.iter().any(honest) || self.list.iter().all(honest) {
            panic!("the cases of {} lack faults or honest copies", self.words.join(" "));
        }
        // not a limit: how many cases run side by side
        let workers = thread::available_parallelism().map_or(1, usize::from);
        println!("{} cases of {}", self.list.len(), self.words.join(" "));
        let left = Mutex::new(self.list);
        let next = || left.lock().expect("no worker panics while it takes a case").pop();
        let work = || {
            let mut tally = Tally::default();
            while let Some(case) = next() {
                tally += case.run(base);
            }
            tally
        };
        let mut all = Tally::default();
        thread::scope(|scope| {
            let running: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
            for worker in running {
                all += worker.join().expect("a worker finishes");
            }
        });
        all
    }
}

impl Case {
    fn run(&self, base: &Folder) -> Tally {
        let copy = base.copy();
        // A copy that could not be made as described proves nothing, so it counts against the program.
        let outcome = (self.change)(&copy).and_then(|()| match &self.elsewhere {
            None if self.by_commit => xtask(&copy, &[&self.words[..], &[copy.leave_for_main()?]].concat()),
            None => xtask(&copy, &self.words),
            Some(change) => {
                let elsewhere = base.copy();
                change(&elsewhere)?;
                xtask_by_cargo(&copy, &elsewhere, &self.words)
            }
        });
        let (right, said) = match outcome {
            Ok(o) => (self.wants.met_by(&o), format!("exit code {:?}\n{}", o.code, o.said)),
            Err(e) => (false, format!("could not be planted: {e}")),
        };
        if right {
            return Tally::default();
        }
        let (kind, tally) = match self.wants {
            Wants::Nothing => ("honest copy refused", Tally { refused: 1, ..Tally::default() }),
            _ => ("fault let through", Tally { let_through: 1, ..Tally::default() }),
        };
        let wanted = match &self.wants {
            Wants::Complaint(names) => format!(", should name {}", names.join(" or ")),
            _ => String::new(),
        };
        let text = format!("{kind}: {} ({}){wanted}\n    {}\n", self.name, self.words.join(" "), said.trim_end().replace('\n', "\n    "));
        // Not eprintln!, because cargo test hides that for a test that ends well.
        let _ = std::io::stderr().lock().write_all(text.as_bytes());
        tally
    }
}

impl Wants {
    fn met_by(&self, outcome: &Outcome) -> bool {
        match self {
            Wants::Nothing => outcome.code == Some(0),
            Wants::NoPass => outcome.code != Some(0),
            Wants::Complaint(names) => outcome.code == Some(1) && names.iter().any(|n| outcome.complaint.contains(n.as_str())),
        }
    }
}
