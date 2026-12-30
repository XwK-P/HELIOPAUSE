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
/// The cloud moves in steps of this length, s, at any rate of pictures, so that it looks the same on every machine. A
/// picture between two steps shows it carried on by its own flow. Tuned by judgment.
const STEP: f32 = 1.0 / 30.0;
/// The parts of a step's work, and the share of its time after which each is due. At 60 pictures a second the first falls
/// on one picture and the others on the next, and at 90 every picture has one.
const WORK: [(Part, f32); 3] = [(Part::Push, 0.3), (Part::Solve, 0.65), (Part::Finish, 1.0)];
/// A picture stands for at most this much time, s. On a slower machine the cloud falls behind.
const LONGEST_PICTURE: f32 = 1.0 / 20.0;
/// The tip of a jet that starts into still air is at 3 (push / density of air)^(1/4) time^(1/2) (Hill and Ouellette
/// 1999). This is how fast the square of that grows at rated thrust, m²/s.
const TIP: f32 = 2300.0;
/// How long one layer of fine detail lives. Two layers, half a life apart, are blended.
const LAYER_LIFE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteamQuality {
    /// Of the grid for the light in the cloud and for all that changes slowly from place to place.
    pub cells: [u32; 3],
    /// Of the grid that the air moves in: the same one, or a finer one.
    pub flow_cells: [u32; 3],
    /// Whether billows are drawn with their finest folds, torn rims and deeper shade. `FINEST` in shaders/steam_density.wgsl.
    pub finest: bool,
    /// Cells of the noise tile along one side.
    pub noise: u32,
    /// Sweeps of the scattered light each time it is worked out.
    pub light_sweeps: u32,
    /// Pixels of the picture per view ray, along one side.
    pub march_scale: u32,
    /// Follow all of these rays in every picture. Otherwise they take turns, one in four, while the cloud changes slowly
    /// enough for the average of the last pictures to fill in the rest.
    pub every_ray: bool,
    pub march_steps: u32,
}

impl SteamQuality {
    pub const MINIMUM: SteamQuality = SteamQuality { light_sweeps: 5, march_steps: 96, ..SteamQuality::even([144, 72, 88]) };
    pub const RECOMMENDED: SteamQuality = SteamQuality::even([192, 96, 112]);
    pub const HIGH: SteamQuality = SteamQuality { march_scale: 1, every_ray: true, ..SteamQuality::RECOMMENDED };
    pub const ULTRA: SteamQuality = SteamQuality { flow_cells: [288, 144, 168], finest: true, ..SteamQuality::HIGH };
    pub const CHECK: SteamQuality = SteamQuality { noise: 64, light_sweeps: 8, march_steps: 96, ..SteamQuality::even([96, 48, 56]) };

    /// One grid for everything.
    pub const fn even(cells: [u32; 3]) -> SteamQuality {
        SteamQuality { cells, flow_cells: cells, finest: false, noise: 128, light_sweeps: 6, march_scale: 2, every_ray: false, march_steps: 128 }
    }

    /// Values for the constants of shaders/steam_density.wgsl.
    pub fn constants(&self) -> [(&'static str, f64); 1] {
        [("FINEST", f64::from(u8::from(self.finest)))]
    }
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

#[derive(Clone, Copy)]
enum Part {
    Push,
    Solve,
    Finish,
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
            flow: image("steam flow", quality.flow_cells),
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
    pub grid: SteamGrid,
    /// The cloud as the picture shows it, since its last whole step.
    pub state: SteamUniform,
    /// The step in the making, and how many parts of its work are done.
    next: SteamUniform,
    done: usize,
    next_buffer: Buffer,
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
        let grid = SteamGrid::new(quality.flow_cells, layout);
        let state = grid.uniform(quality.cells, layout, engine);
        let half = quality.cells.map(|c| c / 2);
        let quarter = quality.cells.map(|c| c / 4);
        let air = quality.flow_cells;
        let image = |label, size| gpu.grid(label, size, GRID);
        let fields = SteamFields::new(gpu, &grid, &state, quality);
        let clamp = linear_clamp(gpu);
        let gates = gpu.buffer_with("steam gates", bytemuck::cast_slice(&super::steam_solid::gates(&grid, layout)), BufferUsages::STORAGE);
        let next_buffer = gpu.uniform("steam step", &state);
        let shared_binds = [Bind::Uniform(&next_buffer), Bind::Sampler(&clamp), Bind::Storage(&fields.axes), Bind::Storage(&gates)];
        let shared_layout = gpu.layout("steam", ShaderStages::COMPUTE, &shared_binds);
        let shared = gpu.bind("steam", &shared_layout, &shared_binds);

        let (ahead, next, spin) = (image("steam ahead", air), image("steam next", air), image("steam spin", air));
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
            advect: task(&sim, "advect", air, &[Some(read(&fields.flow)), None, None, None, Some(write(&ahead))]),
            push: task(&sim, "push", air, &[Some(read(&fields.flow)), Some(read(&ahead)), Some(read(&spin)), None, Some(write(&next))]),
            measure: task(&sim, "measure", air, &[Some(read(&next)), None, None, None, Some(write(&spin)), Some(Bind::StorageRw(&fields.source))]),
            project: task(&sim, "project", air, &[Some(read(&next)), None, None, Some(Bind::Storage(&fields.pressure)), Some(write(&fields.flow))]),
            carry: task(
                &moving,
                "carry",
                half,
                &[Some(read(&fields.flow)), Some(read(&fields.drift[0])), Some(read(&fields.drift[1])), Some(write(&carried[0])), Some(write(&carried[1]))],
            ),
            thickest: task(&moving, "thickest", quarter, &[Some(read(&fields.flow)), None, None, Some(write(&rough))]),
            widen: task(&moving, "widen", quarter, &[None, None, None, Some(write(&fields.cover)), Some(write(&fields.inward)), Some(read(&rough))]),
            solver: Solver::new(gpu, &grid, &fields, &next_buffer, &gates),
            quality,
            grid,
            state,
            next: state,
            done: 0,
            next_buffer,
            fields,
            shared,
            carried,
            layer_count: [0, 0],
        }
    }

