//! Running other programs from the repository's root.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lies in the root").into()
}

/// Shows the program's output as it comes.
pub fn show(program: impl AsRef<Path>, args: &[&str]) -> Result<(), String> {
    let name = program.as_ref().display();
    let status = Command::new(program.as_ref()).args(args).current_dir(root()).status().map_err(|e| format!("{name} did not start: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{name} {} failed", args.join(" "))) }
}

/// Keeps the output, both kinds together, for later. The error holds it too.
pub fn keep(program: impl AsRef<Path>, args: &[&str]) -> Result<String, String> {
    let name = program.as_ref().display();
    let out = Command::new(program.as_ref()).args(args).current_dir(root()).stdin(Stdio::null()).output().map_err(|e| format!("{name} did not start: {e}"))?;
    let text = [out.stdout, out.stderr].map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).concat();
    if out.status.success() { Ok(text) } else { Err(text) }
}
