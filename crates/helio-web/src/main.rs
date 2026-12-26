//! `cargo run -p helio-web [FOLDER]` puts the browser version into one folder of four files, `target/web`
//! if none is named. Nothing in it comes from another server, so it can be served from anywhere, or
//! published as one private page.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// Scripts of the page, in the order they need each other.
const SCRIPTS: [&str; 3] = ["controls.js", "speaker.js", "main.js"];
/// What the folder holds in the end.
const FILES: [&str; 4] = ["index.html", "helio_web.js", "helio_web_bg.wasm", "sound.js"];
const FONTS: [&str; 2] = ["B612-Regular-web.woff", "Barlow-Light-web.woff"];

fn main() -> ExitCode {
    let folder = std::env::args_os().nth(1).map_or(root().join("target/web"), |f| std::env::current_dir().unwrap_or_default().join(f));
    match build(&folder) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn build(folder: &Path) -> Result<(), String> {
    let bindgen = bindgen()?;
    show(
        "cargo",
        &["build", "--locked", "--profile", "web", "--target", "wasm32-unknown-unknown", "--target-dir", "target", "--package", "helio-web", "--lib"],
    )?;
    // Files of the same names are written over; whatever else is in the folder stays.
    fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let out = folder.to_str().ok_or("the folder's name isn't text")?;
    show(
        bindgen,
        &[
            "target/wasm32-unknown-unknown/web/helio_web.wasm",
            "--target",
            "web",
            "--no-typescript",
            "--remove-name-section",
            "--remove-producers-section",
            "--out-dir",
            out,
        ],
    )?;
    let glue = read(&folder.join("helio_web.js"))?;
    write(&folder.join("helio_web.js"), &(page("words.js")? + &glue))?;
    write(&folder.join("sound.js"), &page("sound.js")?)?;
    write(&folder.join("index.html"), &index()?)?;
    println!("\n{}", folder.display());
    let sizes = sizes(folder)?;
    for (name, bytes) in &sizes {
        println!("  {name:<20} {:>8.1} kB", *bytes as f64 / 1e3);
    }
    println!("  {:<20} {:>8.1} kB", "together", sizes.iter().map(|s| s.1).sum::<u64>() as f64 / 1e3);
    println!("Look at it: python3 -m http.server --directory {} 8000, then http://localhost:8000", folder.display());
    Ok(())
}

/// The page with its look, its fonts and its scripts inside.
fn index() -> Result<String, String> {
    let mut style = page("style.css")?;
    for font in FONTS {
        let bytes = fs::read(fonts().join(font)).map_err(|e| format!("{font}: {e}"))?;
        style = put(&style, font, &format!("data:font/woff;base64,{}", base64(&bytes)))?;
    }
    let mut script = String::new();
    for name in SCRIPTS {
        // Only the game's own code is still imported; the parts of the page now share one scope.
        let lines = page(name)?;
        let lines = lines.lines().filter(|l| !SCRIPTS.iter().any(|s| l.starts_with("import") && l.contains(s)));
        lines.for_each(|l| script.extend([l.strip_prefix("export ").unwrap_or(l), "\n"]));
    }
    let license = |name| {
        let text = read(&fonts().join(name))?;
        // Rows of dashes would end the comment that the license stands in.
        Ok::<_, String>(text.lines().filter(|l| !l.contains("--")).collect::<Vec<_>>().join("\n"))
    };
    let html = put(&page("index.html")?, "<link rel=\"stylesheet\" href=\"style.css\">", &format!("<style>\n{style}</style>"))?;
    let html = put(&html, "<script type=\"module\" src=\"main.js\"></script>", &format!("<script type=\"module\">\n{script}</script>"))?;
    let licenses = [license("B612-OFL.txt")?, license("Barlow-OFL.txt")?].join("\n\n");
    let film = read(&root().join("LICENSES/MIT-minimal-agx.txt"))?;
    Ok(format!("{html}<!--\nThe fonts in this page, cut down to the letters it needs:\n\n{licenses}\n\nWhat the film curve was shaped after:\n\n{film}-->\n"))
}

/// Exactly one `what` becomes `with`.
fn put(text: &str, what: &str, with: &str) -> Result<String, String> {
    if text.matches(what).count() == 1 { Ok(text.replace(what, with)) } else { Err(format!("the page should name {what} once")) }
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for part in bytes.chunks(3) {
        let bits = part.iter().chain([&0; 2]).take(3).fold(0, |n, b| n << 8 | usize::from(*b));
        for i in 0..4 {
            out.push(if i <= part.len() { char::from(LETTERS[bits >> (18 - 6 * i) & 63]) } else { '=' });
        }
    }
    out
}

/// The generator must be exactly as old as the library it generates for.
fn bindgen() -> Result<PathBuf, String> {
    let lock = read(&root().join("Cargo.lock"))?;
    let entry = lock.split("[[package]]").find(|p| p.contains("name = \"wasm-bindgen\"\n")).ok_or("wasm-bindgen is not in Cargo.lock")?;
    let wanted = entry.split('"').nth(3).ok_or("Cargo.lock has an unknown form")?;
    let ours = root().join("target/tools/bin/wasm-bindgen");
    for program in [ours, "wasm-bindgen".into()] {
        let said = Command::new(&program).arg("--version").stdin(Stdio::null()).output();
        if said.is_ok_and(|said| String::from_utf8_lossy(&said.stdout).split_whitespace().nth(1) == Some(wanted)) {
            return Ok(program);
        }
    }
    Err(format!("First, once:\n  rustup target add wasm32-unknown-unknown\n  cargo install wasm-bindgen-cli --version {wanted} --locked --root target/tools"))
}

/// Runs a program in the repository's root and shows its output as it comes.
fn show(program: impl AsRef<Path>, args: &[&str]) -> Result<(), String> {
    let name = program.as_ref().display();
    let status = Command::new(program.as_ref()).args(args).current_dir(root()).status().map_err(|e| format!("{name} did not start: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{name} {} failed", args.join(" "))) }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fonts() -> PathBuf {
    root().join("crates/helio-ui/fonts")
}

fn page(name: &str) -> Result<String, String> {
    read(&root().join("crates/helio-web/page").join(name))
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn sizes(folder: &Path) -> Result<Vec<(String, u64)>, String> {
    let size = |name: &str| fs::metadata(folder.join(name)).map(|m| (name.to_owned(), m.len())).map_err(|e| format!("{name}: {e}"));
    let mut sizes = FILES.into_iter().map(size).collect::<Result<Vec<_>, _>>()?;
    sizes.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    Ok(sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads() {
        assert_eq!([&b"Man"[..], b"Ma", b"M", b""].map(base64), ["TWFu", "TWE=", "TQ==", ""]);
    }

    #[test]
    fn the_page_is_whole() {
        let html = index().unwrap();
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("class Speaker") && html.contains("function listen") && html.contains("SIL OPEN FONT LICENSE"));
        assert!(html.contains("Benjamin Wrensch"));
        assert!(!html.contains("src=\"") && !html.contains("./controls.js") && !html.contains("\nexport "));
    }
}
