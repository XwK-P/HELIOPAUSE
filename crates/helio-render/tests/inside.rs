//! What checks read inside the renderer: light on a card, a flicker they force, and where hot air bends the view.

mod support;

use glam::DVec3;
use helio_render::gpu::Gpu;
use helio_render::{Camera, Exposure, Flicker, Quality, Renderer, Site};
use helio_seen::Seen;
use helio_shape::{EngineShape, MaterialId, Mesh, StandLayout};
use support::{gpu, rated, read_grid, read_pairs};
use wgpu::*;

const SIZE: [u32; 2] = [64, 64];
const FRAME: f32 = 1.0 / 60.0;

/// A white card beside the nozzle faces the jet, with hardly anything but the jet's light on it. The camera looks
/// at it from the jet's side.
fn card(gpu: &Gpu) -> (Renderer, Camera) {
    let layout = StandLayout::default();
    let [x, y, z] = layout.nozzle_exit;
    let mut card = Mesh::default();
    card.cuboid([x - 1.0, y - 1.0, z + 4.0], [x + 1.0, y + 1.0, z + 4.1], MaterialId::WhiteCard.of(0));
    let site = Site { layout, engine: EngineShape::default(), rated: rated() };
    let mut r = Renderer::with_props(gpu.clone(), SIZE, TextureFormat::Rgba8UnormSrgb, site, Quality::CHECK, &card);
    (r.exposure, r.night) = (Exposure::Fixed(0.1), 0.0);
    (r, Camera { position: DVec3::new(x, y, z + 2.0), target: DVec3::new(x, y, z + 4.0), fov: 20f32.to_radians() })
}

fn burning() -> Seen {
    let mut seen = support::seen(1.0, 0.0, [0.0; 2]);
    (seen.engines[0].plume, seen.stand.deluge_flow) = (rated(), 0.0);
    seen
}

fn picture(gpu: &Gpu, r: &mut Renderer, camera: &Camera, seen: &Seen, dt: f32) {
    let target = gpu.target("picture", SIZE, TextureFormat::Rgba8UnormSrgb);
    r.advance(seen, dt);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    r.draw(&mut encoder, camera, &target);
    gpu.queue.submit([encoder.finish()]);
}

/// Green light on the card in the newest frame, cd/m². Every pixel sees another part of the fire, so many are averaged.
fn shown(gpu: &Gpu, r: &Renderer) -> f64 {
    let inside = r.inside();
    let pixels = read_grid(gpu, inside.lit);
    let near = |i: u32| (SIZE[0] / 4..SIZE[0] * 3 / 4).contains(&i);
    let card: Vec<_> = (0..).zip(&pixels).filter(|(i, _)| near(i % SIZE[0]) && near(i / SIZE[0])).map(|(_, p)| f64::from(p[1])).collect();
    card.iter().sum::<f64>() / card.len() as f64 * f64::from(inside.candela)
}

#[test]
fn a_card_shows_the_fire_and_the_mean_of_a_fast_flicker() {
    let Some(gpu) = gpu() else { return };
    let (mut r, camera) = card(&gpu);
    picture(&gpu, &mut r, &camera, &Seen::default(), 0.0);
    assert_eq!(shown(&gpu, &r), 0.0, "light without a fire");
    let mut seen = burning();
    let next = |r: &mut Renderer, seen: &Seen| {
        picture(&gpu, r, &camera, seen, FRAME);
        shown(&gpu, r)
    };
    for _ in 0..12 {
        next(&mut r, &seen);
    }
    let steady = (0..12).map(|_| next(&mut r, &seen)).sum::<f64>() / 12.0;
    let flicker = Flicker { share: 0.25, hertz: 100.0 };
    r.flicker = Some(flicker);
    for _ in 0..6 {
        let from = seen.time.seconds();
        seen.time = seen.time.plus_ticks((f64::from(FRAME) * 1e7) as i64);
        let share = next(&mut r, &seen) / steady;
        let light = |k| 1.0 + flicker.share * (std::f64::consts::TAU * flicker.hertz * (from + (f64::from(k) + 0.5) * f64::from(FRAME) / 1000.0)).sin();
        let mean = (0..1000).map(light).sum::<f64>() / 1000.0;
        assert!((share - mean).abs() < 0.01, "{share:.4} of the steady light, and {mean:.4} is the mean");
    }
}

