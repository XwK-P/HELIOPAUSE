//! Light inside the steam: straight from the fire and lamps, and scattered many times.

use glam::{Vec3, Vec4};
use wgpu::*;

use super::shadows::Shadows;
use super::steam::{Steam, dispatch};
use super::steam_grid::{SteamGrid, cell_count};
use crate::frame::FrameUniform;
use crate::gpu::{Bind, Gpu};
use crate::profile::Work;

const GRID: TextureFormat = TextureFormat::Rgba16Float;
/// Emitters of the free jet's upper and lower half and of the two ends of its strike. Mirrors `fire_part`.
const PARTS: [std::ops::Range<usize>; 4] = [0..4, 4..8, 8..9, 9..10];

struct Task {
    pipeline: ComputePipeline,
    group: BindGroup,
    size: [u32; 3],
}

pub struct SteamLight {
    shared: BindGroup,
    thicken: Task,
    shade: Task,
    shine: Task,
    settle: Task,
    scatter_red: Task,
    scatter_black: Task,
    resolve: Task,
    shrink: Vec<Task>,
    /// The step of the cloud that was thickened last, and the one whose shadows are known.
    thickened: f32,
    shaded: f32,
    /// Whether a fire burned when they were.
    burning: bool,
    /// Scattered light, times exposure.
    pub glow: TextureView,
    /// Light straight from its source, times exposure.
    pub direct: TextureView,
    /// Where all light comes from on the whole; its length tells how one-sided the light is.
    pub toward: TextureView,
    /// Group 2 of every pass that includes `steam_read`.
    pub read_layout: BindGroupLayout,
    pub read: BindGroup,
}

impl SteamLight {
    pub fn new(gpu: &Gpu, frame_layout: &BindGroupLayout, shadows: &Shadows, steam: &Steam) -> SteamLight {
        let d3 = TextureViewDimension::D3;
        let size = steam.quality.cells.map(|c| c / 2);
        let image = |label| gpu.grid(label, size, GRID);
        let [body, shade, direct, straight, toward, glow] =
            ["steam body", "steam shade", "steam direct", "steam straight", "steam toward", "steam glow"].map(image);
        let mips = size.iter().min().unwrap().ilog2().clamp(1, 5);
        let veil = gpu.texture("steam veil", size, TextureDimension::D3, GRID, TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING, mips);
        let veil_mip = |mip| veil.create_view(&TextureViewDescriptor { base_mip_level: mip, mip_level_count: Some(1), ..Default::default() });
        let spread = gpu.device.create_buffer(&BufferDescriptor {
            label: Some("steam scattered light"),
            size: u64::from(cell_count(size)) * 16,
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        let f = &steam.fields;
        let axes = gpu.buffer_with("steam light axes", bytemuck::cast_slice(&SteamGrid { cells: size, ..steam.grid }.axes()), BufferUsages::STORAGE);
        let binds = [
            Bind::Uniform(&f.uniform),
            Bind::Storage(&axes),
            Bind::Tex(&f.flow, d3),
            Bind::Tex(&f.cover, d3),
            Bind::Depth(&shadows.maps, TextureViewDimension::D2Array),
            Bind::SamplerCompare(&shadows.sampler),
            Bind::StorageRw(&spread),
        ];
        let shared_layout = gpu.layout("steam light", ShaderStages::COMPUTE, &binds);
        let shared = gpu.bind("steam light", &shared_layout, &binds);
        let module = gpu.shader("steam_light");
        let read = |v| Some(Bind::Tex(v, d3));
        let write = |v| Some(Bind::StorageTex(v, GRID, d3));
        let task = |entry: &str, size, binds: &[Option<Bind>]| {
            let (layout, group) = gpu.bind_some(entry, ShaderStages::COMPUTE, binds);
            Task { pipeline: gpu.compute(&module, entry, &[frame_layout, &shared_layout, &layout]), group, size }
        };
        let half = [size[0].div_ceil(2), size[1], size[2]];
        let scatter = [None, read(&direct), None, None, None, None, None, None, read(&straight)];
        let views: Vec<_> = (0..mips).map(veil_mip).collect();
        let whole = veil.create_view(&Default::default());
        let read_binds = [Bind::Uniform(&f.uniform), Bind::Tex(&shade, d3), Bind::Tex(&whole, d3)];
        let read_layout = gpu.layout("steam read", ShaderStages::FRAGMENT | ShaderStages::COMPUTE, &read_binds);
        SteamLight {
            thicken: task("thicken", size, &[None, None, write(&body)]),
            shade: task("shade", size, &[read(&body), None, write(&shade)]),
            shine: task("shine", size, &[read(&body), None, None, write(&direct), write(&straight), None, None, None, None, None, read(&shade)]),
            settle: task("settle", size, &[read(&body)]),
            scatter_red: task("scatter_red", half, &scatter),
            scatter_black: task("scatter_black", half, &scatter),
            resolve: task("resolve", size, &[None, read(&direct), write(&glow), write(&views[0]), write(&toward), None, None, None, read(&straight)]),
            shrink: (1..mips as usize).map(|m| task("gather", size.map(|c| (c >> m).max(1)), &[read(&views[m - 1]), None, write(&views[m])])).collect(),
            read: gpu.bind("steam read", &read_layout, &read_binds),
            read_layout,
            shared,
            thickened: -1.0,
            shaded: -1.0,
            burning: false,
            glow,
            direct,
            toward,
        }
    }

    /// Lights the cloud as it is now, before anything asks for its light: how it hides the fire after every step, and how
    /// the light spreads in it when that has to be worked out `anew`.
    pub fn run(&mut self, gpu: &Gpu, work: &mut Work, frame: &BindGroup, steam: &mut Steam, lights: &FrameUniform, anew: bool) {
        steam.state.clusters = clusters(lights);
        gpu.queue.write_buffer(&steam.fields.uniform, 0, bytemuck::bytes_of(&steam.state));
        let mut due: Vec<&Task> = vec![];
        let before = self.thickened;
        if steam.state.tick != before {
            due.push(&self.thicken);
            self.thickened = steam.state.tick;
        }
        // The cloud's shadows change slowly. They wait for the picture after a step, which has less to do. After a cut
        // they can't wait, nor when a fire begins, which had none before.
        let burning = lights.emitter_count > 0;
        if self.shaded != before || lights.prev_exposure <= 0.0 || burning && !self.burning {
            due.push(&self.shade);
            (self.shaded, self.burning) = (before, burning);
        }
        if anew {
            due.extend([&self.shine, &self.settle]);
            due.extend((0..steam.quality.light_sweeps).flat_map(|_| [&self.scatter_red, &self.scatter_black]));
            due.push(&self.resolve);
            due.extend(&self.shrink);
        }
        if due.is_empty() {
            return;
        }
        let mut pass = work.compute("steam light");
        pass.set_bind_group(0, frame, &[]);
        pass.set_bind_group(1, &self.shared, &[]);
        for task in due {
            dispatch(&mut pass, &task.pipeline, &[(2, &task.group)], task.size);
        }
    }
}

/// Where the light of each part of the fire comes from on average, and how much there is.
fn clusters(lights: &FrameUniform) -> [Vec4; 4] {
    PARTS.map(|range| {
        let part = &lights.emitters[range];
        let bright = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
        let total: f32 = part.iter().map(|e| bright(e.intensity)).sum();
        let mean = part.iter().map(|e| e.position * (bright(e.intensity) + 1e-6)).sum::<Vec3>() / (total + 1e-6 * part.len() as f32);
        mean.extend(total)
    })
}
