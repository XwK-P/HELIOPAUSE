//! The order in which one picture is drawn, and the images it is drawn into.

use wgpu::*;

use crate::gpu::{Gpu, HDR};
use crate::passes::bounce::Bounce;
use crate::passes::gbuffer::{GbufferImages, GbufferPass};
use crate::passes::glare::{GlareImages, GlarePass};
use crate::passes::lighting::LightingPass;
use crate::passes::meter::MeterPass;
use crate::passes::output::OutputPass;
use crate::passes::plume::PlumePass;
use crate::passes::shadows::Shadows;
use crate::passes::taa::{TaaImages, TaaPass};
use crate::passes::mirror::Mirror;
use crate::scene::Scene;
use crate::{Quality, Site};

pub struct Passes {
    pub bounce: Bounce,
    shadows: Shadows,
    gbuffer: GbufferPass,
    lighting: LightingPass,
    pub plume: PlumePass,
    taa: TaaPass,
    glare: GlarePass,
    pub meter: MeterPass,
    output: OutputPass,
}

impl Passes {
    pub fn new(gpu: &Gpu, frame: &BindGroupLayout, scene: &Scene, site: &Site, quality: Quality, format: TextureFormat) -> Passes {
        let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("load") });
        let shadows = Shadows::new(gpu, &mut encoder, scene, quality.shadow_resolution);
        gpu.queue.submit([encoder.finish()]);
        let any = GbufferImages::new(gpu, [1, 1]);
        let bounce = Bounce::new(gpu, scene);
        Passes {
            gbuffer: GbufferPass::new(gpu, frame),
            lighting: LightingPass::new(gpu, frame, &any, &shadows, &bounce),
            plume: PlumePass::new(gpu, frame, &site.rated, site.layout.nozzle_exit[1] - site.layout.impact[1]),
            taa: TaaPass::new(gpu, frame),
            glare: GlarePass::new(gpu, frame),
            meter: MeterPass::new(gpu, frame),
            output: OutputPass::new(gpu, frame, format),
            shadows,
            bounce,
        }
    }
}

/// Images whose size follows the window, and the bind groups that name them.
pub struct View {
    pub size: [u32; 2],
    images: GbufferImages,
    lit: TextureView,
    lighting: BindGroup,
    plume: BindGroup,
    mirror: Mirror,
    taa: TaaImages,
    glare: GlareImages,
    meter: BindGroup,
    output: [BindGroup; 2],
}

impl View {
    pub fn new(gpu: &Gpu, passes: &Passes, size: [u32; 2]) -> View {
        let images = GbufferImages::new(gpu, size);
        let lit = gpu.target("lit", size, HDR);
        let mirror = Mirror::new(gpu, &passes.lighting, &passes.plume, &passes.shadows, &passes.bounce, size.map(|s| s.div_ceil(2)));
        let taa = passes.taa.images(gpu, size, &lit, &images.depth);
        let glare = passes.glare.images(gpu, size, &taa.results);
        View {
            size,
            lighting: passes.lighting.group(gpu, &images, &passes.shadows, &passes.bounce, &mirror.lit),
            plume: passes.plume.group(gpu, &images),
            meter: passes.meter.group(gpu, &lit),
            output: passes.output.groups(gpu, &taa.results, glare.veil(), &images.depth),
            mirror,
            taa,
            glare,
            images,
            lit,
        }
    }

    /// `turn` alternates between 0 and 1 from frame to frame.
    /// `mirrored` is the same frame seen from below the wet ground.
    pub fn draw(&self, encoder: &mut CommandEncoder, p: &mut Passes, frame: &BindGroup, mirrored: &BindGroup, scene: &Scene, turn: usize, target: &TextureView) {
        self.mirror.draw(encoder, mirrored, &p.gbuffer, &p.lighting, &p.plume, scene);
        p.gbuffer.run(encoder, frame, scene, &self.images);
        p.lighting.run(encoder, frame, &self.lighting, &self.lit);
        p.plume.run(encoder, frame, &self.plume, &self.lit);
        p.meter.run(encoder, frame, &self.meter, self.size);
        p.taa.run(encoder, frame, &self.taa, turn);
        p.glare.run(encoder, frame, &self.glare, turn);
        p.output.run(encoder, frame, &self.output[turn], target);
    }
}
