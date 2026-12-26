//! `helio-shot`: draws pictures of the stand on a machine with no window or graphics card.
//!
//! helio-shot --out out/a.png [--camera hero] [--at 3.0] [--size 1280x720]
//!            [--from -1.0 --fps 30 --every 1]   run and save a sequence instead of one moment
//!            [--chamber 1.0]                    hold the engine at a level, without the simulation
//!            [--fire-at 0 --cutoff-at 6]        start and stop it
//!            [--bias -1]                        stops brighter or darker
//!            [--quality minimum]                what the Mac mini draws; slow without a graphics card

mod args;
mod cameras;
mod png_file;

use args::Args;
use helio_packets::Plume;
use helio_render::gpu::Gpu;
use helio_render::Renderer;
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};
use helio_shape::{EngineShape, StandLayout};
use helio_time::SimTime;

fn main() {
    let args = Args::from_env();
    let gpu = open_gpu();
    let layout = StandLayout::default();
    let engine = EngineShape { throat_radius: 0.108, exit_radius: 0.205, chamber_radius: 0.17, chamber_length: 0.42, nozzle_length: 0.42 };
    let started = std::time::Instant::now();
    let mut renderer = Renderer::new(gpu.clone(), args.size, wgpu::TextureFormat::Rgba8UnormSrgb, layout, engine, args.quality);
    eprintln!("load {:.1} s", started.elapsed().as_secs_f32());

    let target = gpu.texture("shot", [args.size[0], args.size[1], 1], wgpu::TextureDimension::D2, wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, 1);
    let view = target.create_view(&Default::default());
    let camera = helio_render::Camera { exposure_bias: args.bias, ..cameras::named(&args.camera) };
    let steps = ((args.at - args.from) * args.fps).round() as i64;
    let mut saved = 0;
    for step in 0..=steps {
        let t = args.from + step as f64 / args.fps;
        renderer.advance(&held(t, args.chamber * burning(t, &args)), (1.0 / args.fps) as f32);
        let last = step == steps;
        let save = last || (args.every > 0 && step % args.every == 0);
        // A picture settles over several frames, so the ones before it are drawn too.
        if save || (last || args.every > 0 || steps - step < args.settle) {
            let frame = std::time::Instant::now();
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            renderer.draw(&mut encoder, &camera, &view);
            gpu.queue.submit([encoder.finish()]);
            if save {
                let path = if args.every > 0 { format!("{}-{saved:04}.png", args.out.trim_end_matches(".png")) } else { args.out.clone() };
                png_file::save(&gpu, &target, &path);
                saved += 1;
                eprintln!("{path}  t={t:.2}  {:.2} s", frame.elapsed().as_secs_f32());
            }
        }
    }
}

/// How far the engine is up: it rises over 0.4 s and dies over 0.5 s.
fn burning(t: f64, args: &Args) -> f64 {
    ((t - args.fire_at) / 0.4).clamp(0.0, 1.0) * (1.0 - (t - args.cutoff_at) / 0.5).clamp(0.0, 1.0)
}

/// The stand with its engine held at one level, for looking at the picture alone.
fn held(time: f64, chamber: f64) -> Seen {
    let engine = EngineFx {
        phase: if chamber > 0.0 { EnginePhase::Mainstage } else { EnginePhase::Off },
        chamber,
        chill_flow: if chamber > 0.0 { 0.0 } else { 0.8 },
        chamber_pressure: chamber * 15.0e5,
        shaft_speed: chamber,
        plume: Plume { exit_radius: 0.205, separation_radius: 0.205, exit_pressure: 0.8e5 * chamber, exit_temperature: 1900.0, exit_mach: 2.35, exit_velocity: 2150.0, gamma: 1.2, gas_constant: 360.0, mass_flow: 43.0 * chamber, thrust: 93.0e3 * chamber, mixture_ratio: 1.25, soot_fraction: 1.0e-4, ambient_pressure: 101_325.0, ..Default::default() },
        ..Default::default()
    };
    Seen {
        time: SimTime::from_millis((time * 1000.0) as i64),
        engines: vec![engine],
        stand: StandFx { deluge_flow: 200.0, tank_vent: 0.05, floodlights: 1.0, beacon: true },
        air: SiteAir { pressure: 101_325.0, temperature: 285.0, relative_humidity: 0.6, wind: [1.6, -0.7] },
    }
}

fn open_gpu() -> Gpu {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("no graphics driver, not even a software one");
    let info = adapter.get_info();
    eprintln!("{} ({:?})", info.name, info.backend);
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("helio-shot"), required_limits: adapter.limits(), ..Default::default()
    })).expect("the graphics driver refused a device");
    Gpu { device, queue }
}
