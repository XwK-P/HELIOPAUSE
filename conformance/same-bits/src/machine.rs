//! This machine: what it is, and our headless program on it.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

/// Its answers are those of the profile that this program was built with.
const IS_RELEASE: bool = !cfg!(debug_assertions);

/// The top folder of the repository.
pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("this crate is two folders deep")
}

/// The name of its folder after `same-bits-`.
fn name() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "aarch64") => "arm",
        ("macos", _) => "mac",
        (system, _) => system,
    }
}

/// For whoever reads the comparison. Only the name and the commit decide anything.
pub fn about() -> BTreeMap<String, String> {
    let said = |program: &str, words: &[&str]| {
        let done = Command::new(program).args(words).current_dir(repository()).output().ok().filter(|done| done.status.success());
        done.map(|done| String::from_utf8_lossy(&done.stdout).trim().to_string())
    };
    let commit = said("git", &["rev-parse", "HEAD"]);
    let changed = said("git", &["status", "--porcelain", "--untracked-files=no"]).is_none_or(|files| !files.is_empty());
    let compiler = said("rustc", &["--version", "--verbose"]).map(|lines| lines.lines().map(String::from).collect::<Vec<_>>().join(", "));
    let info = std::fs::read_to_string("/proc/cpuinfo").ok();
    let model = info.and_then(|text| text.lines().find_map(|line| line.strip_prefix("model name")).map(|name| name.trim_matches([' ', '\t', ':']).to_string()));
    let model = model.or_else(|| said("sysctl", &["-n", "machdep.cpu.brand_string"])).or_else(|| std::env::var("PROCESSOR_IDENTIFIER").ok());
    let unknown = || String::from("unknown");
    BTreeMap::from([
        ("machine".into(), name().into()),
        ("system".into(), std::env::consts::OS.into()),
        ("processor".into(), format!("{}, {}", std::env::consts::ARCH, model.unwrap_or_else(unknown))),
        ("compiler".into(), compiler.unwrap_or_else(unknown)),
        ("profile".into(), if IS_RELEASE { "release" } else { "debug" }.into()),
        ("commit".into(), commit.map_or_else(unknown, |id| if changed { format!("{id} and changes") } else { id })),
    ])
}

/// Builds the headless program as this one was built.
pub fn helio() -> Result<PathBuf, String> {
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")));
    cargo.current_dir(repository()).args(["build", "--quiet", "--locked", "--package", "helio", "--message-format", "json"]);
    // The night tells the compiler its commit. `helio run` would write it into each result, and none would be as recorded.
    cargo.env_remove("HELIO_BUILD");
    if IS_RELEASE {
        cargo.arg("--release");
    }
    let built = cargo.stderr(Stdio::inherit()).output().map_err(|e| format!("Cargo: {e}"))?;
    if !built.status.success() {
        return Err("helio can't be built".into());
    }
    let lines = String::from_utf8_lossy(&built.stdout);
    let made = |line: &str| serde_json::from_str::<Value>(line).ok()?["executable"].as_str().map(PathBuf::from);
    lines.lines().find_map(made).ok_or("Cargo names no program".into())
}

/// Runs it with these words and this input, and gives the lines of its output.
pub fn run(helio: &Path, words: &[&str], input: String) -> Result<Vec<String>, String> {
    let told = |e: std::io::Error| format!("helio {}: {e}", words.join(" "));
    let mut child = Command::new(helio).args(words).current_dir(repository()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(told)?;
    let mut to = child.stdin.take().ok_or("helio has no input")?;
    // It answers while it reads, so somebody else has to write.
    let writer = std::thread::spawn(move || to.write_all(input.as_bytes()));
    let done = child.wait_with_output().map_err(told)?;
    writer.join().map_err(|_| "the input of helio broke off")?.map_err(told)?;
    if !done.status.success() {
        return Err(format!("helio {} ended with {}", words.join(" "), done.status));
    }
    Ok(String::from_utf8_lossy(&done.stdout).lines().map(String::from).collect())
}
