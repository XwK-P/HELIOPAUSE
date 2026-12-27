//! TST-08 and TST-09: the same scene gives the same pixels, and the measure sees a small dark hole.
//!
//! The list of views is drawn twice, side by side, by two programs that share nothing.

use std::path::{Path, PathBuf};
use std::process::Command;

use conformance_register::{largest, not_here, report, smallest};
use conformance_views::flip::worst_window;
use conformance_views::list::{View, views};
use conformance_views::picture::{Picture, light};
use conformance_views::studio::Studio;

const DIFFERING: &str = "pixels that differ between two drawings of the view list, worst view";
const REDRAWN: &str = "worst window, the unchanged scene drawn again";
const HOLED: &str = "worst window of the least visible hole of 4 × 4 lit pixels";

#[test]
fn a_scene_drawn_twice_is_the_same_and_a_hole_is_seen() {
    if let Err(why) = Studio::open() {
        not_here("TST-08", DIFFERING, &why);
        not_here("TST-09", REDRAWN, &why);
        return not_here("TST-09", HOLED, &why);
    }
    let pairs = drawn_twice();
    report("TST-08", DIFFERING, largest(pairs.iter().map(|(_, a, b)| a.differing(b) as f64)));
    report("TST-09", REDRAWN, largest(pairs.iter().map(|(_, a, b)| worst_window(a, b))));
    report("TST-09", HOLED, smallest(pairs.iter().filter(|(view, ..)| view.craft).flat_map(|(_, a, _)| holes(a))));
}

fn drawn_twice() -> Vec<(View, Picture, Picture)> {
    let folders = ["first", "second"].map(|name| Path::new(env!("CARGO_TARGET_TMPDIR")).join(name));
    let drawing = folders.each_ref().map(|folder| Command::new(env!("CARGO_BIN_EXE_conformance-views")).arg("draw").arg(folder).spawn());
    for one in drawing {
        let ended = one.and_then(|mut child| child.wait()).expect("the views can be drawn");
        if !ended.success() {
            panic!("a drawing of the views ended with {ended}");
        }
    }
    let load = |folder: &PathBuf, view: &View| Picture::load(&folder.join(format!("{}.png", view.name))).expect("a view that was just drawn");
    views().into_iter().map(|view| (view.clone(), load(&folders[0], &view), load(&folders[1], &view))).collect()
}

const HOLE: usize = 4;
/// A window whose middle holds the hole, with room around it for the measure's own reach.
const AROUND: usize = 80;

/// What the measure says when a hole is cut into the picture, for every lit square of a grid.
fn holes(picture: &Picture) -> Vec<f64> {
    let [width, height] = picture.size().map(|size| size / HOLE);
    let places = (0..width * height).map(|i| [i % width * HOLE, i / width * HOLE]);
    let lit: Vec<_> = places.filter(|at| is_lit(&picture.part(*at, [HOLE, HOLE]))).collect();
    // not a limit: how many each worker gets
    let share = lit.len() / std::thread::available_parallelism().map_or(1, usize::from) + 1;
    std::thread::scope(|all| {
        let workers: Vec<_> = lit.chunks(share).map(|some| all.spawn(|| some.iter().map(|at| seen(picture, *at)).collect::<Vec<_>>())).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a hole can be measured")).collect()
    })
}

/// Every pixel is at middle gray or brighter, as the sunlit side of a craft is.
fn is_lit(part: &Picture) -> bool {
    // not a limit: chooses which places count as lit
    part.pixels.iter().all(|p| 0.2126 * light(p[0]) + 0.7152 * light(p[1]) + 0.0722 * light(p[2]) >= 0.18)
}

fn seen(picture: &Picture, [x, y]: [usize; 2]) -> f64 {
    // Windows start at multiples of 16 pixels in the whole picture, so they must here.
    let corner = [x, y].map(|v| v.saturating_sub(AROUND / 2) / 16 * 16);
    let size = picture.size();
    // not a limit: how much of the picture is measured again
    let around = [0, 1].map(|i| (AROUND + 16).min(size[i] - corner[i]));
    let before = picture.part(corner, around);
    let mut after = before.clone();
    for row in 0..HOLE {
        let start = (y - corner[1] + row) * before.width + x - corner[0];
        after.pixels[start..start + HOLE].fill([0; 3]);
    }
    worst_window(&before, &after)
}
