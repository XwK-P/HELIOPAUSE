//! Reads a picture back from the graphics card and writes it to disk.

use helio_render::gpu::Gpu;
use wgpu::*;

pub fn save(gpu: &Gpu, texture: &Texture, path: &str) {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some("readback"),
        size: u64::from(row * h),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("the picture could not be read back"));
    gpu.device.poll(PollType::wait_indefinitely()).expect("the graphics driver stopped");
    let mapped = buffer.get_mapped_range(..).expect("the picture could not be read back");
    let mapped: &[u8] = &mapped;
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for line in mapped.chunks_exact(row as usize) {
        rgb.extend(line[..(w * 4) as usize].as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]));
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).expect("the output folder could not be made");
    }
    let file = std::fs::File::create(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().and_then(|mut f| f.write_image_data(&rgb)).unwrap_or_else(|e| panic!("{path}: {e}"));
}
