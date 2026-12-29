//! Checks on the finished picture (docs/direction, night engine firing, section 8). Runs on a software driver.

mod support;

use glam::DVec3;
use helio_packets::Plume;
use helio_render::gpu::Gpu;
use helio_render::{Camera, Exposure, Quality, Renderer, Site};
use helio_seen::Seen;
use helio_shape::{EngineShape, StandLayout};
use support::{gpu, rated, read_rgba};
use wgpu::*;

const SIZE: [u32; 2] = [256, 144];

fn camera() -> Camera {
    Camera { position: DVec3::new(30.0, 1.8, 52.0), target: DVec3::new(4.0, 8.2, 0.0), fov: 26f32.to_radians() }
}

fn renderer(gpu: &Gpu) -> Renderer {
    let site = Site { layout: StandLayout::default(), engine: EngineShape::default(), rated: rated() };
    let mut r = Renderer::new(gpu.clone(), SIZE, TextureFormat::Rgba8UnormSrgb, site, Quality::CHECK);
    r.exposure = Exposure::Fixed(1.0);
    r
}

const FRAME: f32 = 1.0 / 30.0;

/// The last of `count` pictures drawn 1/30 s apart.
fn draw(gpu: &Gpu, r: &mut Renderer, seen: &Seen, count: usize) -> Vec<[u8; 4]> {
    draw_at(gpu, r, seen, count, FRAME)
}

fn draw_at(gpu: &Gpu, r: &mut Renderer, seen: &Seen, count: usize, frame: f32) -> Vec<[u8; 4]> {
    let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
    let target = gpu.texture("picture", [SIZE[0], SIZE[1], 1], TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, usage, 1);
    let view = target.create_view(&Default::default());
    for _ in 0..count {
        r.advance(seen, frame);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        r.draw(&mut encoder, &camera(), &view);
        gpu.queue.submit([encoder.finish()]);
    }
    read_rgba(gpu, &target)
}

/// ART-01: with every light off, every pixel is black.
#[test]
fn no_light_makes_a_black_picture() {
    let Some(gpu) = gpu() else { return };
    let mut r = renderer(&gpu);
    r.night = 0.0;
    let picture = draw(&gpu, &mut r, &Seen::default(), 4);
    let lit = picture.iter().filter(|p| p[..3] != [0; 3]).count();
    assert_eq!(lit, 0, "pixels with light");
}

/// A lamp-lit stand that nothing moves on doesn't crawl: thin wires and railings settle.
#[test]
fn a_still_view_stands_still() {
    let Some(gpu) = gpu() else { return };
    let mut r = renderer(&gpu);
    let mut seen = Seen::default();
    seen.stand.floodlights = 1.0;
    let before = draw(&gpu, &mut r, &seen, 40);
    let after = draw(&gpu, &mut r, &seen, 1);
    let change = |(a, b): (&[u8; 4], &[u8; 4])| (0..3).map(|i| f64::from(a[i].abs_diff(b[i])).powi(2)).sum::<f64>() / 3.0;
    let rms = (before.iter().zip(&after).map(change).sum::<f64>() / before.len() as f64).sqrt();
    // Tuned by judgment: 2.1 now, and at full size a quarter of a percent of the pixels still change by over 8 of 255.
    assert!(rms < 2.5, "{rms:.2} of 255 from one picture to the next");
}

/// Average value on the screen, 0 to 1, in a grid of 8 by 8 cells.
fn cells(picture: &[[u8; 4]]) -> Vec<f32> {
    let [w, h] = SIZE.map(|v| v as usize);
    let mut sums = vec![0.0; 64];
    for (i, p) in picture.iter().enumerate() {
        let (x, y) = (i % w * 8 / w, i / w * 8 / h);
        sums[y * 8 + x] += (0..3).map(|k| f32::from(p[k])).sum::<f32>() / 765.0;
    }
    sums.iter().map(|s| s * 64.0 / (w * h) as f32).collect()
}

/// The same moment of a firing looks the same on a slow machine and on a fast one.
#[test]
fn the_cloud_does_not_depend_on_the_rate_of_pictures() {
    let Some(gpu) = gpu() else { return };
    let seen = support::seen(1.0, 0.05, [1.6, -0.7]);
    // The mean of the quarter second before 1.5 s, because the fire flickers.
    let at = |rate: usize| {
        let mut r = renderer(&gpu);
        r.exposure = Exposure::Fixed(0.1);
        let frame = 1.0 / rate as f32;
        (0..rate).for_each(|_| r.advance(&seen, frame));
        drop(draw_at(&gpu, &mut r, &seen, rate / 4, frame));
        let pictures: Vec<_> = (0..rate / 4).map(|_| cells(&draw_at(&gpu, &mut r, &seen, 1, frame))).collect();
        (0..64).map(|cell| pictures.iter().map(|p| p[cell]).sum::<f32>() / pictures.len() as f32).collect::<Vec<_>>()
    };
    let even = at(60);
    assert!(even.iter().any(|c| *c > 0.2), "nothing to see: {even:.2?}");
    for rate in [40, 144] {
        let most = even.iter().zip(at(rate)).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        println!("{rate} pictures a second: {most:.4} from 60");
        // Tuned by judgment.
        assert!(most < 0.015, "a part of the picture is {most:.3} brighter or darker at {rate} pictures a second");
    }
}

