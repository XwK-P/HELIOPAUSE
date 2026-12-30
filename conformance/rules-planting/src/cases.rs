//! Runs the program on planted copies and counts where it is wrong.

use std::collections::BTreeMap;
use std::env::consts::OS;
use std::io::Write;
use std::iter::Sum;
use std::ops::AddAssign;
use std::process::Command;
use std::sync::Mutex;
use std::{env, thread};

use conformance_register::REPORTS;

use crate::odd::{self, Among};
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
    /// Its answer, without the complaint.
    printed: String,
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
    // What it builds there stays there.
    command.env_remove("CARGO_TARGET_DIR").env_remove("CARGO_BUILD_TARGET_DIR");
    // The servers of these tests are on this machine, and a proxy can't reach them.
    command.env("NO_PROXY", "127.0.0.1").env("no_proxy", "127.0.0.1");
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    let complaint = String::from_utf8_lossy(&out.stderr).into_owned();
    Ok(Outcome { code: out.status.code(), complaint, printed: String::from_utf8_lossy(&out.stdout).into_owned() })
}

impl Outcome {
    /// For a command that is part of making a case.
    pub fn worked(self) -> Planted {
        if self.passed() { Ok(()) } else { Err(self.told()) }
    }

    pub fn passed(&self) -> bool {
        self.code == Some(0)
    }

    /// Whether it found something wrong, and not that it couldn't do its work.
    pub fn refused(&self) -> bool {
        self.code == Some(1)
    }

    /// Standard output.
    pub fn printed(&self) -> &str {
        &self.printed
    }

    /// Standard error.
    pub fn complaint(&self) -> &str {
        &self.complaint
    }

    /// Everything about it, for a reader.
    pub fn told(&self) -> String {
        format!("exit code {:?}\n{}{}", self.code, self.printed, self.complaint)
    }
}

/// Something wrong with an answer of the program, and which count it belongs to.
pub enum Wrong {
    LetThrough(String),
    Refused(String),
}

/// Starts the program on a planted copy and judges its answer. Fails if that can't be done.
type Ask = Box<dyn Fn(&Folder) -> Result<Vec<Wrong>, String> + Send>;

enum Wants {
    Nothing,
    /// Exit code 1 and one of these in what it says.
    Complaint(Vec<String>),
    /// It can't do its work, so any exit code but 0.
    NoPass,
    /// More than an exit code, for a copy that is honest or not.
    Answer {
        honest: bool,
        ask: Ask,
    },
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
    among: Option<Among>,
    by_commit: bool,
    list: Vec<Case>,
}

#[derive(Clone, Copy, Default)]
pub struct Tally {
    pub let_through: u32,
    pub refused: u32,
}

impl Sum for Tally {
    fn sum<I: Iterator<Item = Tally>>(all: I) -> Tally {
        all.fold(Tally::default(), |mut sum, one| {
            sum += one;
            sum
        })
    }
}

impl AddAssign for Tally {
    fn add_assign(&mut self, other: Tally) {
        self.let_through += other.let_through;
        self.refused += other.refused;
    }
}

impl Cases {
    pub fn new(words: &[&str]) -> Cases {
        let mut cases = Cases { words: Vec::new(), among: None, by_commit: false, list: Vec::new() };
        cases.use_command(words);
        cases
    }

