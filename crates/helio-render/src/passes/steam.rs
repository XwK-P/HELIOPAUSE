//! The cloud of steam: a simulation of moving air on a stretched 3D grid.
//!
//! Each step carries the flow along itself, pushes it (exhaust, heat, wind), and removes what would
//! pile air up. One texture holds the velocity and the share of steam; cold vapor is negative steam.

use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use helio_seen::Seen;
use helio_shape::{EngineShape, StandLayout};
use wgpu::*;

use super::steam_grid::{SteamGrid, SteamUniform, cell_count};
use crate::gpu::{Bind, Gpu};
use crate::profile::{Profiler, Work};

const GRID: TextureFormat = TextureFormat::Rgba16Float;
const MAX_STEP: f32 = 1.0 / 20.0;
/// The tip of a jet that starts into still air is at 3 (push / density of air)^(1/4) time^(1/2) (Hill and Ouellette
/// 1999). This is how fast the square of that grows at rated thrust, m²/s.
const TIP: f32 = 2300.0;
/// How long one layer of fine detail lives. Two layers, half a life apart, are blended.
const LAYER_LIFE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteamQuality {
    pub cells: [u32; 3],
    /// Cells of the noise tile along one side.
    pub noise: u32,
    /// Sweeps of the scattered light per frame.
    pub light_sweeps: u32,
    /// Pixels of the picture per view ray, along one side.
    pub march_scale: u32,
    /// Follow every view ray in every picture. Otherwise one in four is followed once the fire has burned for a moment.
    pub every_ray: bool,
    pub march_steps: u32,
    /// The cloud waits until this much time has passed before it takes another step, s. It would thin out in steps much
    /// shorter than 1/125 s. A picture between two steps shows it carried on by its own flow.
    pub least_step: f32,
}

