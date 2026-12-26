//! Draws the fixed views and compares them with the approved ones: `cargo run --release -p conformance-views -- <what to do>`
//!
//! draw FOLDER     draws every view into a folder
//! compare FOLDER  the same, and compares each with its approved picture in goldens/. Where one changed, FOLDER also gets a
//!                 sheet: the approved picture, the new one, and where they differ. Sheets of an earlier run go
//! approve FOLDER  takes the pictures in FOLDER as the approved ones. The reviewer or the technical director does this after
//!                 looking at the sheets, never the author of the change

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use conformance_views::flip::{flip, worst_window};
use conformance_views::list::{draw, views};
use conformance_views::picture::Picture;
use conformance_views::pinned::rerun_pinned;
use conformance_views::studio::Studio;

const GOLDENS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens");
/// The driver that drew the approved pictures.
const DRIVER: &str = "driver.txt";

fn main() -> ExitCode {
    if let Some(ended) = rerun_pinned() {
        return ended;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["draw", folder] => draw_into(Path::new(folder)),
        ["compare", folder] => draw_into(Path::new(folder)).and_then(|()| compare(Path::new(folder))),
        ["approve", folder] => approve(Path::new(folder)),
        _ => Err("say what to do: draw FOLDER, compare FOLDER or approve FOLDER".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn draw_into(folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let studio = Studio::open()?;
    fs::write(folder.join(DRIVER), format!("{}\n", studio.driver)).map_err(|e| e.to_string())?;
    let mut failed = Ok(());
    draw(&studio, |view, picture, took| {
        println!("{:12} {:.2} s for the first picture, {:.2} s for the last", view.name, took[0], took[took.len() - 1]);
        if let Err(problem) = picture.save(&file(folder, &view.name)) {
            failed = Err(problem);
        }
    });
    failed
}

fn file(folder: &Path, view: &str) -> std::path::PathBuf {
    folder.join(format!("{view}.png"))
}

fn compare(folder: &Path) -> Result<(), String> {
    let goldens = Path::new(GOLDENS);
    let read = |at: &Path| fs::read_to_string(at.join(DRIVER)).unwrap_or_else(|_| "one nobody noted".into());
    if read(goldens) != read(folder) {
        println!("note: the approved pictures were drawn by another driver: {}", read(goldens).trim());
    }
    for view in views() {
        let new = Picture::load(&file(folder, &view.name))?;
        let (approved, sheet) = (file(goldens, &view.name), file(folder, &format!("{}-sheet", view.name)));
        if sheet.exists() {
            fs::remove_file(&sheet).map_err(|e| format!("{}: {e}", sheet.display()))?;
        }
        if !approved.exists() {
            println!("{:12} has no approved picture yet", view.name);
            continue;
        }
        let old = Picture::load(&approved)?;
        if old.size() != new.size() {
            println!("{:12} has another size than its approved picture", view.name);
            continue;
        }
        println!("{:12} worst window {:.4}, {} pixels differ", view.name, worst_window(&old, &new), old.differing(&new));
        if old != new {
            before_and_after(&old, &new).save(&sheet)?;
        }
    }
    Ok(())
}

/// Before, after, and the difference in gray, from top to bottom.
fn before_and_after(old: &Picture, new: &Picture) -> Picture {
    let mut pixels = old.pixels.clone();
    pixels.extend(&new.pixels);
    pixels.extend(flip(old, new).iter().map(|e| [(e * 255.0) as u8; 3]));
    Picture { width: old.width, pixels }
}

fn approve(folder: &Path) -> Result<(), String> {
    let goldens = Path::new(GOLDENS);
    let names = views().into_iter().map(|v| format!("{}.png", v.name)).chain([DRIVER.to_owned()]);
    for name in names {
        fs::copy(folder.join(&name), goldens.join(&name)).map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}
