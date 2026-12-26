//! HELIOPAUSE: one rocket engine on a night test stand.
//!
//! Bevy gives the window, input and interface. Our own renderer draws the picture
//! (`picture`), and `helio-session` runs the test and the camera.

mod benchmark;
mod canvas;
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
    app.add_plugins(canvas::plugins(&options).disable::<PipelinedRenderingPlugin>());
    app.insert_resource(ClearColor(Color::BLACK));
    app.add_plugins((
        timing::TimingPlugin,
        canvas::CanvasPlugin { options: options.clone() },
        picture::PicturePlugin,
        desk::DeskPlugin { options },
        benchmark::BenchmarkPlugin,
        interface::InterfacePlugin,
        sound::SoundPlugin,
        recording::RecordingPlugin,
    ));
    app.run()
}
