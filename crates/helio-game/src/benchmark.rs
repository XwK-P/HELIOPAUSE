//! Runs the benchmark (experiment X-03): no waiting for the screen, a fixed picture size, every
//! frame timed. Then says what came out, on screen and in two files.

use std::path::PathBuf;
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
        app.init_resource::<Bench>().add_systems(Update, (vsync, measure, finish).chain().before(DeskSystems));
    }
}

#[derive(Resource, Default)]
pub struct Bench {
    passes: PassTimes,
    memory: Arc<Mutex<Option<u64>>>,
    memory_asked: f32,
    /// The last result, and where it was saved.
    pub outcome: Option<Outcome>,
}

pub struct Outcome {
    pub report: Report,
    pub saved: Result<PathBuf, String>,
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
        return;
    };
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
    if let Some(times) = &drawn.times {
        bench.passes.add(times);
    }
    let renderer = drawn.record_seconds;
    desk.session.record(Sample { frame: time.delta_secs(), host: (timing.busy_seconds() - renderer).max(0.0), renderer });
}

fn finish(
    mut desk: ResMut<Desk>,
    mut bench: ResMut<Bench>,
    adapter: Res<RenderAdapterInfo>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(report) = desk.session.take_result().and_then(|samples| Report::from_samples(&samples)) else {
        return;
    };
    let report = Report {
        build: env!("CARGO_PKG_VERSION").into(),
        machine: machine(&adapter),
        quality: desk.quality_name().into(),
        size: desk.options.inside.unwrap_or(report.size),
        window: [window.physical_width(), window.physical_height()],
        passes: bench.passes.list(),
        peak_memory: *bench.memory.lock().unwrap_or_else(PoisonError::into_inner),
        ..report
    };
    let saved = save(&report, desk.options.out.as_deref());
    println!("{}", report.text());
    match &saved {
        Ok(path) => info!("saved {}", path.display()),
        Err(problem) => error!("{problem}"),
    }
    if desk.options.benchmark {
        exit.write(AppExit::Success);
    }
    bench.outcome = Some(Outcome { report, saved });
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
        std::fs::write(&text, report.text())?;
        std::fs::write(folder.join("benchmark.json"), report.json())
    };
    write().map(|()| text).map_err(|e| format!("The result could not be saved in {}: {e}", folder.display()))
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
    use super::amount;

    #[test]
    fn reads_amounts_of_memory() {
        assert_eq!(amount("  1024K"), Some(1 << 20));
        assert_eq!(amount("812M+"), Some(812 << 20));
        assert_eq!(amount("17B"), Some(17));
        assert_eq!(amount("nothing"), None);
    }
}
