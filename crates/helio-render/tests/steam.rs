//! What the steam must keep to on any graphics card. Runs on a software one.

mod support;

use glam::Vec3;
use helio_render::frame::FrameUniform;
use helio_render::gpu::{Bind, Gpu};
use helio_render::passes::shadows::Shadows;
use helio_render::passes::steam::Steam;
use helio_render::passes::steam_grid::SteamGrid;
use helio_render::passes::steam_light::SteamLight;
use helio_render::profile::Work;
use helio_render::scene::Scene;
use helio_shape::StandLayout;
use support::{SMALL, engine, gpu, read_grid, read_numbers, seen, steam};
use wgpu::*;

const STEP: f32 = 0.05;
const WIND: [f64; 2] = [1.6, -0.7];

fn fire(gpu: &Gpu, steam: &mut Steam, steps: usize) {
    for _ in 0..steps {
        steam.advance(gpu, &seen(1.0, 0.05, WIND), STEP, None);
    }
}

/// Center and width of every cell along the three axes, finest grid.
fn axes() -> [Vec<[f32; 4]>; 3] {
    let all = SteamGrid::new(SMALL.cells, &StandLayout::default()).axes();
    let [x, y, z] = SMALL.cells.map(|n| n as usize);
    [all[..x].to_vec(), all[x..x + y].to_vec(), all[x + y..x + y + z].to_vec()]
}

fn volume(axes: &[Vec<[f32; 4]>; 3], cell: usize) -> f32 {
    let [i, j, k] = place(cell);
    axes[0][i][1] * axes[1][j][1] * axes[2][k][1]
}

fn place(cell: usize) -> [usize; 3] {
    let [nx, ny, _] = SMALL.cells.map(|n| n as usize);
    [cell % nx, cell / nx % ny, cell / nx / ny]
}

/// Cubic meters of undiluted steam in the whole box.
fn amount(gpu: &Gpu, steam: &Steam) -> f32 {
    let axes = axes();
    read_grid(gpu, &steam.fields.flow).iter().enumerate().map(|(i, c)| c[3].abs() * volume(&axes, i)).sum()
}

#[test]
fn steam_does_not_grow_without_a_source() {
    let Some(gpu) = gpu() else { return };
    let mut steam = steam(&gpu, SMALL);
    fire(&gpu, &mut steam, 60);
    let mut quiet = seen(0.0, 0.0, WIND);
    quiet.stand.deluge_flow = 0.0;
    steam.advance(&gpu, &quiet, STEP, None);
    let mut last = amount(&gpu, &steam);
    assert!(last > 10.0, "a firing must make steam, not {last} m3");
    for _ in 0..4 {
        for _ in 0..20 {
            steam.advance(&gpu, &quiet, STEP, None);
        }
        let now = amount(&gpu, &steam);
        assert!(now <= last * 1.01, "{last} m3 became {now} m3");
        last = now;
    }
}

#[test]
fn long_runs_stay_finite_and_bounded() {
    let Some(gpu) = gpu() else { return };
    let mut steam = steam(&gpu, SMALL);
    fire(&gpu, &mut steam, 200);
    let cells = read_grid(&gpu, &steam.fields.flow);
    assert!(cells.iter().flatten().all(|v| v.is_finite()));
    let fastest = cells.iter().map(|c| Vec3::new(c[0], c[1], c[2]).length()).fold(0.0, f32::max);
    let thickest = cells.iter().map(|c| c[3].abs()).fold(0.0, f32::max);
    assert!(fastest < 90.0, "{fastest} m/s");
    assert!(thickest < 1.6, "a share of {thickest}");
}

/// The middle of all steam along the exhaust, m, and the fastest air behind the bucket, m/s.
fn shape(gpu: &Gpu, steam: &Steam) -> [f32; 2] {
    let axes = axes();
    let cells = read_grid(gpu, &steam.fields.flow);
    let (mut sum, mut along, mut behind) = (0.0, 0.0, 0.0f32);
    for (i, c) in cells.iter().enumerate() {
        let x = axes[0][place(i)[0]][0];
        let held = c[3].abs() * volume(&axes, i);
        (sum, along) = (sum + held, along + held * x);
        if x < -4.0 {
            behind = behind.max(Vec3::new(c[0], c[1], c[2]).length());
        }
    }
    [along / sum, behind]
}

/// A game's frames are never even, and a long one may follow a very short one. The pressure that the solver starts from
/// must not grow with the step then: that once threw the cloud over the stand at 800 m/s.
#[test]
fn uneven_steps_leave_the_cloud_its_shape() {
    let Some(gpu) = gpu() else { return };
    let after = |steps: &[f32]| {
        let mut steam = steam(&gpu, SMALL);
        let mut time = 0.0;
        for step in steps.iter().cycle().take_while(|step| {
            time += **step;
            time < 4.0
        }) {
            steam.advance(&gpu, &seen(1.0, 0.05, WIND), *step, None);
        }
        let [middle, behind] = shape(&gpu, &steam);
        println!("{steps:?}: {:.0} m3 around {middle:.1} m, {behind:.1} m/s behind the bucket", amount(&gpu, &steam));
        [amount(&gpu, &steam), middle, behind]
    };
    let even = after(&[1.0 / 30.0]);
    for steps in [&[0.0005, 0.0328][..], &[0.022, 0.0113, 0.0217, 0.0003, 0.0110], &[0.004, 0.030], &[0.002]] {
        let uneven = after(steps);
        for (now, before) in uneven.iter().zip(even) {
            assert!((now / before - 1.0).abs() < 0.3, "{steps:?}: {uneven:?} and not {even:?}");
        }
    }
}