impl SteamQuality {
    pub const MINIMUM: SteamQuality =
        SteamQuality { cells: [144, 72, 88], noise: 128, light_sweeps: 5, march_scale: 2, every_ray: false, march_steps: 96, least_step: 1.0 / 40.0 };
    pub const RECOMMENDED: SteamQuality =
        SteamQuality { cells: [192, 96, 112], noise: 128, light_sweeps: 6, march_scale: 2, every_ray: false, march_steps: 128, least_step: 1.0 / 40.0 };
    pub const HIGH: SteamQuality = SteamQuality { march_scale: 1, every_ray: true, least_step: 1.0 / 125.0, ..SteamQuality::RECOMMENDED };
    pub const CHECK: SteamQuality =
        SteamQuality { cells: [96, 48, 56], noise: 64, light_sweeps: 8, march_scale: 2, every_ray: false, march_steps: 96, least_step: 1.0 / 40.0 };
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Level {
    size: [u32; 3],
    base: u32,
    coarse_size: [u32; 3],
    coarse_base: u32,
    axes: u32,
    coarse_axes: u32,
    pad: [u32; 2],
}

/// One compute pipeline with the group of images it works on.
struct Task {
    pipeline: ComputePipeline,
    group: BindGroup,
    size: [u32; 3],
}

struct Solver {
    relax_red: ComputePipeline,
    relax_black: ComputePipeline,
    restrict_error: ComputePipeline,
    add_correction: ComputePipeline,
    shared: BindGroup,
    levels: Vec<([u32; 3], BindGroup)>,
}

/// The images that the light and the picture read.
pub struct SteamFields {
    pub uniform: Buffer,
    pub axes: Buffer,
    pub flow: TextureView,
    pub cover: TextureView,
    /// Which way the cloud lies from each place near its surface.
    pub inward: TextureView,
    pub drift: [TextureView; 2],
    pub billows: TextureView,
    /// Pressure times the time step, and the divergence it takes away. Every level of the grid, finest first.
    pub pressure: Buffer,
    pub source: Buffer,
}

impl SteamFields {
    fn new(gpu: &Gpu, grid: &SteamGrid, state: &SteamUniform, quality: SteamQuality) -> SteamFields {
        let half = quality.cells.map(|c| c / 2);
        let quarter = quality.cells.map(|c| c / 4);
        let image = |label, size| gpu.grid(label, size, GRID);
        let total: u32 = grid.levels().iter().map(|l| cell_count(*l)).sum();
        let numbers = |label| {
            gpu.device.create_buffer(&BufferDescriptor {
                label: Some(label),
                size: u64::from(total) * 4,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            })
        };
        SteamFields {
            uniform: gpu.uniform("steam", state),
            axes: gpu.buffer_with("steam axes", bytemuck::cast_slice(&grid.axes()), BufferUsages::STORAGE),
            flow: image("steam flow", quality.cells),
            cover: image("steam cover", quarter),
            inward: image("steam inward", quarter),
            drift: [image("steam drift a", half), image("steam drift b", half)],
            billows: super::steam_noise::billows(gpu, quality.noise),
            pressure: numbers("steam pressure"),
            source: numbers("steam source"),
        }
    }
}

pub struct Steam {
    pub quality: SteamQuality,
    pub state: SteamUniform,
    /// Time that has passed since its last step, s.
    owed: f32,
    /// Whether the cloud has taken a step for this picture, and for the last one.
    pub stepped: [bool; 2],
    pub fields: SteamFields,
    shared: BindGroup,
    advect: Task,
    push: Task,
    measure: Task,
    solver: Solver,
    project: Task,
    carry: Task,
    thickest: Task,
    widen: Task,
    carried: [TextureView; 2],
    layer_count: [u32; 2],
}

impl Steam {
    pub fn new(gpu: &Gpu, layout: &StandLayout, engine: &EngineShape, quality: SteamQuality) -> Steam {
        let grid = SteamGrid::new(quality.cells, layout);
        let state = grid.uniform(layout, engine);
        let half = quality.cells.map(|c| c / 2);
        let quarter = quality.cells.map(|c| c / 4);
        let image = |label, size| gpu.grid(label, size, GRID);
        let fields = SteamFields::new(gpu, &grid, &state, quality);
        let clamp = linear_clamp(gpu);
        let gates = gpu.buffer_with("steam gates", bytemuck::cast_slice(&super::steam_solid::gates(&grid, layout)), BufferUsages::STORAGE);
        let shared_binds = [Bind::Uniform(&fields.uniform), Bind::Sampler(&clamp), Bind::Storage(&fields.axes), Bind::Storage(&gates)];
        let shared_layout = gpu.layout("steam", ShaderStages::COMPUTE, &shared_binds);
        let shared = gpu.bind("steam", &shared_layout, &shared_binds);

        let (ahead, next, spin) = (image("steam ahead", quality.cells), image("steam next", quality.cells), image("steam spin", quality.cells));
        let rough = image("steam rough cover", quarter);
        let carried = [image("steam carried a", half), image("steam carried b", half)];

        let sim = gpu.shader("steam_sim");
        let moving = gpu.shader("steam_carry");
        let d3 = TextureViewDimension::D3;
        let read = |v| Bind::Tex(v, d3);
        let write = |v| Bind::StorageTex(v, GRID, d3);
        let task = |module: &ShaderModule, entry: &str, size, binds: &[Option<Bind>]| {
            let (layout, group) = gpu.bind_some(entry, ShaderStages::COMPUTE, binds);
            Task { pipeline: gpu.compute(module, entry, &[&shared_layout, &layout]), group, size }
        };
        Steam {
            advect: task(&sim, "advect", quality.cells, &[Some(read(&fields.flow)), None, None, None, Some(write(&ahead))]),
            push: task(&sim, "push", quality.cells, &[Some(read(&fields.flow)), Some(read(&ahead)), Some(read(&spin)), None, Some(write(&next))]),
            measure: task(&sim, "measure", quality.cells, &[Some(read(&next)), None, None, None, Some(write(&spin)), Some(Bind::StorageRw(&fields.source))]),
            project: task(&sim, "project", quality.cells, &[Some(read(&next)), None, None, Some(Bind::Storage(&fields.pressure)), Some(write(&fields.flow))]),
            carry: task(
                &moving,
                "carry",
                half,
                &[Some(read(&fields.flow)), Some(read(&fields.drift[0])), Some(read(&fields.drift[1])), Some(write(&carried[0])), Some(write(&carried[1]))],
            ),
            thickest: task(&moving, "thickest", quarter, &[Some(read(&fields.flow)), None, None, Some(write(&rough))]),
            widen: task(&moving, "widen", quarter, &[None, None, None, Some(write(&fields.cover)), Some(write(&fields.inward)), Some(read(&rough))]),
            solver: Solver::new(gpu, &grid, &fields, &gates),
            quality,
            state,
            owed: 0.0,
            stepped: [true; 2],
            fields,
            shared,
            carried,
            layer_count: [0, 0],
        }
    }

