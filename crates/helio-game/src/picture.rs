//! Our renderer inside Bevy's frame: it draws the whole picture, then Bevy draws the interface over it.
//!
//! Both use the one graphics device that Bevy opened. The renderer is built on its own thread, so
//! the window answers while shaders compile.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::render::extract_resource::ExtractResource;
use bevy::render::render_resource::TextureFormat;
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::ViewTarget;
use bevy::render::{ExtractSchedule, MainWorld, RenderApp};
use bevy::ui_render::ui_pass;
use helio_packets::Plume;
use helio_render::gpu::Gpu;
use helio_render::profile::Times;
use helio_render::{Camera as Eye, Quality, Renderer, Site};
use helio_seen::Seen;
use helio_shape::{EngineShape, StandLayout};

/// What the next frame must show.
#[derive(Resource, Clone)]
pub struct Shown {
    pub seen: Seen,
    pub eye: Eye,
    /// How far the scene has moved since the frame before, s.
    pub dt: f32,
    pub size: [u32; 2],
    pub quality: Quality,
    pub reduced_flash: bool,
    /// The engine's exhaust at rated pressure.
    pub rated: Plume,
    /// A new number asks for a fresh renderer, with no steam left from the last test.
    pub scene: u32,
    /// Time each group of passes on the graphics card.
    pub profile: bool,
}

/// What the renderer reports back to the interface, one frame later.
#[derive(Resource, Clone, Default)]
pub struct Drawn {
    /// The `scene` that is on screen, once its shaders are compiled.
    pub scene: Option<u32>,
    /// A renderer is being built.
    pub building: bool,
    /// Pictures drawn so far. It stands still while the window is hidden.
    pub pictures: u64,
    /// Processor time spent recording the last picture, s.
    pub record_seconds: f32,
    /// Graphics card times of an earlier frame, if they were asked for and came back.
    pub times: Option<Times>,
}

/// The steps of drawing one camera, in place of Bevy's own.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Picture;

#[derive(Resource, Default)]
struct Studio {
    renderer: Option<Renderer>,
    built_for: Option<(Quality, u32)>,
    arrived: Option<u32>,
    /// A renderer on its way from the thread that builds it.
    building: Option<Mutex<Receiver<Renderer>>>,
    drawn: Drawn,
}

pub struct PicturePlugin;

impl Plugin for PicturePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Drawn>();
        app.add_plugins(bevy::render::extract_resource::ExtractResourcePlugin::<Shown>::default());
        let render = app.sub_app_mut(RenderApp);
        render.init_resource::<Studio>().add_schedule(Schedule::new(Picture));
        render.add_systems(ExtractSchedule, report);
        render.add_systems(Picture, (draw, ui_pass, upscaling, close_profile).chain());
    }
}

impl ExtractResource<RenderApp> for Shown {
    type Source = Shown;

    fn extract_resource(source: &Shown) -> Shown {
        source.clone()
    }
}

/// Hands the last frame's report to the main world.
fn report(studio: Res<Studio>, mut main: ResMut<MainWorld>) {
    main.insert_resource(Drawn { building: studio.building.is_some(), ..studio.drawn.clone() });
}

fn draw(
    view: ViewQuery<&ViewTarget>,
    shown: Res<Shown>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut studio: ResMut<Studio>,
    mut context: RenderContext,
) {
    let target = view.into_inner();
    let gpu = Gpu { device: device.wgpu_device().clone(), queue: (**queue).clone() };
    let studio = &mut *studio;
    studio.keep_renderer(&gpu, &shown, target.main_texture_format());
    let Some(renderer) = &mut studio.renderer else {
        return;
    };
    let started = Instant::now();
    renderer.profile(shown.profile);
    renderer.reduced_flash = shown.reduced_flash;
    let times = renderer.profiler().and_then(|p| p.collect());
    renderer.resize(shown.size);
    renderer.advance(&shown.seen, shown.dt);
    // Asking for the attachment tells Bevy that the texture has been drawn to, so the interface keeps it.
    let onto = target.get_unsampled_color_attachment();
    renderer.draw(context.command_encoder(), &shown.eye, onto.view);
    let pictures = studio.drawn.pictures + 1;
    studio.drawn = Drawn { scene: studio.arrived, building: false, pictures, record_seconds: started.elapsed().as_secs_f32(), times };
}

fn close_profile(view: ViewQuery<&ViewTarget>, mut studio: ResMut<Studio>, mut context: RenderContext) {
    if let Some(p) = studio.renderer.as_mut().and_then(Renderer::profiler) {
        let encoder = context.command_encoder();
        if let Some(window) = view.into_inner().out_texture() {
            p.watch(encoder, window, "interface");
        }
        p.end(encoder);
    }
}

impl Studio {
    /// Starts building a renderer when there is none for the wanted quality, and takes it when it is done.
    fn keep_renderer(&mut self, gpu: &Gpu, shown: &Shown, format: TextureFormat) {
        if let Some(building) = &mut self.building {
            match building.get_mut().expect("only this system uses the lock").try_recv() {
                Ok(renderer) => self.renderer = Some(renderer),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => panic!("the renderer could not be built; the reason is above"),
            }
            self.building = None;
            self.arrived = self.built_for.map(|(_, scene)| scene);
        }
        let wanted = Some((shown.quality, shown.scene));
        if self.built_for != wanted {
            let (send, receive) = channel();
            let (gpu, size, quality) = (gpu.clone(), shown.size, shown.quality);
            let site = Site { layout: StandLayout::default(), engine: EngineShape::default(), rated: shown.rated };
            std::thread::spawn(move || {
                let started = Instant::now();
                let renderer = Renderer::new(gpu, size, format, site, quality);
                info!("renderer ready in {:.1} s", started.elapsed().as_secs_f32());
                // The window may have closed meanwhile.
                let _ = send.send(renderer);
            });
            self.building = Some(Mutex::new(receive));
            self.built_for = wanted;
        }
    }
}
