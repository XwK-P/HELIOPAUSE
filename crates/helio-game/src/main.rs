//! HELIOPAUSE: one rocket engine on a night test stand.
//!
//! Bevy gives the window, input and interface. Our own renderer draws the picture
//! (`picture`), and `helio-session` runs the test and the camera.

mod benchmark;
mod desk;
mod input;
mod interface;
mod options;
mod picture;
mod recording;
mod sound;
mod timing;

use bevy::prelude::*;
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
use bevy::window::{MonitorSelection, PresentMode, WindowMode, WindowResizeConstraints, WindowResolution};

use options::Options;

fn main() -> AppExit {
    let options = match Options::parse(std::env::args().skip(1)) {
        Ok(options) if options.help => {
            print!("{}", options::HELP);
            return AppExit::Success;
        }
        Ok(options) => options,
        Err(problem) => {
            eprintln!("{problem}\n\n{}", options::HELP);
            return AppExit::error();
        }
    };
    if let Some(Err(problem)) = options.recorded().map(recording::check) {
        eprintln!("{problem}");
        return AppExit::error();
    }
    let mut app = App::new();
    // Drawing on the thread that reads input takes a frame of delay out, and there is little for a
    // second thread to do.
    app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window(&options)), ..default() }).disable::<PipelinedRenderingPlugin>());
    app.insert_resource(ClearColor(Color::BLACK));
    app.add_plugins((
        timing::TimingPlugin,
        picture::PicturePlugin,
        desk::DeskPlugin { options },
        benchmark::BenchmarkPlugin,
        interface::InterfacePlugin,
        sound::SoundPlugin,
        recording::RecordingPlugin,
    ));
    app.run()
}

/// Smaller than this, the instruments would lie over each other.
const SMALLEST: [u32; 2] = [1152, 620];

fn window(options: &Options) -> Window {
    let mut window = Window { title: "HELIOPAUSE".into(), present_mode: PresentMode::AutoVsync, ..default() };
    match options.window {
        Some([w, h]) => window.resolution = WindowResolution::new(w, h),
        None => window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current),
    }
    // Checks without a graphics card ask for less.
    if options.window.is_none_or(|[w, h]| w >= SMALLEST[0] && h >= SMALLEST[1]) {
        let [min_width, min_height] = SMALLEST.map(|v| v as f32);
        window.resize_constraints = WindowResizeConstraints { min_width, min_height, ..default() };
    }
    window
}
