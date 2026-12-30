//! Runs the benchmark (experiments X-03 and X-14): no waiting for the screen, a fixed picture size, every
//! frame timed. Asked for on the command line it fires a second time, with the work that a picture has at a steady rate.
//! Then says what came out, on screen and in two files.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use bevy::time::Real;
use bevy::window::{PresentMode, PrimaryWindow, WindowCloseRequested};
use helio_ui::benchmark::{Machine, PassTimes, Report, Sample, Stage, gather, summary};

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
/// Without a card one picture can take ten seconds, and the whole run hours.
const NO_CARD: &str = "This computer has no graphics card that the game can use, or its driver is missing. \
                       With --quick and a small --inside the benchmark runs all the same, to see that it works.";
const LEFT: &str = "The benchmark was stopped before its end.";
/// A picture that takes this long isn't slow, it is not drawn at all, s. The second is for a machine without a card.
const LONGEST_WAIT: [f32; 2] = [5.0, 60.0];

#[derive(Resource, Default)]
pub struct Bench {
    /// Pictures drawn so far, and the time since the last one, s.
    pictures: u64,
    waited: f32,
    passes: PassTimes,
    memory: Arc<Mutex<Option<u64>>>,
    memory_asked: f32,
    graphics_memory: Option<u64>,
    /// Of this run so far, when it fires more than once.
    reports: Vec<Report>,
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

fn measure(
    mut desk: ResMut<Desk>,
    mut bench: ResMut<Bench>,
    timing: Res<Timing>,
    drawn: Res<Drawn>,
    time: Res<Time<Real>>,
    adapter: Res<RenderAdapterInfo>,
    device: Res<RenderDevice>,
) {
    let Some(run) = desk.session.benchmark() else {
        bench.waited = 0.0;
        return;
    };
    let software = adapter.device_type == wgpu::DeviceType::Cpu;
    // Behind another window nothing is drawn, and the empty frames that follow each other then would look fast.
    let since = if drawn.building { 0.0 } else { bench.waited + time.delta_secs() };
    let fresh = std::mem::replace(&mut bench.pictures, drawn.pictures) != drawn.pictures;
    bench.waited = if fresh { 0.0 } else { since };
    let hidden = bench.waited > LONGEST_WAIT[usize::from(software)];
    if hidden || software && !desk.options.quick {
        desk.session.stop();
        bench.outcome = Some(Outcome::Stopped(if hidden { HIDDEN } else { NO_CARD }));
        return;
    }
    if run.stage() == Stage::Settling {
        bench.passes = PassTimes::default();
        *bench.memory.lock().unwrap_or_else(PoisonError::into_inner) = None;
        bench.memory_asked = 0.0;
        bench.graphics_memory = None;
        bench.outcome = None;
        return;
    }
    // Three looks at memory are enough to find its peak, because nothing is loaded on the way.
    if run.progress() >= bench.memory_asked {
        bench.memory_asked += 0.45;
        look_at_memory(bench.memory.clone());
        // What the renderer of the run before has given back stays reserved.
        let on_card = device.wgpu_device().generate_allocator_report().map(|r| r.total_allocated_bytes);
        bench.graphics_memory = bench.graphics_memory.max(on_card);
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
        test: desk.test,
        pace: desk.pace,
        build: option_env!("HELIO_BUILD").unwrap_or(env!("CARGO_PKG_VERSION")).into(),
        machine: machine(&adapter),
        quality: desk.quality_name().into(),
        size: desk.options.inside.unwrap_or(desk.test.size),
        window: if desk.options.no_window { [0, 0] } else { [window.physical_width(), window.physical_height()] },
        vsync: "asked off",
        passes: bench.passes.list(),
        peak_memory: *bench.memory.lock().unwrap_or_else(PoisonError::into_inner),
        graphics_memory: bench.graphics_memory,
        ..report
    };
    let first = bench.reports.is_empty();
    gather(&mut bench.reports, report);
    let reports = bench.reports.clone();
    let report = reports.iter().find(|r| r.test == desk.test).cloned();
    // Every result is saved at once, because the next might never come.
    let saved = save_beside(reports, desk.options.out.clone(), first);
    println!("{}", report.as_ref().map_or(String::new(), Report::text));
    if !desk.fire_again() {
        bench.reports.clear();
        bench.outcome = report.map(|report| Outcome::Measured(Box::new(report), saved));
    }
}

/// Saves on a thread of its own. The first time, a Mac asks the player whether the game may write in their Documents.
fn save_beside(reports: Vec<Report>, folder: Option<String>, first: bool) -> Saved {
    let saved = Saved::default();
    let told = saved.clone();
    std::thread::spawn(move || {
        let result = save(&reports, folder.as_deref(), first);
        match &result {
            Ok(path) => info!("saved {}", path.display()),
            Err(problem) => error!("{problem}"),
        }
        *told.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
    });
    saved
}

/// A benchmark asked for on the command line ends the program.
fn leave(desk: Res<Desk>, mut bench: ResMut<Bench>, mut closed: MessageReader<WindowCloseRequested>, mut exit: MessageWriter<AppExit>) {
    if !desk.options.benchmark {
        return;
    }
    // Closing the window ends the program as if all were well.
    if bench.outcome.is_none() && (desk.session.benchmark().is_none() || closed.read().count() > 0) {
        bench.outcome = Some(Outcome::Stopped(LEFT));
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

/// Saves everything that this run has measured so far. What an earlier run left there is kept, and the `first` result of
/// this one makes room.
fn save(reports: &[Report], folder: Option<&str>, first: bool) -> Result<PathBuf, String> {
    let folder = folder.map(PathBuf::from).or_else(documents).unwrap_or_else(|| PathBuf::from("."));
    let text = folder.join("benchmark.txt");
    let texts: Vec<_> = reports.iter().map(Report::text).collect();
    let head = summary(reports) + "\n";
    let write = || {
        std::fs::create_dir_all(&folder)?;
        if first {
            keep_earlier(&folder)?;
        }
        std::fs::write(&text, head + &texts.join("\n"))?;
        std::fs::write(folder.join("benchmark.json"), reports.iter().map(Report::json).collect::<String>())
    };
    write().map(|()| text.clone()).map_err(|e| format!("The result could not be saved in {}: {e}", folder.display()))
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

/// Main memory. The system also knows the most there ever was, but that would count the run before as well.
#[cfg(target_os = "linux")]
fn memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?;
    amount(&line.replace(" kB", "K"))
}

/// Main memory, as on Linux. What lies on the graphics card isn't in it.
#[cfg(target_os = "windows")]
fn memory() -> Option<u64> {
    let ask = format!("(Get-Process -Id {}).WorkingSet64", std::process::id());
    let out = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &ask]).stdin(Stdio::null()).output().ok()?;
    amount(&String::from_utf8(out.stdout).ok()?)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn memory() -> Option<u64> {
    None
}

/// `1234K`, `321M+` or `2G` in bytes.
#[cfg_attr(not(any(target_os = "macos", target_os = "linux", target_os = "windows")), allow(dead_code))]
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
    use helio_ui::benchmark::{MINIMUM, Pace, RECOMMENDED, Test};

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
    fn a_run_of_several_firings_ends_in_one_file() {
        let folder = std::env::temp_dir().join(format!("heliopause-benchmark-both-{}", std::process::id()));
        let samples = [(0, Sample { frame: 0.01, ..default() })];
        let report = |test: Test, pace| Report { test, pace, quality: test.quality.into(), ..Report::from_samples(&samples).unwrap() };
        for run in [1, 2] {
            let (mut reports, mut text) = (vec![], String::new());
            for (test, pace) in [(RECOMMENDED, Pace::Free), (MINIMUM, Pace::Free), (RECOMMENDED, Pace::Steady(60.0)), (MINIMUM, Pace::Steady(60.0))] {
                let first = reports.is_empty();
                gather(&mut reports, report(test, pace));
                text = std::fs::read_to_string(save(&reports, folder.to_str(), first).unwrap()).unwrap();
                assert!(text.starts_with("Recommended"), "{text}");
            }
            assert!(text.contains("(X-14)") && text.contains("(X-03)"), "{text}");
            assert_eq!(text.matches("Steady 60").count(), 4, "one for each test, in the summary and in the text: {text}");
            let json = std::fs::read_to_string(folder.join("benchmark.json")).unwrap();
            assert_eq!((json.lines().count(), std::fs::read_dir(&folder).unwrap().count()), (2, 2 * run));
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
