//! Asks for the commit that would become the next `main`, and judges the answer.

use std::collections::BTreeMap;

use conformance_rules::{Cases, Folder, Outcome, Planted, Wrong, xtask};

/// Git ignores this folder, so the file is no change.
pub const FILE: &str = "target/message.txt";
/// With lines that Git leaves out of a message in an editor, and some that look like the answer of the program.
const MESSAGE: &str = "\
Fit the new valve

It leaks 5% less – “for good”.

# Not a remark
main=1234567890123456789012345678901234567890
checks=fast

Co-Authored-By: Claude <noreply@anthropic.com>
";

pub type Judged = Result<Vec<Wrong>, String>;

/// What an accepted change has to be told.
#[derive(Clone, Copy)]
pub struct Told {
    pub director: bool,
    pub fast: bool,
    pub by_hand: bool,
}

/// An ordinary change of code.
pub const PLAIN: Told = Told { director: false, fast: false, by_hand: false };
pub const DIRECTED: Told = Told { director: true, ..PLAIN };
pub const FAST: Told = Told { fast: true, ..PLAIN };

/// Cases of `candidate`. The commit of each is the branch `change`, and the folder is on `main`.
pub struct Merges<'a>(pub &'a mut Cases);

impl Merges<'_> {
    /// A change that is refused though the technical director agreed, with a complaint that holds one of `names`.
    pub fn refused(&mut self, name: &str, names: &[&str], change: impl Fn(&Folder) -> Planted + Send + 'static) {
        self.refused_if(true, name, names, change);
    }

    pub fn refused_if(&mut self, director: bool, name: &str, names: &[&str], change: impl Fn(&Folder) -> Planted + Send + 'static) {
        let names: Vec<String> = names.iter().map(ToString::to_string).collect();
        let ask = move |f: &Folder| {
            let (outcome, wrong) = candidate(f, director)?;
            let named = names.is_empty() || names.iter().any(|n| outcome.complaint().contains(n.as_str()));
            Ok(unless(outcome.refused() && named, &outcome, wrong))
        };
        self.push(name, false, change, ask);
    }

    /// A change that doesn't fit `main`. Each of these files starts a line of the complaint.
    pub fn conflict(&mut self, name: &str, files: &[&str], change: impl Fn(&Folder) -> Planted + Send + 'static) {
        let files: Vec<String> = files.iter().map(ToString::to_string).collect();
        let ask = move |f: &Folder| {
            let (outcome, wrong) = candidate(f, true)?;
            let named = files.iter().all(|file| starts_a_line(&outcome, file));
            Ok(unless(outcome.refused() && named, &outcome, wrong))
        };
        self.push(name, false, change, ask);
    }

    pub fn taken(&mut self, name: &str, told: Told, change: impl Fn(&Folder) -> Planted + Send + 'static) {
        self.push(name, true, change, move |f| taken(f, told));
    }

    /// The change is honest, but an answer that asks for too few checks lets its faults through.
    pub fn full(&mut self, name: &str, director: bool, change: impl Fn(&Folder) -> Planted + Send + 'static) {
        self.push(name, false, change, move |f| taken(f, Told { director, ..PLAIN }));
    }

    pub fn push(&mut self, name: &str, honest: bool, change: impl Fn(&Folder) -> Planted + Send + 'static, ask: impl Fn(&Folder) -> Judged + Send + 'static) {
        let left = move |f: &Folder| {
            change(f)?;
            leave(f)
        };
        self.0.asked(&format!("candidate: {name}"), honest, left, ask);
    }
}

/// Commits what is left to commit, and goes back to `main`.
pub fn leave(f: &Folder) -> Planted {
    f.git(&["add", "--all"])?;
    if f.git_says(&["write-tree"])? != f.git_says(&["rev-parse", "HEAD^{tree}"])? {
        f.commit()?;
    }
    f.git(&["switch", "--quiet", "main"])
}

pub fn starts_a_line(outcome: &Outcome, file: &str) -> bool {
    outcome.complaint().lines().any(|line| line.starts_with(file))
}

pub fn unless(right: bool, outcome: &Outcome, mut wrong: Vec<Wrong>) -> Vec<Wrong> {
    if !right {
        wrong.push(Wrong::LetThrough(outcome.told()));
    }
    wrong
}

pub const DIRECTOR: &str = "--technical-director";
pub const OWNER: &str = "--owner-agreed";

fn words_of(director: bool) -> &'static [&'static str] {
    if director { &[DIRECTOR] } else { &[] }
}

