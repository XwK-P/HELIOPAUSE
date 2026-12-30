//! The order in which one picture is drawn, and the images it is drawn into.

use wgpu::*;

use crate::frame::FrameUniform;
use crate::gpu::{Gpu, HDR};
use crate::passes::bounce::Bounce;
use crate::passes::gbuffer::{GbufferImages, GbufferPass};
use crate::passes::glare::{GlareImages, GlarePass};
use crate::passes::lighting::LightingPass;
use crate::passes::meter::MeterPass;
use crate::passes::output::OutputPass;
use crate::passes::plume::PlumePass;
use crate::passes::reduced_flash::{FlashImages, ReducedFlash};
use crate::passes::shadows::Shadows;
use crate::passes::steam::Steam;
use crate::passes::steam_light::SteamLight;
use crate::passes::steam_march::{SteamImages, SteamMarch};
use crate::passes::taa::{TaaImages, TaaPass};
use crate::profile::{Profiler, Work, color};
use crate::scene::Scene;
use crate::{Anew, Quality, Site};

pub struct Passes {
    pub bounce: Bounce,
    shadows: Shadows,
    gbuffer: GbufferPass,
    lighting: LightingPass,
    pub plume: PlumePass,
    pub steam: Steam,
    steam_light: SteamLight,
    steam_march: SteamMarch,
    taa: TaaPass,
    glare: GlarePass,
    pub meter: MeterPass,
    pub reduced_flash: ReducedFlash,
    output: OutputPass,
    pub profiler: Option<Profiler>,
}

impl Passes {
    pub fn new(gpu: &Gpu, frame: &BindGroupLayout, scene: &Scene, site: &Site, quality: Quality, format: TextureFormat) -> Passes {
        let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("load") });
        let shadows = Shadows::new(gpu, &mut encoder, scene, quality.shadow_resolution);
        gpu.queue.submit([encoder.finish()]);
        let any = GbufferImages::new(gpu, [1, 1]);
        let bounce = Bounce::new(gpu, scene);
        let steam = Steam::new(gpu, &site.layout, &site.engine, quality.steam);
        let steam_light = SteamLight::new(gpu, frame, &shadows, &steam);
        let steam_march = SteamMarch::new(gpu, frame, &any, &shadows, &steam, &steam_light);
        Passes {
            gbuffer: GbufferPass::new(gpu, frame),
            lighting: LightingPass::new(gpu, frame, &any, &shadows, &bounce, &steam_light.read_layout),
            plume: PlumePass::new(gpu, frame, &steam_march.around_layout, &site.rated, site.layout.nozzle_exit[1] - site.layout.impact[1]),
            steam_march,
            taa: TaaPass::new(gpu, frame),
            glare: GlarePass::new(gpu, frame),
            meter: MeterPass::new(gpu, frame),
            reduced_flash: ReducedFlash::new(gpu, frame),
            output: OutputPass::new(gpu, frame, format),
            shadows,
            bounce,
            steam,
            steam_light,
            profiler: None,
        }
    }

    /// Draws everything that gives light or stands in its way, as seen by `frame`.
    fn paint(&self, work: &mut Work, frame: &BindGroup, scene: &Scene, on: &Canvas, now: &FrameUniform) {
        let steam = on.steam.of(now);
        self.gbuffer.run(work, frame, scene, on.mirrored, &on.images);
        work.mark("solids");
        self.steam_march.run(work, frame, steam, &self.steam_light);
        work.mark("steam");
        if crate::attempt("MERGE", 1.0) == 0.0 {
            self.lighting.run(&mut work.render("lighting", &[Some(color(&on.lit, LoadOp::Clear(Color::TRANSPARENT)))], None), frame, &on.lighting, &self.steam_light.read);
            work.mark("surfaces");
            self.plume.run(&mut work.render("fire and steam", &[Some(color(&on.lit, LoadOp::Load))], None), frame, &on.plume, steam);
            work.mark("jet");
            return;
        }
        // In one pass, or the whole picture would go out to memory and come back in between.
        let mut pass = work.render("light", &[Some(color(&on.lit, LoadOp::Clear(Color::TRANSPARENT)))], None);
        self.lighting.run(&mut pass, frame, &on.lighting, &self.steam_light.read);
        self.plume.run(&mut pass, frame, &on.plume, steam);
        drop(pass);
        work.mark("jet");
    }
}

/// The images one view of the scene is painted into, and the bind groups that name them.
struct Canvas {
    /// Whether the view is that of the camera below the ground.
    mirrored: bool,
    images: GbufferImages,
    lit: TextureView,
    lighting: BindGroup,
    plume: BindGroup,
    steam: SteamImages,
}

