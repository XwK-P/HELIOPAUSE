//! The shell in .github/workflows/merge.yml, which reads the label of a pull request and decides what `main` gets. The scripts
//! are taken out of that file and run as GitHub runs them, beside a planted repository. Only on Linux, because the tools of a
//! Mac differ.
//!
//! This stands beside the register and not in `xtask/`, because Cargo builds the programs of a package anew for a test in its
//! folder `tests/`. `cargo xtask verify` would lose the program that it runs from, and Windows wouldn't let it go.
#![cfg(target_os = "linux")]

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, thread};

use serde_json::json;

const HERE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
const LABEL: &str = "alters results";

/// The lines below this one that stand further right, moved to the left.
fn below(text: &str, line: &str) -> String {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let mut lines = text.lines().skip_while(|one| one.trim_start() != line);
    let head = lines.next().unwrap_or_else(|| panic!("merge.yml has no line {line:?} where this test looks for it, so it tests nothing"));
    let inside: Vec<&str> = lines.take_while(|one| one.trim().is_empty() || depth(one) > depth(head)).collect();
    let shift = inside.first().map_or(0, |one| depth(one));
    inside.iter().map(|one| format!("{}\n", one.get(shift..).unwrap_or_default())).collect()
}

/// What GitHub puts in the place of `${{ name }}`.
type Known = BTreeMap<String, String>;

fn filled(text: &str, known: &Known) -> String {
    let mut parts = text.split("${{ ");
    let mut whole = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (name, rest) = part.split_once(" }}").expect("merge.yml closes its brackets");
        match known.get(name) {
            Some(value) => whole += value,
            // A step that didn't set it.
            None if name.starts_with("steps.") => {}
            None => panic!("merge.yml asks for {name}, which this test doesn't know"),
        }
        whole += rest;
    }
    whole
}

/// The names and values below a line such as `env:`.
fn pairs(text: &str, line: &str, known: &Known) -> Vec<(String, String)> {
    let value = |text: &str| filled(text.split(" #").next().unwrap_or_default(), known);
    below(text, line).lines().filter_map(|one| one.split_once(": ")).map(|(name, text)| (name.to_string(), value(text))).collect()
}

/// What merge.yml says above its jobs, above the steps of this job, and in this step of it.
fn parts(job: &str, step: &str) -> [String; 3] {
    let file = fs::read_to_string(format!("{HERE}.github/workflows/merge.yml")).expect("merge.yml can be read");
    let (top, _) = file.split_once("\njobs:\n").expect("merge.yml has jobs");
    let job = below(&below(&file, "jobs:"), &format!("{job}:"));
    let (above, steps) = job.split_once("\nsteps:\n").expect("a job has steps");
    [format!("{top}\n"), format!("{above}\n"), below(steps, step)]
}

const ROWS: &str = "conformance/register/lab/checks.toml";
const ROWS_TEXT: &str = r#"# The lab
[[check]]
id = "LAB-01"
at_most = 5
state    = "target"   # since May

[[check]]
id = "LAB-02"
state = "target"
error = 6.9

[[check]]
id = "LAB-03"
state="miss"
error = 12.0 # with the door open

[[check]]
id = "LAB-04"
state = "passing"
"#;
const SIMULATION: &str = "conformance/register/simulation.toml";
const DEEPER: &str = "conformance/register/lab/bench/checks.toml";
const MANIFEST: &str = "conformance/register/Cargo.toml";
const FLIGHTS: &str = "baselines/flights.toml";
const FLIGHTS_TEXT: &str = r#"# What the machines agreed on.
# From arm, linux at commit 1111111111111111111111111111111111111111.

"past the moon" = { all = "aaaaaaaaaaaaaaaa", content = "bbbbbbbbbbbbbbbb", hash = "cccccccccccccccc" }
"helio-math sin" = { all = "dddddddddddddddd" }
"#;

/// GitHub's own program, for what the scripts ask of it. What is put on a commit goes into a file.
const GH: &str = r#"#!/bin/sh
here=$(dirname "$0")
case $2 in
  */statuses/*) echo "$*" >> "$here/said.txt"; exit ;;
  */rules/branches/main) file=rules.json ;;
  */pulls/1) file=pull.json ;;
  *) echo "nobody planted an answer to $*" >&2; exit 1 ;;
esac
if [ "$3" = --jq ]; then jq -r "$4" "$here/$file"; else cat "$here/$file"; fi
"#;
/// Writes down what it was asked, and has made the merge.
const CARGO: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$*" >> "$here/asked.txt"
case $* in "xtask candidate "*) cat "$here/made.txt" ;; esac
"#;
/// The rule on `main`, which refuses as many times as this file has lines.
const RULE: &str = "#!/bin/sh\n[ \"$1\" = refs/heads/main ] && [ -s refusals ] || exit 0\nsed -i 1d refusals\nexit 1\n";