    /// Moves the cloud on by `dt` seconds, at most a twentieth of a second. It waits until there is enough for a step.
    pub fn advance(&mut self, gpu: &Gpu, seen: &Seen, dt: f32, clock: Option<&mut Profiler>) {
        self.owed += dt.max(0.0);
        self.stepped = [self.owed >= self.quality.least_step, self.stepped[0]];
        (self.state.since, self.state.passed) = (if self.stepped[0] { 0.0 } else { self.owed }, dt.clamp(0.0, MAX_STEP));
        if !self.stepped[0] {
            gpu.queue.write_buffer(&self.fields.uniform, 0, bytemuck::bytes_of(&self.state));
            return;
        }
        let dt = std::mem::take(&mut self.owed).min(MAX_STEP);
        self.observe(seen, dt);
        gpu.queue.write_buffer(&self.fields.uniform, 0, bytemuck::bytes_of(&self.state));
        let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("steam") });
        self.record(&mut Work::new(&mut encoder, clock));
        gpu.queue.submit([encoder.finish()]);
        self.state.tick += 1.0;
    }

    fn observe(&mut self, seen: &Seen, dt: f32) {
        let s = &mut self.state;
        let engine = seen.engines.first().copied().unwrap_or_default();
        s.time += dt;
        s.dt = dt;
        s.level = crate::jet_strength(&engine).clamp(0.0, 1.5) as f32;
        s.reach = if s.level > 0.001 { (s.reach * s.reach + TIP * s.level.sqrt() * dt).sqrt() } else { 0.0 };
        s.deluge = (seen.stand.deluge_flow / 200.0) as f32;
        s.vent = (seen.stand.tank_vent / 0.05).clamp(0.0, 1.0) as f32;
        s.chill = (engine.chill_flow / 1.0).clamp(0.0, 1.0) as f32;
        s.turbine.w = engine.turbine_exhaust as f32;
        s.wind = Vec3::new(seen.air.wind[0] as f32, 0.0, seen.air.wind[1] as f32);
        for layer in 0..2 {
            let at = s.time / LAYER_LIFE + 0.5 * layer as f32;
            let count = at.floor() as u32;
            if count != self.layer_count[layer] || s.tick < 0.5 {
                self.layer_count[layer] = count;
                s.layer_age[layer] = 0.0;
                // Every new layer shows another part of the tile.
                let n = count as f32 * 2.0 + layer as f32;
                s.layer_shift[layer] = Vec4::new(n * 5.17, n * 3.31, n * 7.73, 0.0) % 13.0;
            }
            s.layer_age[layer] += dt;
            s.layer_weight[layer] = 1.0 - (2.0 * at.fract() - 1.0).abs();
        }
    }

    fn record(&self, work: &mut Work) {
        {
            let mut pass = work.compute("steam");
            self.run(&mut pass, &self.advect);
            self.run(&mut pass, &self.push);
            self.run(&mut pass, &self.measure);
            self.solver.run(&mut pass);
            self.run(&mut pass, &self.project);
            self.run(&mut pass, &self.carry);
            self.run(&mut pass, &self.thickest);
            self.run(&mut pass, &self.widen);
        }
        for (from, to) in self.carried.iter().zip(&self.fields.drift) {
            let (from, to) = (from.texture(), to.texture());
            work.encoder.copy_texture_to_texture(from.as_image_copy(), to.as_image_copy(), from.size());
        }
    }

    fn run(&self, pass: &mut ComputePass, task: &Task) {
        pass.set_bind_group(0, &self.shared, &[]);
        dispatch(pass, &task.pipeline, &[(1, &task.group)], task.size);
    }
}