impl Canvas {
    /// `mirror` is what wet ground reflects, and `scale` the pixels per view ray through the steam, along one side.
    fn new(gpu: &Gpu, p: &Passes, size: [u32; 2], mirror: Option<&TextureView>, scale: u32) -> Canvas {
        let images = GbufferImages::new(gpu, size);
        // A mirror shows no mirror.
        let nothing = gpu.target("no reflection", [1, 1], HDR);
        Canvas {
            mirrored: mirror.is_none(),
            lit: gpu.target("lit", size, HDR),
            lighting: p.lighting.group(gpu, &images, &p.shadows, &p.bounce, mirror.unwrap_or(&nothing)),
            plume: p.plume.group(gpu, &images),
            steam: p.steam_march.images(gpu, scale, &images, &p.shadows, &p.steam, &p.steam_light),
            images,
        }
    }
}

/// The images the last picture left behind, for checks. Stored light times `candela` is cd/m².
pub struct Inside<'a> {
    /// The newest frame by itself.
    pub lit: &'a TextureView,
    /// The average of the last frames, which the glare is made of.
    pub averaged: &'a TextureView,
    /// Its glare.
    pub veil: &'a TextureView,
    pub depth: &'a TextureView,
    pub candela: f32,
}

/// Everything whose size follows the window.
pub struct View {
    pub size: [u32; 2],
    canvas: Canvas,
    /// The scene as wet ground reflects it: drawn once more from below the ground, at half size.
    mirror: Canvas,
    taa: TaaImages,
    glare: GlareImages,
    flash: FlashImages,
    meter: BindGroup,
    output: [BindGroup; 2],
}

impl View {
    pub fn new(gpu: &Gpu, passes: &Passes, size: [u32; 2]) -> View {
        let scale = passes.steam.quality.march_scale;
        // The film of water is never flat, so nobody can tell how finely the cloud in it was drawn.
        let mirror = Canvas::new(gpu, passes, size.map(|s| s.div_ceil(2)), None, 2 * scale);
        let canvas = Canvas::new(gpu, passes, size, Some(&mirror.lit), scale);
        let taa = passes.taa.images(gpu, size, &canvas.lit, &canvas.images.depth, canvas.steam.moved());
        let glare = passes.glare.images(gpu, size, &taa.results, &canvas.lit);
        let flash = passes.reduced_flash.images(gpu, glare.quarter(), glare.veil());
        View {
            size,
            meter: passes.meter.group(gpu, &canvas.lit),
            output: passes.output.groups(gpu, &taa.results, glare.veil(), &canvas.images.depth, &flash.allowed),
            flash,
            canvas,
            mirror,
            taa,
            glare,
        }
    }

    /// What the picture drawn with `now` left behind.
    pub fn inside(&self, now: &FrameUniform) -> Inside<'_> {
        Inside {
            lit: &self.canvas.lit,
            averaged: &self.taa.results[now.index as usize % 2],
            veil: self.glare.veil(),
            depth: &self.canvas.images.depth,
            candela: 1.0 / now.exposure,
        }
    }

    /// Where the picture drawn with `now` was moved by hot air (see `OutputPass::bend`).
    pub fn draw_bend(&self, encoder: &mut CommandEncoder, gpu: &Gpu, p: &Passes, frame: &BindGroup, now: &FrameUniform, target: &TextureView) {
        p.output.bend(gpu, &mut Work::new(encoder, None), frame, &self.output[now.index as usize % 2], target);
    }

    /// `frames` are the camera's own frame and the same frame seen from below the wet ground.
    #[expect(clippy::too_many_arguments, reason = "every part of the renderer meets here once")]
    pub fn draw(
        &self,
        encoder: &mut CommandEncoder,
        gpu: &Gpu,
        p: &mut Passes,
        [frame, mirrored]: [&BindGroup; 2],
        scene: &Scene,
        (now, anew): (&FrameUniform, Anew),
        target: &TextureView,
    ) {
        let turn = now.index as usize % 2;
        let mut clock = p.profiler.take();
        let work = &mut Work::new(encoder, clock.as_mut());
        p.steam_light.run(gpu, work, frame, &mut p.steam, now, anew.steam_light);
        work.mark("steam light");
        if anew.reflection {
            p.paint(work, mirrored, scene, &self.mirror, now);
        }
        p.paint(work, frame, scene, &self.canvas, now);
        p.meter.run(work, frame, &self.meter, self.size);
        p.taa.run(work, frame, &self.taa, now);
        work.mark("averaging");
        p.glare.run(work, frame, &self.glare, turn);
        p.reduced_flash.run(work, frame, &self.flash, turn);
        p.output.run(work, frame, &self.output[turn], target);
        work.mark("lens");
        p.profiler = clock;
    }
}