    /// Moves the cloud on by `dt` seconds. Whole steps are ready in time, and their work is spread over the pictures until then.
    pub fn advance(&mut self, gpu: &Gpu, seen: &Seen, dt: f32, mut clock: Option<&mut Profiler>) {
        let dt = dt.clamp(0.0, LONGEST_PICTURE);
        self.state.since += dt;
        self.state.passed = dt;
        while let Some((part, _)) = WORK.get(self.done).filter(|(_, due)| self.state.since > (due - 1e-3) * STEP) {
            if self.done == 0 {
                self.observe(seen);
                gpu.queue.write_buffer(&self.next_buffer, 0, bytemuck::bytes_of(&self.next));
            }
            let mut encoder = gpu.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("steam") });
            self.record(*part, &mut Work::new(&mut encoder, clock.as_deref_mut()));
            gpu.queue.submit([encoder.finish()]);
            self.done += 1;
            if self.done == WORK.len() {
                self.finish();
            }
        }
        // Between two steps the layers take over from each other as smoothly as ever.
        self.state.layer_weight = [0, 1].map(|layer| layer_at(self.state.time + self.state.since, layer).1);
        gpu.queue.write_buffer(&self.fields.uniform, 0, bytemuck::bytes_of(&self.state));
    }

    /// The step in the making becomes what the picture shows.
    fn finish(&mut self) {
        self.next.tick += 1.0;
        let (since, passed, clusters) = (self.state.since - STEP, self.state.passed, self.state.clusters);
        self.state = SteamUniform { since, passed, clusters, ..self.next };
        self.done = 0;
    }

    fn observe(&mut self, seen: &Seen) {
        let s = &mut self.next;
        let engine = seen.engines.first().copied().unwrap_or_default();
        s.time += STEP;
        s.dt = STEP;
        s.level = crate::jet_strength(&engine).clamp(0.0, 1.5) as f32;
        s.reach = if s.level > 0.001 { (s.reach * s.reach + TIP * s.level.sqrt() * STEP).sqrt() } else { 0.0 };
        s.deluge = (seen.stand.deluge_flow / 200.0) as f32;
        s.vent = (seen.stand.tank_vent / 0.05).clamp(0.0, 1.0) as f32;
        s.chill = (engine.chill_flow / 1.0).clamp(0.0, 1.0) as f32;
        s.turbine.w = engine.turbine_exhaust as f32;
        s.wind = Vec3::new(seen.air.wind[0] as f32, 0.0, seen.air.wind[1] as f32);
        for layer in 0..2 {
            let (count, weight) = layer_at(s.time, layer);
            if count != self.layer_count[layer] || s.tick < 0.5 {
                self.layer_count[layer] = count;
                s.layer_age[layer] = 0.0;
                // Every new layer shows another part of the tile.
                let n = count as f32 * 2.0 + layer as f32;
                s.layer_shift[layer] = Vec4::new(n * 5.17, n * 3.31, n * 7.73, 0.0) % 13.0;
            }
            s.layer_age[layer] += STEP;
            s.layer_weight[layer] = weight;
        }
    }

    fn record(&self, part: Part, work: &mut Work) {
        let mut pass = work.compute("steam");
        match part {
            Part::Push => [&self.advect, &self.push, &self.measure].iter().for_each(|task| self.run(&mut pass, task)),
            Part::Solve => self.solver.run(&mut pass),
            Part::Finish => {
                [&self.project, &self.carry, &self.thickest, &self.widen].iter().for_each(|task| self.run(&mut pass, task));
                drop(pass);
                for (from, to) in self.carried.iter().zip(&self.fields.drift) {
                    let (from, to) = (from.texture(), to.texture());
                    work.encoder.copy_texture_to_texture(from.as_image_copy(), to.as_image_copy(), from.size());
                }
            }
        }
    }

    fn run(&self, pass: &mut ComputePass, task: &Task) {
        pass.set_bind_group(0, &self.shared, &[]);
        dispatch(pass, &task.pipeline, &[(1, &task.group)], task.size);
    }
}

/// How many layers of fine detail `layer`'s place has seen at `time`, and how much the one there now counts.
fn layer_at(time: f32, layer: usize) -> (u32, f32) {
    let at = time / LAYER_LIFE + 0.5 * layer as f32;
    (at.floor() as u32, 1.0 - (2.0 * at.fract() - 1.0).abs())
}

impl Solver {
    fn new(gpu: &Gpu, grid: &SteamGrid, fields: &SteamFields, step: &Buffer, gates: &Buffer) -> Solver {
        let module = gpu.shader("steam_solve");
        let binds =
            [Bind::Uniform(step), Bind::Storage(&fields.axes), Bind::StorageRw(&fields.pressure), Bind::StorageRw(&fields.source), Bind::Storage(gates)];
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
