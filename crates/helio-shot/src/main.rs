//! `helio-shot`: draws pictures of the stand on a machine with no window or graphics card.
//!
//! helio-shot --out out/a.png [--camera hero] [--at 3.0] [--size 1280x720]
//!            [--from -1.0 --fps 30 --every 1]   run and save a sequence instead of one moment
//!            [--firing 14]        simulate a test of this many seconds; times count from the main valves
//!            [--chamber 1.0]      or hold the engine at a level
//!            [--bias -1]          stops brighter or darker
//!            [--quality minimum]  what the Mac mini draws; slow without a graphics card

mod args;
mod cameras;
mod firing;
mod png_file;

use args::Args;
use helio_render::gpu::Gpu;
use helio_render::{Exposure, Renderer, Site};
use helio_shape::{EngineShape, StandLayout};
use firing::Subject;

fn main() {
    let args = Args::from_env();
    let gpu = open_gpu();
    let layout = StandLayout::default();
    let engine = EngineShape { throat_radius: 0.120, exit_radius: 0.240, chamber_radius: 0.21, chamber_length: 0.45, nozzle_length: 0.46 };
    let started = std::time::Instant::now();
    let mut renderer = Renderer::new(gpu.clone(), args.size, wgpu::TextureFormat::Rgba8UnormSrgb, Site { layout, engine, rated: firing::rated_exhaust() }, args.quality);
    eprintln!("load {:.1} s", started.elapsed().as_secs_f32());

    renderer.exposure = match args.every {
        _ if args.exposure.is_finite() => Exposure::Fixed(args.exposure as f32),
        0 => Exposure::Settled(args.bias),
        _ => Exposure::Eye(args.bias),
    };
    let target = gpu.texture("shot", [args.size[0], args.size[1], 1], wgpu::TextureDimension::D2, wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, 1);
    let view = target.create_view(&Default::default());
    let camera = cameras::named(&args.camera);
    let mut subject = if args.firing > 0.0 { Subject::firing(args.firing) } else { Subject::held(args.chamber) };
    let steps = ((args.at - args.from) * args.fps).round() as i64;
    let mut saved = 0;
    for step in 0..=steps {
        let t = args.from + step as f64 / args.fps;
        renderer.advance(&subject.at(t), (1.0 / args.fps) as f32);
        let last = step == steps;
        let save = last || (args.every > 0 && step % args.every == 0);
        // A picture settles over several frames, so the ones before it are drawn too.
        if save || (last || args.every > 0 || steps - step < args.settle) {
            let frame = std::time::Instant::now();
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            renderer.draw(&mut encoder, &camera, &view);
            gpu.queue.submit([encoder.finish()]);
            gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("the graphics driver stopped");
            let took = frame.elapsed().as_secs_f32();
            if save {
                let path = if args.every > 0 { format!("{}-{saved:04}.png", args.out.trim_end_matches(".png")) } else { args.out.clone() };
                png_file::save(&gpu, &target, &path);
                saved += 1;
                eprintln!("{path}  t={t:.2}  {:.2} s  exposure {:.5}", took, renderer.exposure_now());
            }
        }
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
