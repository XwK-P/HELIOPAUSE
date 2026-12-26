//! Where the finished picture goes: into a window, or only into memory. The second works while the computer's
//! screen is locked or nobody is connected to it, when the system shows no window and gives nothing to draw to.

use std::time::Duration;

use bevy::app::{PluginGroupBuilder, ScheduleRunnerPlugin};
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::window::{MonitorSelection, PresentMode, WindowMode, WindowResizeConstraints, WindowResolution};
use bevy::winit::WinitPlugin;
use wgpu::{PollType, SubmissionIndex};

use crate::options::Options;
use crate::timing;

/// Smaller than this, the instruments would lie over each other.
const SMALLEST: [u32; 2] = [1152, 620];
/// A usual screen's: what is drawn without a window, and how often while someone could have watched.
const FULL: [u32; 2] = [1920, 1080];
const FRAME: Duration = Duration::from_nanos(16_666_667);

/// What the camera draws onto and recordings are made of.
#[derive(Resource, Clone)]
pub struct Canvas(pub RenderTarget);

/// Bevy's own plugins, with or without the system's windows.
pub fn plugins(options: &Options) -> PluginGroupBuilder {
    let plugins = DefaultPlugins.set(WindowPlugin { primary_window: Some(window(options)), ..default() });
    if options.no_window { plugins.disable::<WinitPlugin>() } else { plugins }
}

pub struct CanvasPlugin {
    pub options: Options,
}

impl Plugin for CanvasPlugin {
    fn build(&self, app: &mut App) {
        if !self.options.no_window {
            app.insert_resource(Canvas(RenderTarget::default()));
            return;
        }
        let [w, h] = self.options.window.unwrap_or(FULL);
        let image = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
        let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
        app.insert_resource(Canvas(RenderTarget::Image(image.into())));
        let live = !self.options.benchmark && self.options.save_frames.is_none();
        app.add_plugins(ScheduleRunnerPlugin::run_loop(if live { FRAME } else { Duration::ZERO }));
        let wait = wait_for_card.in_set(RenderSystems::PrepareViews).after(timing::begin_wait).before(timing::end_wait);
        app.sub_app_mut(RenderApp).add_systems(Render, wait);
    }
}

/// Without a window nothing holds the processor back, and it would hand over pictures faster than the graphics card
/// draws them. So it waits for the picture before the last, as it would for a screen.
fn wait_for_card(device: Res<RenderDevice>, queue: Res<RenderQueue>, mut last: Local<Option<SubmissionIndex>>) {
    if let Some(earlier) = last.replace(queue.submit([])) {
        // An error here means that the card is gone, and the next draw says so.
        let _ = device.poll(PollType::Wait { submission_index: Some(earlier), timeout: None });
    }
}

fn window(options: &Options) -> Window {
    let mut window = Window { title: "HELIOPAUSE".into(), present_mode: PresentMode::AutoVsync, ..default() };
    match options.window.or(options.no_window.then_some(FULL)) {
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