/// ART-03: no flow, no flame, whatever the chamber's pressure.
#[test]
fn the_jet_goes_out_when_its_gas_stops() {
    let Some(gpu) = gpu() else { return };
    let (mut r, camera) = card(&gpu);
    let mut seen = burning();
    // Twice each, because light is the mean of two moments. No time passes, so there is no steam that remembers light.
    (0..2).for_each(|_| picture(&gpu, &mut r, &camera, &seen, 0.0));
    assert!(shown(&gpu, &r) > 0.0, "no light from a fire");
    seen.engines[0].plume.mass_flow = 0.0;
    (0..2).for_each(|_| picture(&gpu, &mut r, &camera, &seen, 0.0));
    assert_eq!(shown(&gpu, &r), 0.0, "light without gas");
}

/// ART-28 looks at a card with the exhaust dark.
#[test]
fn a_check_can_put_out_every_flame_and_spark() {
    let Some(gpu) = gpu() else { return };
    let (mut r, camera) = card(&gpu);
    let mut seen = burning();
    (seen.engines[0].igniter, seen.engines[0].lazy_flow) = (1.0, 0.3);
    r.fire = 0.0;
    for dt in [0.0, FRAME, FRAME] {
        picture(&gpu, &mut r, &camera, &seen, dt);
        assert_eq!(shown(&gpu, &r), 0.0, "light from a dark exhaust");
    }
    r.fire = 1.0;
    picture(&gpu, &mut r, &camera, &seen, 0.0);
    assert!(shown(&gpu, &r) > 0.0, "it stays dark");
}

#[test]
fn hot_air_bends_the_view_and_only_over_the_fire() {
    let Some(gpu) = gpu() else { return };
    let (mut r, _) = card(&gpu);
    let camera = Camera { position: DVec3::new(30.0, 1.8, 52.0), target: DVec3::new(4.0, 8.2, 0.0), fov: 26f32.to_radians() };
    let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
    let bend = gpu.texture("bend", [SIZE[0], SIZE[1], 1], TextureDimension::D2, TextureFormat::Rg32Float, usage, 1);
    let mut widest = |seen: &Seen| {
        picture(&gpu, &mut r, &camera, seen, FRAME);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        r.draw_bend(&mut encoder, &bend.create_view(&Default::default()));
        gpu.queue.submit([encoder.finish()]);
        read_pairs(&gpu, &bend).iter().map(|[x, y]| x.hypot(*y)).collect::<Vec<_>>()
    };
    assert!(widest(&Seen::default()).iter().all(|b| *b == 0.0));
    let hot = widest(&burning());
    assert!(hot.iter().copied().fold(0.0, f32::max) > 1e-5, "no shimmer over a fire");
    // The left edge looks past the stand, away from the trench.
    assert!(hot.iter().step_by(SIZE[0] as usize).all(|b| *b == 0.0));
}

/// PRP-M22: hot metal glows as a black body does. The camera sees nothing but the nozzle's lowest 8 cm.
#[test]
fn the_nozzles_lip_glows_as_hot_as_it_is() {
    let Some(gpu) = gpu() else { return };
    let (mut r, _) = card(&gpu);
    let [x, y, z] = StandLayout::default().nozzle_exit;
    let camera = Camera { position: DVec3::new(x + 2.4, y + 0.05, z + 1.8), target: DVec3::new(x, y + 0.05, z), fov: 1.5f32.to_radians() };
    let mut luminance = |kelvin: f64| {
        let mut seen = Seen { engines: vec![Default::default()], ..Default::default() };
        seen.engines[0].wall_temperature = [kelvin; 2];
        picture(&gpu, &mut r, &camera, &seen, FRAME);
        let inside = r.inside();
        let pixels = read_grid(&gpu, inside.lit);
        let light = |p: &[f32; 4]| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
        pixels.iter().map(light).sum::<f32>() / pixels.len() as f32 * inside.candela
    };
    for (kelvin, expected) in [(790.0, 0.0f32), (1_000.0, 2.7), (1_200.0, 140.0)] {
        let shown = luminance(kelvin);
        assert!((shown - expected).abs() <= 0.1 * expected, "{shown:.2} cd/m² at {kelvin} K, and a black body has {expected}");
    }
}