/// A repository at GitHub with `main` and a change, a copy of it where the scripts run, and the stand-ins.
struct Planted {
    top: PathBuf,
    known: Known,
    main: String,
    head: String,
    /// The merge of the two, which was tested.
    commit: String,
}

/// Files that somebody writes.
type Files<'a> = &'a [(&'a str, &'a str)];

impl Planted {
    /// The change adds this file, and nobody else did anything since.
    fn new(changed: &str) -> Planted {
        Planted::of([&[], &[], &[(changed, "Changed\n")], &[]])
    }

    /// What both have, what main has besides and what the change has, and what the tested commit has in the place of theirs.
    fn of([before, main, change, tested]: [Files; 4]) -> Planted {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let top = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("merge-job/{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        drop(fs::remove_dir_all(&top));
        let mut p = Planted { top, known: Known::new(), main: String::new(), head: String::new(), commit: String::new() };
        for (path, text) in [("bin/gh", GH), ("bin/cargo", CARGO), ("bin/sleep", "#!/bin/sh\n"), ("github.git/hooks/update", RULE), ("temp/a", "")] {
            p.write(path, text);
        }
        p.write("bin/rules.json", r#"[{"type":"required_status_checks"}]"#);
        let compare = (".github/compare.sh", "#!/bin/sh\n");
        let texts = [(ROWS, ROWS_TEXT), (SIMULATION, ROWS_TEXT), (DEEPER, ROWS_TEXT), (FLIGHTS, FLIGHTS_TEXT), (MANIFEST, "[package]\n"), compare];
        p.write_all(&texts);
        p.write_all(&[&[(PAGE, "A page\n")], before].concat());
        fs::copy(format!("{HERE}.github/say.sh"), p.top.join("copy/.github/say.sh")).expect("say.sh can be copied");
        p.git(&["init", "--quiet", "--bare", "--initial-branch=main", "../github.git"]);
        p.git(&["init", "--quiet", "--initial-branch=main"]);
        p.git(&["remote", "add", "origin", "../github.git"]);
        let before = p.commit_all();
        p.write_all(change);
        p.head = p.commit_all();
        p.git(&["checkout", "--quiet", "--detach", &before]);
        p.main = if main.is_empty() {
            before
        } else {
            p.write_all(main);
            p.commit_all()
        };
        p.git(&["push", "--quiet", "origin", &format!("{}:refs/heads/main", p.main), &format!("{}:refs/pull/1/head", p.head)]);
        p.write_all(&[change, tested].concat());
        p.git(&["add", "--all"]);
        for (name, value) in [("server_url", "https://github.com"), ("repository", "one/two"), ("ref_name", "main"), ("run_id", "7"), ("token", "none")] {
            p.known.insert(format!("github.{name}"), value.into());
        }
        for (name, value) in [("change", "1"), ("commit", p.head.as_str()), ("technical-director", ""), ("owner", "")] {
            p.known.insert(format!("inputs.{name}"), value.into());
        }
        p.tests_what_git_holds();
        p.asks("open", "main", &p.head, &[]);
        p
    }

    /// The tested commit has the files that are in Git's index now.
    fn tests_what_git_holds(&mut self) {
        let tree = self.git(&["write-tree"]);
        self.git(&["reset", "--quiet", "--hard", &self.main]);
        self.commit = self.git(&["commit-tree", &tree, "-p", &self.main, "-p", &self.head, "-m", "The merge"]);
        self.write("bin/made.txt", &format!("main={}\ncommit={}\nchecks=full\n", self.main, self.commit));
        for (name, value) in [("main", self.main.as_str()), ("commit", self.commit.as_str()), ("alters", "")] {
            self.known.insert(format!("needs.make.outputs.{name}"), value.into());
        }
    }

    /// Below the top. What starts like a script can be started.
    fn write(&self, path: &str, text: &str) {
        let full = self.top.join(path);
        fs::create_dir_all(full.parent().expect("it is below the top")).expect("a folder can be made");
        fs::write(&full, text).expect("a file can be written");
        if text.starts_with("#!") {
            fs::set_permissions(&full, fs::Permissions::from_mode(0o755)).expect("a file can be made a program");
        }
    }

    /// In the copy.
    fn write_all(&self, files: Files) {
        files.iter().for_each(|(path, text)| self.write(&format!("copy/{path}"), text));
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.top.join(path)).unwrap_or_default()
    }

    /// What GitHub says of the pull request.
    fn asks(&self, state: &str, onto: &str, head: &str, labels: &[&str]) {
        let labels: Vec<_> = labels.iter().map(|name| json!({ "name": name })).collect();
        let pull = json!({ "number": 1, "title": "A change", "state": state, "base": { "ref": onto }, "head": { "sha": head }, "labels": labels });
        self.write("bin/pull.json", &pull.to_string());
    }

    /// In the copy, with the stand-ins, and with nothing of the machine that runs this test.
    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        let path = format!("{}:{}", self.top.join("bin").display(), env::var("PATH").expect("there is a PATH"));
        command.current_dir(self.top.join("copy")).env_clear().env("PATH", path).env("HOME", &self.top);
        command
    }