/// How much divergence the last step met, and how much its solver cycle left: squares summed over the box,
/// away from the walls, whose faces the solver treats on their own.
fn divergence(gpu: &Gpu, steam: &Steam) -> [f64; 2] {
    let pressure = read_numbers(gpu, &steam.fields.pressure, SMALL.cells);
    let source = read_numbers(gpu, &steam.fields.source, SMALL.cells);
    let axes = axes();
    let size = SMALL.cells.map(|n| n as usize);
    let stride = [1, size[0], size[0] * size[1]];
    let mut sums = [0.0; 2];
    for (cell, &wanted) in source.iter().enumerate() {
        let at = place(cell);
        if axes[1][at[1]][0] < 8.0 {
            continue;
        }
        let mut found = 0.0;
        for a in 0..3 {
            let [_, _, low, high] = axes[a][at[a]];
            let below = if at[a] > 0 { pressure[cell - stride[a]] } else { 0.0 };
            let above = if at[a] + 1 < size[a] { pressure[cell + stride[a]] } else { 0.0 };
            found += low * (below - pressure[cell]) + high * (above - pressure[cell]);
        }
        let v = f64::from(volume(&axes, cell));
        sums[0] += v * f64::from(wanted).powi(2);
        sums[1] += v * f64::from(wanted - found).powi(2);
    }
    sums
}

/// The cloud moves on by whole steps of its own, however long the pictures take. So a slow machine and a fast one
/// come to the same cloud.
#[test]
fn every_rate_of_pictures_makes_the_same_cloud() {
    let Some(gpu) = gpu() else { return };
    // From 60 up, half a step past 1 s, so that no rounding decides whether the last step is in.
    let flow = |rate: usize| {
        let mut steam = steam(&gpu, SMALL);
        for _ in 0..rate + rate / 60 {
            steam.advance(&gpu, &seen(1.0, 0.05, WIND), 1.0 / rate as f32, None);
        }
        read_grid(&gpu, &steam.fields.flow)
    };
    let even = flow(60);
    assert!(even.iter().any(|c| c[3].abs() > 0.1), "no steam to see");
    for rate in [30, 48, 144, 400] {
        let most = even.iter().flatten().zip(flow(rate).iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        println!("{rate} pictures a second: {most} from 60");
        assert!(most == 0.0, "the flow differs by {most} at {rate} pictures a second");
    }
}

/// Over several moments of a firing, because the factor of a single step swings with the flow.
#[test]
fn one_solver_cycle_removes_most_of_the_divergence() {
    let Some(gpu) = gpu() else { return };
    let mut steam = steam(&gpu, SMALL);
    // The steam's own steps, or the pressure found would be that of the step before the flow's.
    let whole = |steam: &mut Steam, steps| (0..steps).for_each(|_| steam.advance(&gpu, &seen(1.0, 0.05, WIND), 1.0 / 30.0, None));
    whole(&mut steam, 30);
    let mut sums = [0.0; 2];
    for _ in 0..8 {
        whole(&mut steam, 8);
        let [before, after] = divergence(&gpu, &steam);
        println!("divergence falls by a factor of {:.1}", (before / after).sqrt());
        sums = [sums[0] + before, sums[1] + after];
    }
    let factor = (sums[0] / sums[1]).sqrt();
    println!("over all of them by {factor:.1}");
    assert!(factor > 15.0, "only by a factor of {factor}");
}

/// The group every pass shares, with a frame that holds no light at all.
fn dark_frame(gpu: &Gpu, frame: &Buffer) -> (BindGroupLayout, BindGroup) {
    let sampler = gpu.device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
    let noise = gpu.target("noise", [128, 128], TextureFormat::Rgba8Unorm);
    let binds = [Bind::Uniform(frame), Bind::Sampler(&sampler), Bind::Sampler(&sampler), Bind::Sampler(&sampler), Bind::Tex(&noise, TextureViewDimension::D2)];
    let layout = gpu.layout("frame", ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE, &binds);
    let group = gpu.bind("frame", &layout, &binds);
    (layout, group)
}

#[test]
fn the_cloud_has_no_light_of_its_own() {
    let Some(gpu) = gpu() else { return };
    let mut steam = steam(&gpu, SMALL);
    fire(&gpu, &mut steam, 30);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let scene = Scene::new(&gpu, StandLayout::default(), engine(), None);
    let shadows = Shadows::new(&gpu, &mut encoder, &scene, 64);
    gpu.queue.submit([encoder.finish()]);
    let mut frame = FrameUniform { exposure: 1.0, emitters: scene.emitters, emitter_count: scene.emitters.len() as u32, ..Default::default() };
    let buffer = gpu.uniform("frame", &frame);
    let (layout, group) = dark_frame(&gpu, &buffer);
    let mut light = SteamLight::new(&gpu, &layout, &shadows, &steam);
    let mut brightest = |steam: &mut Steam, frame: &FrameUniform| {
        gpu.queue.write_buffer(&buffer, 0, bytemuck::bytes_of(frame));
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        light.run(&gpu, &mut Work::new(&mut encoder, None), &group, steam, frame, true);
        gpu.queue.submit([encoder.finish()]);
        [&light.glow, &light.direct].map(|image| read_grid(&gpu, image).iter().flat_map(|c| [c[0], c[1], c[2]]).fold(0.0, f32::max))
    };
    assert_eq!(brightest(&mut steam, &frame), [0.0, 0.0], "a dark scene must leave the cloud black");
    frame.emitters.iter_mut().for_each(|e| e.intensity = Vec3::splat(1000.0));
    let lit = brightest(&mut steam, &frame);
    assert!(lit.iter().all(|&v| v > 1.0), "the fire must light it: {lit:?}");
}
