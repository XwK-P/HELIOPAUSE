//! Builds a program of the game with Cargo, runs it and talks to it in lines of JSON.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::Value;

/// The longest wait for one answer or for the end of a run, so that a program that hangs ends a test and doesn't stop `verify` for good.
const PATIENCE: Duration = Duration::from_secs(120);

/// The top folder of the repository.
pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("this crate is two folders deep")
}

/// Cargo, started in the repository.
pub fn cargo() -> Command {
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")));
    cargo.current_dir(repository());
    cargo
}

/// The headless program.
pub fn helio() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| build(&["--package", "helio"]))
}

/// Runs the headless program until it ends. Its exit code, or nothing if it doesn't end in time, and what it wrote to standard output.
pub fn run(args: &[&str]) -> (Option<i32>, String) {
    let started = Command::new(helio()).args(args).current_dir(repository()).stdin(Stdio::null()).stdout(Stdio::piped()).spawn();
    let mut child = started.expect("the program starts");
    let mut output = child.stdout.take().expect("the output is a pipe");
    let (send, written) = channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        // Whatever stops the reading, what came before it was written.
        let _ = output.read_to_end(&mut bytes);
        let _ = send.send(bytes);
    });
    let Ok(bytes) = written.recv_timeout(PATIENCE) else {
        println!("helio {} takes too long", args.join(" "));
        let _ = child.kill();
        let _ = child.wait();
        return (None, String::new());
    };
    (child.wait().ok().and_then(|status| status.code()), String::from_utf8_lossy(&bytes).into_owned())
}

/// The console panel without a window.
pub fn panel() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| build(&["--package", "helio-ui-console", "--example", "panel"]))
}

fn build(what: &[&str]) -> PathBuf {
    let built = cargo().args(["build", "--quiet", "--locked", "--message-format", "json"]).args(what).stderr(Stdio::inherit()).output();
    let built = built.expect("Cargo starts");
    if !built.status.success() {
        panic!("cargo build {} failed", what.join(" "));
    }
    let lines = String::from_utf8(built.stdout).expect("Cargo writes text");
    let program = lines.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()?["executable"].as_str().map(PathBuf::from)).next_back(); // not a limit: finds a path
    program.unwrap_or_else(|| panic!("cargo build {} made no program", what.join(" ")))
}

/// A running program that answers each line with a line.
pub struct Program {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Program {
    /// Starts it and reads its first line, which must name this protocol.
    pub fn start(program: &Path, args: &[&str], protocol: &str) -> Program {
        let started = Command::new(program).args(args).current_dir(repository()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn();
        let mut child = started.unwrap_or_else(|e| panic!("{}: {e}", program.display()));
        let (send, lines) = channel();
        let output = BufReader::new(child.stdout.take().expect("the output is a pipe"));
        std::thread::spawn(move || {
            // It ends with the program's output, or when nobody listens any more.
            for line in output.lines() {
                let Ok(line) = line else { return };
                let Ok(()) = send.send(line) else { return };
            }
        });
        let input = child.stdin.take();
        let mut program = Program { child, input, lines };
        let first = program.read("its first line");
        if first["protocol"].as_str() != Some(protocol) {
            panic!("the first line is {first} and doesn't name {protocol}");
        }
        program
    }

    /// The answer to a request.
    ///
    /// # Panics
    /// If it is an error or doesn't come. The checks that depend on it then count as not measured.
    pub fn ask(&mut self, request: &Value) -> Value {
        let answer = self.try_ask(request);
        if answer.get("error").is_some() {
            panic!("{request} was answered with {answer}");
        }
        answer
    }

    /// The answer to a request, which may be an error.
    pub fn try_ask(&mut self, request: &Value) -> Value {
        self.answer(&request.to_string())
    }

    /// The answer to a line, which may be no request at all.
    pub fn answer(&mut self, line: &str) -> Value {
        let input = self.input.as_mut().expect("the input is open until the end");
        writeln!(input, "{line}").and_then(|()| input.flush()).unwrap_or_else(|e| panic!("{line}: the program stopped reading: {e}"));
        self.read(line)
    }

    /// Closes its input. Its exit code, or nothing if it goes on or a signal ended it.
    pub fn end(mut self) -> Option<i32> {
        drop(self.input.take());
        for _ in 0..200 {
            std::thread::sleep(Duration::from_millis(50));
            if let Ok(Some(ended)) = self.child.try_wait() {
                return ended.code();
            }
        }
        None
    }

    fn read(&mut self, what: &str) -> Value {
        let line = self.lines.recv_timeout(PATIENCE).unwrap_or_else(|e| panic!("no answer to {what}: {e}"));
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("{what} was answered with something that isn't JSON, {e}: {line}"))
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // With its input closed it ends by itself. Stop it anyway, because a test that failed doesn't wait.
        drop(self.input.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The number under a key.
pub fn number(answer: &Value, key: &str) -> f64 {
    answer[key].as_f64().unwrap_or_else(|| panic!("no number {key} in {answer}"))
}

/// The whole number under a key.
pub fn whole(answer: &Value, key: &str) -> i64 {
    answer[key].as_i64().unwrap_or_else(|| panic!("no whole number {key} in {answer}"))
}

/// The text under a key.
pub fn text<'a>(answer: &'a Value, key: &str) -> &'a str {
    answer[key].as_str().unwrap_or_else(|| panic!("no text {key} in {answer}"))
}

/// The list under a key.
pub fn list<'a>(answer: &'a Value, key: &str) -> &'a [Value] {
    answer[key].as_array().unwrap_or_else(|| panic!("no list {key} in {answer}"))
}

/// A list of exactly `N` numbers.
pub fn numbers<const N: usize>(list: &Value) -> [f64; N] {
    let all: Option<Vec<f64>> = list.as_array().and_then(|l| l.iter().map(Value::as_f64).collect());
    all.and_then(|l| l.try_into().ok()).unwrap_or_else(|| panic!("not {N} numbers: {list}"))
}