    fn git(&self, words: &[&str]) -> String {
        let who = ["-c", "user.name=Test", "-c", "user.email=noreply@anthropic.com"];
        let out = self.command("git").args(who).args(words).output().expect("git can be started");
        assert!(out.status.success(), "git {words:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).expect("git speaks text").trim_end().into()
    }

    fn commit_all(&self) -> String {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--message", "A step"]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// Runs the script of a step with the variables that merge.yml gives it. Says whether it ended well, and what it said.
    fn run(&self, job: &str, step: &str) -> (bool, String) {
        let parts = parts(job, step);
        assert!(parts[0].contains("\n    shell: bash\n"), "merge.yml has another shell, so GitHub runs its scripts in another way");
        self.write("script", &below(&parts[2], "run: |"));
        let mut bash = self.command("bash");
        bash.args(["--noprofile", "--norc", "-eo", "pipefail"]).arg(self.top.join("script"));
        for (name, path) in [("GITHUB_OUTPUT", "output"), ("GITHUB_ENV", "env"), ("GITHUB_STEP_SUMMARY", "summary"), ("RUNNER_TEMP", "temp")] {
            bash.env(name, self.top.join(path));
        }
        bash.envs([("GITHUB_REPOSITORY", "one/two"), ("GITHUB_RUN_ID", "7"), ("GITHUB_SHA", self.main.as_str())]);
        for part in parts.iter().filter(|part| part.lines().any(|line| line == "env:")) {
            bash.envs(pairs(part, "env:", &self.known));
        }
        let out = bash.output().expect("bash can be started");
        (out.status.success(), String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned())
    }
}

/// A text that stands in this file once, and what takes its place. Without one, it goes to the end of the file.
type Edit = (&'static str, &'static str, &'static str);

/// What `move` gets, and what it makes of it.
impl Planted {
    fn edit(&self, edits: &[Edit]) {
        for (path, from, to) in edits {
            let path = format!("copy/{path}");
            let text = self.read(&path);
            assert!(from.is_empty() || text.matches(from).count() == 1, "{path} doesn't hold {from:?} once");
            self.write(&path, &if from.is_empty() { text + to } else { text.replace(from, to) });
        }
    }

    /// Hands over the tested merge and what this changes in it. Gives the tree that `main` may have then.
    fn hand_over(&self, change: fn(&Planted)) -> String {
        self.git(&["checkout", "--quiet", "--detach", &self.commit]);
        change(self);
        self.git(&["add", "--all"]);
        self.git(&["diff", "--cached", "--no-ext-diff", "--no-color", "--output=../settled.diff", &self.commit]);
        let tree = self.git(&["write-tree"]);
        self.git(&["reset", "--quiet", "--hard", &self.main]);
        self.write("copy/handed/settled/settled.diff", &self.read("settled.diff"));
        self.write("copy/handed/candidate/candidate.bundle", "");
        self.git(&["update-ref", "refs/heads/candidate", &self.commit]);
        self.git(&["bundle", "create", "--quiet", "handed/candidate/candidate.bundle", "refs/heads/candidate", &format!("^{}", self.main)]);
        tree
    }

    /// The branches at GitHub. The one that the job makes for its status has to be gone.
    fn branches(&self) -> String {
        self.git(&["ls-remote", "origin", "refs/heads/*"])
    }

    /// The last word on the change itself holds these.
    fn is_told(&self, words: &[&str]) -> bool {
        let said = self.read("bin/said.txt");
        said.lines().rfind(|line| line.contains(&self.head)).is_some_and(|line| words.iter().all(|word| line.contains(word)))
    }

    /// Runs `move`. `main` has to be the tested merge, with a commit on top if there is something to settle.
    fn goes_in(&self, name: &str, tree: &str) -> Option<String> {
        let (well, said) = self.run("move", "- name: Move");
        let branches = self.branches();
        let main = branches.strip_suffix("\trefs/heads/main").unwrap_or_default();
        let settles = !self.read("settled.diff").is_empty();
        let is_there = if settles {
            !main.is_empty() && self.git(&["log", "-1", "--format=%P %T", main]) == format!("{} {tree}", self.commit)
        } else {
            main == self.commit
        };
        let right = well && is_there && self.is_told(&["state=success"]);
        (!right).then(|| format!("{name} should go in, and GitHub has\n{branches}\n{said}"))
    }

    /// Runs `move`. `main` has to stay what it is, and the change has to hear why.
    fn stays_out(&self, name: &str, why: &str) -> Option<String> {
        let before = self.branches();
        let (well, said) = self.run("move", "- name: Move");
        let right = !well && self.branches() == before && self.is_told(&["state=error", why]);
        (!right).then(|| format!("{name} should stay out and hear of {why:?}, and GitHub had\n{before}\nand has\n{}\n{said}", self.branches()))
    }
}

/// Runs the cases side by side, and fails with all that went wrong.
fn each<T: Sync>(cases: &[T], judge: impl Fn(&T) -> Option<String> + Sync) {
    let wrong: Vec<String> = thread::scope(|scope| {
        let running: Vec<_> = cases.iter().map(|case| scope.spawn(|| judge(case))).collect();
        running.into_iter().filter_map(|one| one.join().expect("every case can be planted")).collect()
    });
    assert!(wrong.is_empty(), "{} of {} cases\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

/// Runs `make` with these labels, and then `settle` with what it hands on. Gives the words that the judge of the flights gets.
fn asked(changed: &str, labels: &[&str]) -> Vec<String> {
    let mut p = Planted::new(changed);
    p.asks("open", "main", &p.head, labels);
    let (well, said) = p.run("make", "- id: make");
    assert!(well, "{labels:?}: make failed\n{said}");
    for line in p.read("output").lines() {
        let (name, value) = line.split_once('=').unwrap_or_else(|| panic!("{labels:?}: GitHub can't read {line:?}"));
        p.known.insert(format!("steps.make.outputs.{name}"), value.into());
    }
    for (name, value) in pairs(&parts("make", "- id: make")[1], "outputs:", &p.known) {
        p.known.insert(format!("needs.make.outputs.{name}"), value);
    }
    for job in ["linux", "arm", "slow"] {
        p.known.insert(format!("needs.{job}.result"), "success".into());
    }
    p.write("copy/handed/candidate/candidate.bundle", "");
    fs::copy(p.top.join("copy/candidate.bundle"), p.top.join("copy/handed/candidate/candidate.bundle")).expect("make left a bundle");
    p.write("copy/handed/results-linux/results.json", "[]");
    let (well, said) = p.run("settle", "- id: settle");
    assert!(well, "{labels:?}: settle failed\n{said}");
    let asked = p.read("bin/asked.txt");
    let line = asked.lines().find(|line| line.contains("--package conformance-same-bits -- settle ")).expect("the flights are judged");
    line.split(' ').map(str::to_string).collect()
}

/// Only this label excuses altered results, and only this package may bring new flights.
#[test]
fn the_label_reaches_the_judge_of_the_flights() {
    let cases: [(&[&str], bool); 14] = [
        (&[], false),
        (&["bug"], false),
        (&[LABEL], true),
        (&[LABEL, "bug", "docs"], true),
        (&["bug", LABEL, "docs"], true),
        (&["bug", "docs", LABEL], true),
        (&["Alters Results"], false),
        (&["never alters results", "alters results?", "alters"], false),
        (&["say \"alters results\""], false),
        (&["bug\", \"alters results"], false),
        (&["bug\nalters results\n", "alters results\n"], false),
        (&["bug\nalters=yes"], false),
        (&["$(echo alters results)", "'alters results'"], false),
        (&["bug\nalters=\n", "a \"quote\" and a \\", LABEL], true),
    ];
    each(&cases, |(labels, wanted)| {
        let words = asked("docs/b.md", labels);
        let right = words.iter().any(|word| word == "--alters-results") == *wanted && !words.contains(&"--new-flights".into());
        (!right).then(|| format!("{labels:?}: {words:?}"))
    });
    for (labels, wanted) in [(&[][..], &["--new-flights"][..]), (&[LABEL], &["--alters-results", "--new-flights"])] {
        let words = asked("conformance/same-bits/flights/b.toml", labels);
        let says: Vec<&String> = words.iter().skip_while(|word| *word != "settle").filter(|word| word.starts_with("--")).collect();
        assert_eq!(says, wanted, "a change to same-bits with the labels {labels:?}");
    }
}

const PASSES: Edit = (ROWS, "\"target\"   # since", "\"passing\"   # since");
const MISSES_AS_STATED: Edit = (ROWS, "\"target\"\nerror", "\"miss\"\nerror");
const PASSES_AND_HAD_AN_ERROR: Edit = (ROWS, "\"target\"\nerror = 6.9\n", "\"passing\"\n");
const IS_NO_MISS_ANY_MORE: Edit = (ROWS, "\"miss\"\nerror = 12.0 # with the door open\n", "\"passing\"\n");
const FLIES_ELSEWHERE: Edit = (FLIGHTS, "cccccccccccccccc", "0123456789abcdef");
const FLOWN_BY: Edit = (FLIGHTS, "1111111111111111111111111111111111111111", "2222222222222222222222222222222222222222");

/// A case and what `settle` hands over, as a change of the tested merge.
type Settled = (&'static str, fn(&Planted));

#[test]
fn states_and_records_go_onto_main() {
    let cases: [Settled; 11] = [
        ("nothing to settle", |_| ()),
        ("a target that passes", |p| p.edit(&[PASSES])),
        ("a target that passes, whose error goes", |p| p.edit(&[PASSES_AND_HAD_AN_ERROR])),
        ("a target that misses as its document says", |p| p.edit(&[MISSES_AS_STATED])),
        ("a miss that passes, whose error goes", |p| p.edit(&[IS_NO_MISS_ANY_MORE])),
        ("four rows in two files", |p| {
            p.edit(&[PASSES, MISSES_AS_STATED, IS_NO_MISS_ANY_MORE, (SIMULATION, "\"target\"\nerror = 6.9\n", "\"passing\"\n")]);
        }),
        ("another record of a flight", |p| p.edit(&[FLIES_ELSEWHERE, FLOWN_BY])),
        ("the record of a new flight", |p| p.edit(&[FLOWN_BY, (FLIGHTS, "", "\"helio-math exp: 2, 3\" = { all = \"0123456789abcdef\" }\n")])),
        ("a flight that nobody flies any more", |p| p.edit(&[FLOWN_BY, (FLIGHTS, "\"helio-math sin\" = { all = \"dddddddddddddddd\" }\n", "")])),
        ("a state and a record", |p| p.edit(&[PASSES_AND_HAD_AN_ERROR, FLIES_ELSEWHERE, FLOWN_BY])),
        ("a state in a file in a folder below", |p| p.edit(&[(DEEPER, "\"target\"   # since", "\"passing\"   # since")])),
    ];
    each(&cases, |(name, change)| {
        let p = Planted::new("docs/b.md");
        p.goes_in(name, &p.hand_over(*change))
    });
}

/// Whoever says that this was settled, `main` doesn't get it.
#[test]
fn a_changed_row_stays_out() {
    let cases: [Settled; 22] = [
        ("passing back to target", |p| p.edit(&[(ROWS, "\"passing\"", "\"target\"")])),
        ("passing back to miss", |p| p.edit(&[(ROWS, "\"passing\"", "\"miss\"")])),
        ("passing to a word that is no state", |p| p.edit(&[(ROWS, "\"passing\"", "\"done\"")])),
        ("a miss back to target", |p| p.edit(&[(ROWS, "\"miss\"", "\"target\"")])),
        ("a target to a word that is no state", |p| p.edit(&[(ROWS, "\"target\"   #", "\"done\"   #")])),
        ("a target to a state in capitals", |p| p.edit(&[(ROWS, "\"target\"   #", "\"Passing\"   #")])),
        ("two rows that trade their states", |p| p.edit(&[(ROWS, "\"passing\"", "\"target\""), PASSES])),
        ("a state that goes back beside one that was earned", |p| {
            p.edit(&[MISSES_AS_STATED, (ROWS, "\"miss\"\nerror = 12.0 #", "\"target\"\nerror = 12.0 #")])
        }),
        ("a larger error", |p| p.edit(&[(ROWS, "6.9", "9.6")])),
        ("a larger error beside a state that was earned", |p| p.edit(&[(ROWS, "\"target\"\nerror = 6.9", "\"miss\"\nerror = 9.6")])),
        ("a target that loses its error", |p| p.edit(&[(ROWS, "error = 6.9\n", "")])),
        ("a miss that loses its error", |p| p.edit(&[(ROWS, "error = 12.0 # with the door open\n", "")])),
        ("a target that becomes a miss and loses its error", |p| p.edit(&[(ROWS, "\"target\"\nerror = 6.9\n", "\"miss\"\n")])),
        ("another remark behind a state that was earned", |p| p.edit(&[(ROWS, "\"target\"   # since May", "\"passing\"   # since June")])),
        ("another remark", |p| p.edit(&[PASSES, (ROWS, "# The lab", "# The yard")])),
        ("another limit", |p| p.edit(&[PASSES, (ROWS, "at_most = 5", "at_most = 50")])),
        ("a line more", |p| p.edit(&[PASSES, (ROWS, "at_most = 5\n", "at_most = 5\nnote = \"Never.\"\n")])),
        ("a line that is lost", |p| p.edit(&[PASSES, (ROWS, "at_most = 5\n", "")])),
        ("a state more", |p| p.edit(&[(ROWS, "at_most = 5\n", "at_most = 5\nstate = \"passing\"\n")])),
        ("a row that is lost", |p| p.edit(&[(ROWS, "\n[[check]]\nid = \"LAB-04\"\nstate = \"passing\"\n", "")])),
        ("a row more", |p| p.edit(&[(ROWS, "", "\n[[check]]\nid = \"LAB-05\"\nstate = \"passing\"\n")])),
        ("the end of the last line", |p| p.edit(&[PASSES, (ROWS, "state = \"passing\"\n", "state = \"passing\"")])),
    ];
    each(&cases, |(name, change)| {
        let p = Planted::new("docs/b.md");
        p.hand_over(*change);
        p.stays_out(name, "states of checks")
    });
}

/// The same for other files, and for lines among the records that are none.
#[test]
fn whatever_else_was_handed_over_stays_out() {
    const RECORDS: &str = "recorded results";
    const STATES: &str = "states of checks";
    let cases: [(&str, Settled); 14] = [
        (STATES, ("a document", |p| p.edit(&[PASSES, ("docs/a.md", "A page", "Another page")]))),
        (STATES, ("a new page of the register", |p| p.edit(&[PASSES, ("conformance/register/README.md", "", "Hello\n")]))),
        (STATES, ("a new file of rows", |p| p.edit(&[("conformance/register/yard/checks.toml", "", "state = \"passing\"\n")]))),
        (STATES, ("the manifest of the register", |p| p.edit(&[PASSES, (MANIFEST, "", "state = \"passing\"\n")]))),
        (STATES, ("another file beside the records", |p| p.edit(&[FLIES_ELSEWHERE, ("baselines/README.md", "", "Hello\n")]))),
        (STATES, ("a script of the merge job", |p| p.edit(&[PASSES, (".github/say.sh", "", "echo hello\n")]))),
        (
            STATES,
            ("a file of rows that is a program now", |p| {
                p.edit(&[PASSES]);
                let file = p.top.join("copy").join(ROWS);
                fs::set_permissions(file, fs::Permissions::from_mode(0o755)).expect("a file can be made a program");
            }),
        ),
        (STATES, ("a file of rows that is gone", |p| fs::remove_file(p.top.join("copy").join(SIMULATION)).expect("a file can be removed"))),
        (RECORDS, ("a line that is no record", |p| p.edit(&[(FLIGHTS, "", "\"past the sun\" = \"hello\"\n")]))),
        (RECORDS, ("a table among the records", |p| p.edit(&[FLIES_ELSEWHERE, (FLIGHTS, "", "[flights]\n")]))),
        (RECORDS, ("a hash that is none", |p| p.edit(&[(FLIGHTS, "cccccccccccccccc", "hello")]))),
        (RECORDS, ("a record that says more", |p| p.edit(&[(FLIGHTS, "\"cccccccccccccccc\"", "\"cccccccccccccccc\", by = \"hello\"")]))),
        (RECORDS, ("a remark among the records", |p| p.edit(&[(FLIGHTS, "", "# hello\n")]))),
        (RECORDS, ("a flight whose name holds another sign", |p| p.edit(&[(FLIGHTS, "past the moon", "past@the.moon")]))),
    ];
    each(&cases, |(why, (name, change))| {
        let p = Planted::new("docs/b.md");
        p.hand_over(*change);
        p.stays_out(name, why)
    });
}

/// Somebody else moves `main`, with this copy knowing it or not.
fn main_moves(p: &Planted, is_known: bool) {
    let other = p.git(&["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", "Another change"]);
    p.git(&["push", "--quiet", "origin", &format!("{other}:refs/heads/main")]);
    p.git(&["update-ref", "refs/remotes/origin/main", if is_known { &other } else { &p.main }]);
}

/// The test takes 20 minutes, and GitHub goes on meanwhile.
#[test]
fn what_happened_meanwhile_counts() {
    let labeled = |p: &mut Planted, now: &[&str]| {
        p.known.insert("needs.make.outputs.alters".into(), "yes".into());
        p.asks("open", "main", &p.head, now);
    };
    type Meanwhile<'a> = &'a (dyn Fn(&mut Planted) + Sync);
    // What the change hears then, or nothing if it goes in.
    let cases: [(&str, &str, Meanwhile); 13] = [
        ("main moved during the test", "moved meanwhile", &|p| main_moves(p, true)),
        ("main moves while the job looks", "moved meanwhile", &|p| main_moves(p, false)),
        ("the pull request was closed", "closed or changed", &|p| p.asks("closed", "main", &p.head, &[])),
        ("the pull request goes to another branch now", "closed or changed", &|p| p.asks("open", "old", &p.head, &[])),
        ("the pull request has another commit", "closed or changed", &|p| p.asks("open", "main", &p.main, &[])),
        ("the label was taken away", "label", &|p| labeled(p, &["bug"])),
        ("the label gave way to one that holds its words", "label", &|p| labeled(p, &["never alters results"])),
        ("the label is still there, among others", "", &|p| labeled(p, &["bug", LABEL, "docs"])),
        ("the label came during the test", "", &|p| p.asks("open", "main", &p.head, &[LABEL])),
        ("the rule sees the status late, and the fourth try does it", "", &|p| p.write("github.git/refusals", "1\n2\n3\n")),
        ("the rule refuses for good", "refused", &|p| p.write("github.git/refusals", "1\n2\n3\n4\n5\n")),
        ("another commit was tested, with the same parents", "isn't the merge", &|p| {
            let (main, head) = (p.main.clone(), p.head.clone());
            let other = p.git(&["commit-tree", "HEAD^{tree}", "-p", &main, "-p", &head, "-m", "The merge"]);
            p.known.insert("needs.make.outputs.commit".into(), other);
        }),
        ("the change itself was tested, and not the merge", "isn't the merge", &|p| {
            p.known.insert("needs.make.outputs.commit".into(), p.head.clone());
        }),
    ];
    each(&cases, |(name, why, happens)| {
        let mut p = Planted::new("docs/b.md");
        let tree = p.hand_over(|p| p.edit(&[PASSES]));
        happens(&mut p);
        if why.is_empty() { p.goes_in(name, &tree) } else { p.stays_out(name, why) }
    });
}

const PAGE: &str = "docs/a.md";
const LOCK: &str = "Cargo.lock";
const LOCK_TEXT: &str = r#"# Written by Cargo.
version = 4

[[package]]
name = "fig"
version = "0.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5555555555555555555555555555555555555555555555555555555555555555"

[[package]]
name = "seed"
version = "2.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3333333333333333333333333333333333333333333333333333333333333333"
dependencies = [
 "fig",
]

[[package]]
name = "xtask"
version = "0.1.0"
dependencies = [
 "fig",
]
"#;
const LOOSENED: &str = "docs/decisions/checks.md";
const LIST: &str = "| Date | Check |\n|---|---|\n| 2026-12-20 | LAB-01 |\n";
const OF_MAIN: &str = "| 2026-12-21 | LAB-02 |\n";
const OF_THE_CHANGE: &str = "| 2026-12-22 | LAB-03 |\n";

/// With these crates of ours, which `xtask` uses.
fn with(crates: &[&str]) -> String {
    let (above, xtask) = LOCK_TEXT.split_once("[[package]]\nname = \"xtask\"").expect("it is there");
    let plain: String = crates.iter().map(|name| format!("[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n")).collect();
    let uses: String = crates.iter().map(|name| format!(" \"{name}\",\n")).collect();
    format!("{above}{plain}[[package]]\nname = \"xtask\"{}", xtask.replace(" \"fig\",\n", &format!(" \"fig\",\n{uses}")))
}

/// Main and the change each add an agreement, a crate, and words to one page: the first of these three conflicts, as many as `count`
/// says. `make` put the two together, and here another job may have lied about it.
fn both_added(count: usize, tested: Files) -> Planted {
    let [main, change] = [(OF_MAIN, "quill", "Of main\n"), (OF_THE_CHANGE, "quay", "Of the change\n")]
        .map(|(line, name, page)| [(LOOSENED, format!("{LIST}{line}")), (LOCK, with(&[name])), (PAGE, page.into())]);
    let [main, change] = [&main, &change].map(|files| files.iter().take(count).map(|(path, text)| (*path, text.as_str())).collect::<Vec<_>>());
    Planted::of([&[(LOOSENED, LIST), (LOCK, LOCK_TEXT)], &main, &change, tested])
}

fn agreed() -> String {
    [LIST, OF_MAIN, OF_THE_CHANGE].concat()
}

const NO_MERGE: &str = "isn't the merge";

#[test]
fn crates_of_both_sides_go_onto_main() {
    const ELSE: &str = "Cargo.lock holds something else than";
    const VALVE: &str = "[[package]]\nname = \"valve\"\nversion = \"3.1.0\"\nsource = \"registry+https://example.org\"\n\n[[package]]\nname = \"xtask\"";
    let both = with(&["quay", "quill"]);
    let seed = both.split_inclusive("\n\n").find(|part| part.contains("name = \"seed\"")).expect("it is there");
    // What the change hears, or nothing if it goes in, a text of the merged Cargo.lock, and what the tested commit has there.
    let cases: [(&str, &str, &str, &str); 8] = [
        ("crates and agreements of both", "", "", ""),
        ("another checksum of a library", ELSE, "\"5555", "\"7555"),
        ("a library more", ELSE, "[[package]]\nname = \"xtask\"", VALVE),
        ("a library less", ELSE, seed, ""),
        ("a library that uses less", ELSE, "\ndependencies = [\n \"fig\",\n]\n\n[[package]]\nname = \"quay\"", "\n\n[[package]]\nname = \"quay\""),
        ("a crate that comes from elsewhere", ELSE, "\"quay\"\nversion = \"0.1.0\"\n", "\"quay\"\nversion = \"0.1.0\"\nsource = \"git+https://example.org\"\n"),
        ("another remark", ELSE, "# Written by Cargo.", "# Written by hand."),
        ("a remark above a crate", ELSE, "[[package]]\nname = \"quay\"", "# Hello.\n[[package]]\nname = \"quay\""),
    ];
    each(&cases, |(name, why, from, to)| {
        let lock = if from.is_empty() { both.clone() } else { both.replacen(from, to, 1) };
        let p = both_added(2, &[(LOOSENED, &agreed()), (LOCK, &lock)]);
        let tree = p.hand_over(|p| p.edit(&[PASSES]));
        if why.is_empty() { p.goes_in(name, &tree) } else { p.stays_out(name, why) }
    });
}

#[test]
fn agreements_of_both_sides_go_onto_main() {
    const ELSE: &str = "checks.md holds something else than";
    // What the change hears, or nothing if it goes in, how many files are in conflict, and the list of the tested commit.
    let cases: [(&str, &str, usize, String); 6] = [
        ("agreements of both", "", 1, agreed()),
        ("those of the change above those of main", ELSE, 1, [LIST, OF_THE_CHANGE, OF_MAIN].concat()),
        ("an agreement that neither has", ELSE, 1, agreed() + "| 2026-12-23 | LAB-04 |\n"),
        ("an old agreement in other words", ELSE, 1, agreed().replace("LAB-01", "LAB-09")),
        ("an agreement of the change that is lost", ELSE, 1, [LIST, OF_MAIN].concat()),
        ("an agreement of main that is lost beside Cargo.lock", ELSE, 2, [LIST, OF_THE_CHANGE].concat()),
    ];
    each(&cases, |(name, why, count, list)| {
        let p = both_added(*count, &[(LOOSENED, list.as_str()), (LOCK, &with(&["quay", "quill"]))][..*count]);
        let tree = p.hand_over(|_| ());
        if why.is_empty() { p.goes_in(name, &tree) } else { p.stays_out(name, why) }
    });
}

#[test]
fn nothing_else_is_settled_beside_the_two() {
    let (agreed, both) = (agreed(), with(&["quay", "quill"]));
    let tested = [(LOOSENED, agreed.as_str()), (LOCK, &both), (PAGE, "Another page\n")];
    each(&[("another page that only the job changed", 2), ("a page that both changed", 3)], |(name, count)| {
        let p = both_added(*count, &tested);
        p.hand_over(|_| ());
        p.stays_out(name, NO_MERGE)
    });
    each(&[LOCK, LOOSENED], |path| {
        let mut p = both_added(2, &tested[..2]);
        p.git(&["read-tree", &p.commit]);
        p.git(&["update-index", "--cacheinfo", &format!("100755,{},{path}", p.git(&["rev-parse", &format!("{}:{path}", p.commit)]))]);
        p.tests_what_git_holds();
        p.hand_over(|_| ());
        p.stays_out(&format!("{path} as a program"), NO_MERGE)
    });
}