/// ART-10 with reduced flash on: an engine that starts at full light in one frame comes up slowly, and is never
/// brighter on the way than when the eye has settled.
#[test]
fn reduced_flash_slows_the_ignition() {
    let Some(gpu) = gpu() else { return };
    let mut r = renderer(&gpu);
    r.exposure = Exposure::Eye(0.0);
    let mut seen = Seen::default();
    seen.stand.floodlights = 1.0;
    let dark = cells(&draw(&gpu, &mut r, &seen, 30));
    let mut running = support::seen(1.0, 0.0, [0.0; 2]);
    (running.engines[0].plume, running.stand.floodlights, running.stand.deluge_flow) = (rated(), 1.0, 0.0);
    let ignite = |r: &mut Renderer| (0..75).map(|_| cells(&draw(&gpu, r, &running, 1))).collect::<Vec<_>>();
    let steps = |pictures: &[Vec<f32>]| {
        let mut before = &dark;
        let mut most = 0.0_f32;
        for now in pictures {
            most = before.iter().zip(now).map(|(b, n)| n - b).fold(most, f32::max);
            before = now;
        }
        most
    };
    r.reduced_flash = true;
    let slow = ignite(&mut r);
    // The pass works on its own, smaller cells, so one of these may go a little faster than its pace of 0.35 a second.
    assert!(steps(&slow) < FRAME, "a cell rose by {:.3} in one frame", steps(&slow));
    let whole = |cells: &Vec<f32>| cells.iter().sum::<f32>() / cells.len() as f32;
    let over = slow.iter().map(whole).fold(0.0_f32, f32::max) - whole(slow.last().unwrap());
    assert!(over < 0.01, "a picture {over:.3} brighter than when settled");
}

/// How often a value rises by more than `swing` above its last low, at most, in any second of pictures.
fn swings(values: impl Iterator<Item = f32>, swing: f32) -> usize {
    let (mut low, mut high, mut rising) = (f32::MAX, f32::MIN, false);
    let mut rises: Vec<usize> = Vec::new();
    for (i, v) in values.enumerate() {
        if rising {
            high = high.max(v);
            (low, rising) = if v < high - swing { (v, false) } else { (low, true) };
        } else {
            low = low.min(v);
            if v > low + swing {
                rises.push(i);
                (high, rising) = (v, true);
            }
        }
    }
    rises.iter().map(|from| rises.iter().filter(|i| (0..30).contains(&(**i as i64 - *from as i64))).count()).max().unwrap_or(0)
}

/// ART-10 with reduced flash on: what a flickering fire lights swings by more than 5% of white once a second at most.
#[test]
fn reduced_flash_calms_a_flickering_fire() {
    let Some(gpu) = gpu() else { return };
    let mut r = renderer(&gpu);
    r.exposure = Exposure::Eye(0.0);
    let mut seen = support::seen(1.0, 0.0, [0.0; 2]);
    seen.stand.deluge_flow = 0.0;
    let mut flicker = |r: &mut Renderer| {
        let mut picture = |i: usize| {
            // Five times a second, the engine falls to a tenth, where its smoky flame is several times as bright.
            let left = if i % 6 < 3 { 1.0 } else { 0.1 };
            let full = rated();
            let plume = Plume { mass_flow: left * full.mass_flow, thrust: left * full.thrust, exit_pressure: left * full.exit_pressure, ..full };
            (seen.engines[0].chamber, seen.engines[0].plume) = (left, plume);
            cells(&draw(&gpu, r, &seen, 1))
        };
        (0..30).for_each(|i| drop(picture(i)));
        let pictures: Vec<_> = (0..90).map(picture).collect();
        (0..64).map(|cell| swings(pictures.iter().map(|p| p[cell]), 0.05)).max().unwrap()
    };
    let free = flicker(&mut r);
    assert!(free >= 4, "the fire flickers only {free} times a second, so this shows nothing");
    r.reduced_flash = true;
    assert!(flicker(&mut r) <= 1);
}