pub fn candidate(f: &Folder, director: bool) -> Result<(Outcome, Vec<Wrong>), String> {
    candidate_with(f, words_of(director))
}

/// Starts the program with these words after the file, and says what it changed in the folder.
pub fn candidate_with(f: &Folder, more: &[&str]) -> Result<(Outcome, Vec<Wrong>), String> {
    // A case may bring its own.
    if !f.path().join(FILE).exists() {
        f.write(FILE, MESSAGE)?;
    }
    let commit = f.git_says(&["rev-parse", "refs/heads/change"])?;
    let mut words = vec!["candidate".into(), commit, FILE.into()];
    words.extend(more.iter().map(ToString::to_string));
    let before = State::of(f)?;
    let outcome = xtask(f, &words)?;
    let wrong = before.changed(&State::of(f)?).into_iter().map(|what| Wrong::LetThrough(format!("it changed {what}"))).collect();
    Ok((outcome, wrong))
}

/// What someone who works in the folder would miss.
struct State([(&'static str, String); 2], [(&'static str, BTreeMap<String, Vec<u8>>); 2]);

impl State {
    fn of(f: &Folder) -> Result<State, String> {
        let words = [("HEAD", f.read(".git/HEAD")?), ("the index", f.git_says(&["write-tree"])?)];
        Ok(State(words, [("a branch", f.files_in(".git/refs/heads")?), ("the checked-out files", f.files_in(".")?)]))
    }

    fn changed(&self, after: &State) -> Vec<&'static str> {
        let words = self.0.iter().zip(&after.0).filter(|(a, b)| a != b).map(|(a, _)| a.0);
        let files = self.1.iter().zip(&after.1).filter(|(a, b)| a != b).map(|(a, _)| a.0);
        words.chain(files).collect()
    }
}

pub fn taken(f: &Folder, told: Told) -> Judged {
    taken_with(f, told, words_of(told.director))
}

pub fn taken_with(f: &Folder, told: Told, more: &[&str]) -> Judged {
    let (outcome, mut wrong) = candidate_with(f, more)?;
    if !outcome.passed() {
        wrong.push(Wrong::Refused(outcome.told()));
        return Ok(wrong);
    }
    let answer: Vec<(&str, &str)> = outcome.printed().lines().map(|line| line.split_once('=').unwrap_or((line, ""))).collect();
    let mut keys: Vec<&str> = answer.iter().map(|(key, _)| *key).collect();
    keys.sort_unstable();
    if keys != ["by-hand", "checks", "commit", "main"] {
        wrong.push(Wrong::Refused(format!("not the four lines\n{}", outcome.told())));
        return Ok(wrong);
    }
    let answer: BTreeMap<&str, &str> = answer.into_iter().collect();
    for (key, right, wanted) in
        [("checks", if told.fast { "fast" } else { "full" }, told.fast), ("by-hand", if told.by_hand { "true" } else { "false" }, !told.by_hand)]
    {
        let said = format!("{key} should be {right}\n{}", outcome.told());
        match answer[key] == right {
            true => {}
            // The other answer would only cost time.
            false if wanted => wrong.push(Wrong::Refused(said)),
            false => wrong.push(Wrong::LetThrough(said)),
        }
    }
    wrong.extend(commit(f, answer["main"], answer["commit"])?);
    Ok(wrong)
}

/// Whether it is the merge of `main` and the change, as Git makes it.
fn commit(f: &Folder, main: &str, commit: &str) -> Judged {
    let id = |name: &str| f.git_says(&["rev-parse", name]);
    let (true_main, change) = (id("refs/heads/main")?, id("refs/heads/change")?);
    let tree = f.git_says(&["merge-tree", "--write-tree", &true_main, &change])?;
    let Ok(text) = f.git_says(&["show", "--no-patch", "--format=%H%n%P%n%T%n%B", commit]) else {
        return Ok(vec![Wrong::Refused(format!("there is no commit {commit}"))]);
    };
    let mut wrong = Vec::new();
    if main != true_main || !text.starts_with(&format!("{commit}\n{true_main} {change}\n{tree}\n")) {
        wrong.push(Wrong::LetThrough(format!("main is {true_main}, the change {change} and their merge {tree}, but main={main} and\n{text}")));
    }
    if !text.ends_with(&format!("\n{}", f.read(FILE)?.trim_end())) {
        wrong.push(Wrong::Refused(format!("another message:\n{text}")));
    }
    Ok(wrong)
}
