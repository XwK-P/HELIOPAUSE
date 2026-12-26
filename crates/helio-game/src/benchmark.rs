//! Runs the benchmark (experiment X-03): no waiting for the screen, a fixed picture size, every
//! frame timed. Then says what came out, on screen and in two files.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::time::Real;
use bevy::window::{PresentMode, PrimaryWindow};
use helio_ui::benchmark::{Machine, PassTimes, Report, Sample, Stage};

use crate::desk::{Desk, DeskSystems};
use crate::picture::Drawn;
use crate::timing::Timing;

pub struct BenchmarkPlugin;

impl Plugin for BenchmarkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bench>().add_systems(Update, (vsync, measure, finish, leave).chain().before(DeskSystems));
    }
}

const HIDDEN: &str = "Nothing was drawn, because the window was hidden or nobody is connected to this computer's screen. \
                      Run it again with the window in front, or with --no-window.";
/// A picture that takes this long isn't slow, it is not drawn at all, s.
const LONGEST_WAIT: f32 = 5.0;

#[derive(Resource, Default)]
pub struct Bench {
    /// Pictures drawn so far, and the time since the last one, s.
    pictures: u64,
    waited: f32,
    passes: PassTimes,
    memory: Arc<Mutex<Option<u64>>>,
    memory_asked: f32,
    pub outcome: Option<Outcome>,
}

pub enum Outcome {
    /// The last result, and where it was saved, once it is.
    Measured(Box<Report>, Saved),
    /// Why there is no result.
    Stopped(&'static str),
}

#[derive(Clone, Default)]
pub struct Saved(Arc<Mutex<Option<Result<PathBuf, String>>>>);

impl Saved {
    pub fn get(&self) -> Option<Result<PathBuf, String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// The screen would hold a fast computer back, so it isn't waited for.
fn vsync(desk: Res<Desk>, mut window: Single<&mut Window, With<PrimaryWindow>>) {
    let wanted = if desk.session.benchmark().is_some() { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync };
    if window.present_mode != wanted {
        window.present_mode = wanted;
    }
}

fn measure(mut desk: ResMut<Desk>, mut bench: ResMut<Bench>, timing: Res<Timing>, drawn: Res<Drawn>, time: Res<Time<Real>>) {
    let Some(run) = desk.session.benchmark() else {
        bench.waited = 0.0;
        return;
    };
    // Behind another window nothing is drawn, and the empty frames that follow each other then would look fast.
    let since = if drawn.building { 0.0 } else { bench.waited + time.delta_secs() };
    let fresh = std::mem::replace(&mut bench.pictures, drawn.pictures) != drawn.pictures;
    bench.waited = if fresh { 0.0 } else { since };
    if bench.waited > LONGEST_WAIT {
        desk.session.stop();
        bench.outcome = Some(Outcome::Stopped(HIDDEN));
        return;
    }
    if run.stage() == Stage::Settling {
        bench.passes = PassTimes::default();
        *bench.memory.lock().unwrap_or_else(PoisonError::into_inner) = None;
        bench.memory_asked = 0.0;
        bench.outcome = None;
        return;
    }
    // Three looks at memory are enough to find its peak, because nothing is loaded on the way.
    if run.progress() >= bench.memory_asked {
        bench.memory_asked += 0.45;
        look_at_memory(bench.memory.clone());
    }
    if !fresh {
        return;
    }
    if let Some(times) = &drawn.times {
        bench.passes.add(times);
    }
    let renderer = drawn.record_seconds;
    desk.session.record(Sample { frame: since, host: (timing.busy_seconds() - renderer).max(0.0), renderer });
}

fn finish(mut desk: ResMut<Desk>, mut bench: ResMut<Bench>, adapter: Res<RenderAdapterInfo>, window: Single<&Window, With<PrimaryWindow>>) {
    let Some(report) = desk.session.take_result().and_then(|samples| Report::from_samples(&samples)) else {
        return;
    };
    let report = Report {
        build: env!("CARGO_PKG_VERSION").into(),
        machine: machine(&adapter),
        quality: desk.quality_name().into(),
        size: desk.options.inside.unwrap_or(report.size),
        window: if desk.options.no_window { [0, 0] } else { [window.physical_width(), window.physical_height()] },
        vsync: "asked off",
        passes: bench.passes.list(),
        peak_memory: *bench.memory.lock().unwrap_or_else(PoisonError::into_inner),
        ..report
    };
    println!("{}", report.text());
    let saved = Saved::default();
    bench.outcome = Some(Outcome::Measured(Box::new(report.clone()), saved.clone()));
    // The first time, a Mac asks the player whether the game may write in their Documents.
    let folder = desk.options.out.clone();
    std::thread::spawn(move || {
        let result = save(&report, folder.as_deref());
        match &result {
            Ok(path) => info!("saved {}", path.display()),
            Err(problem) => error!("{problem}"),
        }
        *saved.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
    });
}

/// A benchmark asked for on the command line ends the program.
fn leave(desk: Res<Desk>, bench: Res<Bench>, mut exit: MessageWriter<AppExit>) {
    if !desk.options.benchmark {
        return;
    }
    match &bench.outcome {
        Some(Outcome::Measured(_, saved)) => {
            if let Some(result) = saved.get() {
                exit.write(if result.is_ok() { AppExit::Success } else { AppExit::error() });
            }
        }
        Some(Outcome::Stopped(why)) => {
            error!("{why}");
            exit.write(AppExit::error());
        }
        None => {}
    }
}

fn machine(adapter: &RenderAdapterInfo) -> Machine {
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    Machine {
        system: format!("{} {}, {cores} processor threads", std::env::consts::OS, std::env::consts::ARCH),
        graphics: adapter.name.clone(),
        interface: format!("{:?}", adapter.backend),
        driver: format!("{} {}", adapter.driver, adapter.driver_info).trim().into(),
        software: adapter.device_type == wgpu::DeviceType::Cpu,
    }
}

fn save(report: &Report, folder: Option<&str>) -> Result<PathBuf, String> {
    let folder = folder.map(PathBuf::from).or_else(documents).unwrap_or_else(|| PathBuf::from("."));
    let text = folder.join("benchmark.txt");
    let write = || {
        std::fs::create_dir_all(&folder)?;
        keep_earlier(&folder)?;
        std::fs::write(&text, report.text())?;
        std::fs::write(folder.join("benchmark.json"), report.json())
    };
    write().map(|()| text).map_err(|e| format!("The result could not be saved in {}: {e}", folder.display()))
}

/// The result that is there gets the next free number, so that two can be compared.
fn keep_earlier(folder: &Path) -> std::io::Result<()> {
    let numbered = |n: u32| ["txt", "json"].map(|kind| (folder.join(format!("benchmark.{kind}")), folder.join(format!("benchmark-{n}.{kind}"))));
    let free = (1..).map(numbered).find(|pair| pair.iter().all(|(_, kept)| !kept.exists()));
    for (last, kept) in free.into_iter().flatten() {
        if last.exists() {
            std::fs::rename(last, kept)?;
        }
    }
    Ok(())
}

fn documents() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join("Documents").join("HELIOPAUSE"))
}