    /// Some of these cases can't be planted on every system. The list in `odd.rs` names them.
    #[must_use]
    pub fn among(self, among: Among) -> Cases {
        Cases { among: Some(among), ..self }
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

    /// A copy on which `ask` starts the program, because more than the exit code counts.
    pub fn asked(
        &mut self,
        name: &str,
        honest: bool,
        change: impl Fn(&Folder) -> Planted + Send + 'static,
        ask: impl Fn(&Folder) -> Result<Vec<Wrong>, String> + Send + 'static,
    ) {
        self.push(name, Wants::Answer { honest, ask: Box::new(ask) }, Box::new(change));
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
    /// If a worker panics, if the list of odd cases names one that isn't here exactly once, or if no fault or no honest copy ran,
    /// because a count of 0 would then prove nothing.
    pub fn run(self, base: &Folder) -> Tally {
        self.check_list();
        // not a limit: how many cases run side by side
        let workers = thread::available_parallelism().map_or(1, usize::from);
        let left = Mutex::new(self.list);
        let next = || left.lock().expect("no worker panics while it takes a case").pop();
        let work = || std::iter::from_fn(next).map(|case| case.run(self.among, base, &base.copy())).collect();
        let ran: Vec<Vec<Ran>> = thread::scope(|scope| {
            let running: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
            running.into_iter().map(|worker| worker.join().expect("a worker finishes")).collect()
        });
        count(&self.words.join(" "), &ran.concat())
    }

    /// Runs them one after another in one folder, so that what was built there is built once. Each case has to bring
    /// everything in order that another may have changed.
    ///
    /// # Panics
    /// As `run`.
    pub fn run_in_turn(self, folder: &Folder) -> Tally {
        self.check_list();
        let ran: Vec<Ran> = self.list.iter().map(|case| case.run(self.among, folder, folder)).collect();
        count(&self.words.join(" "), &ran)
    }

    fn check_list(&self) {
        for name in self.among.into_iter().flat_map(odd::names) {
            // A second one of that name would be left out as well, though nobody looked at it.
            let found = self.list.iter().filter(|case| case.name == name).count();
            if found != 1 {
                panic!("the list of odd cases names one that is there {found} times, not once: {name}");
            }
        }
    }
}

/// What came of one case.
#[derive(Clone)]
struct Ran {
    honest: bool,
    /// How often the program was wrong, or why this system can't hold the case.
    tally: Result<Tally, &'static str>,
}

/// Adds them up, and says how many were left out and why.
fn count(command: &str, all: &[Ran]) -> Tally {
    let (mut tally, mut faulty, mut honest) = (Tally::default(), 0, 0);
    let mut left_out: BTreeMap<&str, u32> = BTreeMap::new();
    for ran in all {
        match ran.tally {
            Err(why) => *left_out.entry(why).or_insert(0) += 1,
            Ok(one) => {
                tally += one;
                let kind = if ran.honest { &mut honest } else { &mut faulty };
                *kind += 1;
            }
        }
    }
    if honest == 0 || faulty == 0 {
        panic!("the cases of {command} lack faults or honest copies");
    }
    println!("cases of {command}: {faulty} with a fault, {honest} honest");
    let notes: String = left_out.iter().map(|(why, n)| format!("note  {n} of {} cases of {command} left out on {OS}: {why}\n", all.len())).collect();
    if !notes.is_empty() {
        // Not println!, because cargo test hides that for a test that ends well. It also prints dots into the same line.
        let _ = std::io::stdout().lock().write_all(format!("\n{notes}").as_bytes());
    }
    tally
}

impl Case {
    /// In `copy`, and in another copy of `base` if the case needs one.
    fn run(&self, among: Option<Among>, base: &Folder, copy: &Folder) -> Ran {
        let tally = match (self.change)(copy) {
            Ok(()) => Ok(self.judge(base, copy)),
            Err(e) => match among.and_then(|among| odd::left_out(OS, among, &self.name, &e)) {
                Some(why) => Err(why),
                None => Ok(self.not_planted(&e)),
            },
        };
        Ran { honest: self.wants.honest(), tally }
    }

    /// The change is in `copy`.
    fn judge(&self, base: &Folder, copy: &Folder) -> Tally {
        if let Wants::Answer { ask, .. } = &self.wants {
            return ask(copy).map_or_else(|e| self.not_planted(&e), |wrong| wrong.iter().map(|w| self.tell(w)).sum());
        }
        match self.start(base, copy) {
            Ok(o) if self.wants.met_by(&o) => Tally::default(),
            Ok(o) => self.tell(&self.failed(o.told())),
            Err(e) => self.not_planted(&e),
        }
    }

    fn start(&self, base: &Folder, copy: &Folder) -> Result<Outcome, String> {
        match &self.elsewhere {
            None if self.by_commit => xtask(copy, &[&self.words[..], &[copy.leave_for_main()?]].concat()),
            None => xtask(copy, &self.words),
            Some(change) => {
                let elsewhere = base.copy();
                change(&elsewhere)?;
                xtask_by_cargo(copy, &elsewhere, &self.words)
            }
        }
    }

    /// A copy that could not be made as described proves nothing, so it counts against the program.
    fn not_planted(&self, error: &str) -> Tally {
        self.tell(&self.failed(format!("could not be planted: {error}")))
    }

    /// What it counts as if this case went wrong.
    fn failed(&self, why: String) -> Wrong {
        if self.wants.honest() { Wrong::Refused(why) } else { Wrong::LetThrough(why) }
    }

    /// Tells the reader, and counts it.
    fn tell(&self, wrong: &Wrong) -> Tally {
        let (kind, said, tally) = match wrong {
            Wrong::Refused(why) => ("honest copy refused", why, Tally { refused: 1, ..Tally::default() }),
            Wrong::LetThrough(why) => ("fault let through", why, Tally { let_through: 1, ..Tally::default() }),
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
    fn honest(&self) -> bool {
        matches!(self, Wants::Nothing | Wants::Answer { honest: true, .. })
    }

    fn met_by(&self, outcome: &Outcome) -> bool {
        match self {
            Wants::Nothing => outcome.passed(),
            Wants::NoPass => !outcome.passed(),
            Wants::Answer { .. } => false,
            Wants::Complaint(names) => outcome.refused() && names.iter().any(|n| outcome.complaint.contains(n.as_str())),
        }
    }
}
