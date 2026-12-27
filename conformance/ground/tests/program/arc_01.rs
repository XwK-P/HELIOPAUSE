//! ARC-01: the core needs no graphics driver and no window system.

use std::collections::BTreeSet;
use std::process::Command;

use conformance_ground::program::{cargo, helio, repository};
use conformance_register::report;

/// Libraries that talk to a graphics driver or a window system, as programs name them.
const SCREENS: [&str; 14] = [
    "libvulkan",
    "vulkan-1.dll",
    "libGL.so",
    "libGLX",
    "libEGL",
    "opengl32.dll",
    "d3d12.dll",
    "dxgi.dll",
    "Metal.framework",
    "libX11",
    "libxcb",
    "libwayland",
    "libxkbcommon",
    "AppKit.framework",
];
/// Where such programs look for a screen or a driver.
const PLACES: [&str; 6] = ["DISPLAY", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "VK_ICD_FILENAMES", "VK_DRIVER_FILES", "LIBGL_DRIVERS_PATH"];

fn without_a_screen(mut cargo: Command) -> Command {
    for place in PLACES {
        cargo.env_remove(place);
    }
    // Vulkan finds drivers by itself unless it is told where to look. There are none here.
    cargo.env("VK_DRIVER_FILES", "/no/driver").env("VK_ICD_FILENAMES", "/no/driver").env("LIBGL_DRIVERS_PATH", "/no/driver");
    cargo
}

/// The crates of the core that exist: the first three groups in the table of docs/tech/01, section 3.
fn core() -> BTreeSet<String> {
    let table = std::fs::read_to_string(repository().join("docs/tech/01-architecture.md")).expect("the document can be read");
    let groups = table.lines().filter(|line| ["| Foundations |", "| Physics |", "| Campaign |"].iter().any(|group| line.starts_with(group)));
    // The names stand between backticks in the second column.
    let names = groups.flat_map(|line| line.split('|').nth(2).expect("the table has a column of crates").split('`').skip(1).step_by(2));
    names.filter(|name| repository().join("crates").join(name).is_dir()).map(String::from).collect()
}

/// Whether `helio` is made of this crate.
fn is_in_helio(name: &str) -> bool {
    let tree = cargo().args(["tree", "--locked", "--package", "helio", "--edges", "normal", "--prefix", "none"]).output().expect("Cargo starts");
    String::from_utf8(tree.stdout).expect("Cargo writes text").lines().any(|line| line.split(' ').next() == Some(name))
}

#[test]
fn needs_no_screen() {
    let core = core();
    // Until the probe exists there is nothing to say about it.
    if !["sim-orbit", "helio-ephemeris", "helio-world", "helio-sched"].iter().all(|name| core.contains(*name) && is_in_helio(name)) {
        panic!("helio doesn't contain the probe yet");
    }
    let fails = |name: &&String| !without_a_screen(cargo()).args(["test", "--quiet", "--locked", "--package", name]).status().expect("Cargo starts").success();
    report("ARC-01", "crates of the core that fail their tests without a screen", core.iter().filter(fails).count() as f64);
    let program = std::fs::read(helio()).expect("the program can be read");
    let named = |library: &&&str| program.windows(library.len()).any(|bytes| bytes == library.as_bytes());
    report("ARC-01", "graphics and window libraries that the program names", SCREENS.iter().filter(named).count() as f64);
}