/// Puts text on the clipboard with the system's own program.
pub fn copy(text: &str) -> bool {
    let program: &[&str] = match std::env::consts::OS {
        "macos" => &["pbcopy"],
        "windows" => &["clip"],
        _ => &["xclip", "-selection", "clipboard"],
    };
    let child = Command::new(program[0]).args(&program[1..]).stdin(Stdio::piped()).stderr(Stdio::null()).spawn();
    child.is_ok_and(|mut child| {
        let written = child.stdin.take().is_some_and(|mut pipe| std::io::Write::write_all(&mut pipe, text.as_bytes()).is_ok());
        written && child.wait().is_ok_and(|status| status.success())
    })
}

/// Asks the system how much memory the game uses, on another thread because that takes a while.
fn look_at_memory(peak: Arc<Mutex<Option<u64>>>) {
    std::thread::spawn(move || {
        if let Some(now) = memory() {
            let mut peak = peak.lock().unwrap_or_else(PoisonError::into_inner);
            *peak = Some(peak.unwrap_or(0).max(now));
        }
    });
}

/// On a Mac this is the footprint that Activity Monitor shows, with the graphics memory in it.
#[cfg(target_os = "macos")]
fn memory() -> Option<u64> {
    let pid = std::process::id().to_string();
    let out = Command::new("top").args(["-l", "1", "-pid", &pid, "-stats", "mem"]).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    amount(text.trim_end().lines().last()?)
}

/// The most main memory the program has ever used.
#[cfg(target_os = "linux")]
fn memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
    amount(&line.replace(" kB", "K"))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn memory() -> Option<u64> {
    None
}

/// `1234K`, `321M+` or `2G` in bytes.
#[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
fn amount(text: &str) -> Option<u64> {
    let text = text.trim().trim_end_matches(['+', '-']);
    let unit = match text.chars().last()? {
        'K' => 1 << 10,
        'M' => 1 << 20,
        'G' => 1 << 30,
        _ => 1,
    };
    Some(text.trim_end_matches(['B', 'K', 'M', 'G']).trim().parse::<u64>().ok()? * unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earlier_results_are_kept() {
        let folder = std::env::temp_dir().join(format!("heliopause-benchmark-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for run in ["first", "second", "third"] {
            keep_earlier(&folder).unwrap();
            for kind in ["txt", "json"] {
                std::fs::write(folder.join(format!("benchmark.{kind}")), run).unwrap();
            }
        }
        for kind in ["txt", "json"] {
            let read = |name: &str| std::fs::read_to_string(folder.join(format!("{name}.{kind}"))).unwrap();
            assert_eq!(["benchmark-1", "benchmark-2", "benchmark"].map(read), ["first", "second", "third"]);
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn reads_amounts_of_memory() {
        assert_eq!(amount("  1024K"), Some(1 << 20));
        assert_eq!(amount("812M+"), Some(812 << 20));
        assert_eq!(amount("17B"), Some(17));
        assert_eq!(amount("nothing"), None);
    }
}