impl Solver {
    fn new(gpu: &Gpu, grid: &SteamGrid, fields: &SteamFields, gates: &Buffer) -> Solver {
        let module = gpu.shader("steam_solve");
        let binds = [
            Bind::Uniform(&fields.uniform),
            Bind::Storage(&fields.axes),
            Bind::StorageRw(&fields.pressure),
            Bind::StorageRw(&fields.source),
            Bind::Storage(gates),
        ];
        let shared_layout = gpu.layout("steam solver", ShaderStages::COMPUTE, &binds);
        let levels = level_table(&grid.levels());
        let buffers: Vec<_> = levels.iter().map(|l| gpu.uniform("steam level", l)).collect();
        let level_layout = gpu.layout("steam level", ShaderStages::COMPUTE, &[Bind::Uniform(&buffers[0])]);
        let pipeline = |entry| gpu.compute(&module, entry, &[&shared_layout, &level_layout]);
        Solver {
            relax_red: pipeline("relax_red"),
            relax_black: pipeline("relax_black"),
            restrict_error: pipeline("restrict_error"),
            add_correction: pipeline("add_correction"),
            shared: gpu.bind("steam solver", &shared_layout, &binds),
            levels: levels.iter().zip(&buffers).map(|(l, b)| (l.size, gpu.bind("steam level", &level_layout, &[Bind::Uniform(b)]))).collect(),
        }
    }

    /// Down to the coarsest level and back up, smoothing on the way.
    fn run(&self, pass: &mut ComputePass) {
        pass.set_bind_group(0, &self.shared, &[]);
        let last = self.levels.len() - 1;
        for (depth, (_, group)) in self.levels.iter().enumerate().take(last) {
            self.smooth(pass, depth, if depth == 0 { 1 } else { 2 });
            dispatch(pass, &self.restrict_error, &[(1, group)], self.levels[depth + 1].0);
        }
        self.smooth(pass, last, 12);
        for (depth, (size, group)) in self.levels.iter().enumerate().take(last).rev() {
            dispatch(pass, &self.add_correction, &[(1, group)], *size);
            self.smooth(pass, depth, 2);
        }
    }

    fn smooth(&self, pass: &mut ComputePass, depth: usize, sweeps: u32) {
        let (size, group) = &self.levels[depth];
        let half = [size[0].div_ceil(2), size[1], size[2]];
        for _ in 0..sweeps {
            dispatch(pass, &self.relax_red, &[(1, group)], half);
            dispatch(pass, &self.relax_black, &[(1, group)], half);
        }
    }
}

fn level_table(sizes: &[[u32; 3]]) -> Vec<Level> {
    let (mut base, mut axes) = (0, 0);
    let starts: Vec<_> = sizes
        .iter()
        .map(|s| {
            let at = (base, axes);
            base += cell_count(*s);
            axes += s.iter().sum::<u32>();
            at
        })
        .collect();
    (0..sizes.len())
        .map(|i| {
            let next = (i + 1).min(sizes.len() - 1);
            Level {
                size: sizes[i],
                base: starts[i].0,
                coarse_size: sizes[next],
                coarse_base: starts[next].0,
                axes: starts[i].1,
                coarse_axes: starts[next].1,
                pad: [0; 2],
            }
        })
        .collect()
}

/// Runs a pipeline whose workgroups are 4 cells on a side over a whole grid.
pub fn dispatch(pass: &mut ComputePass, pipeline: &ComputePipeline, groups: &[(u32, &BindGroup)], size: [u32; 3]) {
    pass.set_pipeline(pipeline);
    for (slot, group) in groups {
        pass.set_bind_group(*slot, *group, &[]);
    }
    let [x, y, z] = size.map(|c| c.div_ceil(4));
    pass.dispatch_workgroups(x, y, z);
}

fn linear_clamp(gpu: &Gpu) -> Sampler {
    gpu.device.create_sampler(&SamplerDescriptor { label: Some("steam"), mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() })
}
