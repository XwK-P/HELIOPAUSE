//! The graphics side: one device, the images, and the order of the passes.

use wgpu::util::DeviceExt;
use wgpu::*;

use crate::tiles::{GRID, ROW, TEXELS};
use crate::{Frame, TileUniform};

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;
/// Not `Rgba8UnormSrgb`: Mesa's software driver encodes that with the processor's quick guess at 1/sqrt(x) (`rsqrtps`), which
/// differs between makers of processors. So the shader encodes the picture for the screen.
const SCREEN: TextureFormat = TextureFormat::Rgba8Unorm;
const SHADOW: u32 = 1024;
const CASCADES: u32 = 4;
const SPECKS: u32 = 10_000;
/// Cells across the block of noise that clouds are made from.
const BUMPS: u32 = 64;

pub struct Gpu {
    device: Device,
    queue: Queue,
    shader: ShaderModule,
}

impl Gpu {
    pub fn open() -> Result<Gpu, Box<dyn std::error::Error>> {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
        let info = adapter.get_info();
        println!("{}, {}", info.name, info.driver_info);
        let wanted = DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() };
        let (device, queue) = pollster::block_on(adapter.request_device(&wanted))?;
        let shader = device.create_shader_module(include_wgsl!("patch.wgsl"));
        Ok(Gpu { device, queue, shader })
    }

    fn image(&self, size: [u32; 3], dimension: TextureDimension, format: TextureFormat) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
            mip_level_count: 1,
            sample_count: 1,
            dimension,
            format,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::COPY_SRC
                | if dimension == TextureDimension::D3 { TextureUsages::empty() } else { TextureUsages::RENDER_ATTACHMENT },
            view_formats: &[],
        })
    }

    fn buffer(&self, bytes: &[u8], usage: BufferUsages) -> Buffer {
        self.device.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: bytes, usage })
    }

    fn pipeline(&self, vs: &str, fs: Option<&str>, targets: &[TextureFormat], depth: Option<bool>, blend: Option<BlendState>) -> RenderPipeline {
        let targets: Vec<_> = targets.iter().map(|&format| Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })).collect();
        let specks = vs == "dust_vs";
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(vs),
            layout: None,
            vertex: VertexState { module: &self.shader, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: PrimitiveState {
                topology: if specks { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList },
                ..Default::default()
            },
            depth_stencil: depth.map(|write| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: fs.map(|entry| FragmentState {
                module: &self.shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn group(&self, pipeline: &RenderPipeline, index: u32, entries: &[(u32, BindingResource)]) -> BindGroup {
        let entries: Vec<_> = entries.iter().map(|(binding, resource)| BindGroupEntry { binding: *binding, resource: resource.clone() }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(index), entries: &entries })
    }
}

/// Everything that is drawn into, and read again.
pub struct Images {
    size: [u32; 2],
    colors: Texture,
    slopes: Texture,
    shadows: Texture,
    transmittance: TextureView,
    lit: TextureView,
    aired: TextureView,
    depth: TextureView,
    clouds: TextureView,
    bumps: Texture,
    screen: Texture,
}

impl Images {
    pub fn new(gpu: &Gpu, size: [u32; 2], tiles: u32, hdr: TextureFormat, depth: TextureFormat) -> Images {
        let flat = |size: [u32; 2], format| gpu.image([size[0], size[1], 1], TextureDimension::D2, format).create_view(&Default::default());
        let atlas = |format| gpu.image([TEXELS as u32, TEXELS as u32, tiles.max(2)], TextureDimension::D2, format);
        Images {
            size,
            colors: atlas(TextureFormat::Rgba8Unorm),
            slopes: atlas(TextureFormat::Rg8Unorm),
            shadows: gpu.image([SHADOW, SHADOW, CASCADES], TextureDimension::D2, depth),
            transmittance: flat([256, 64], hdr),
            lit: flat(size, hdr),
            aired: flat(size, hdr),
            depth: flat(size, depth),
            clouds: flat(size.map(|s| s / 2), hdr),
            bumps: gpu.image([BUMPS; 3], TextureDimension::D3, TextureFormat::R8Unorm),
            screen: gpu.image([size[0], size[1], 1], TextureDimension::D2, SCREEN),
        }
    }
}

fn layer(texture: &Texture, index: u32) -> TextureView {
    texture.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2),
        base_array_layer: index,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

/// A pipeline with what it reads.
struct Pass {
    pipeline: RenderPipeline,
    groups: Vec<BindGroup>,
}

pub struct Scene {
    tiles: u32,
    indices: Buffer,
    index_count: u32,
    shadow: Pass,
    ground: Pass,
    air: Pass,
    cloud: Pass,
    dust: Pass,
    finish: Pass,
}

impl Scene {
    pub fn new(gpu: &Gpu, frame: &Frame, tiles: &[TileUniform], vertices: &[[f32; 8]], heights: &[f32], images: &Images) -> Scene {
        let storage = |bytes| gpu.buffer(bytes, BufferUsages::STORAGE);
        let buffers = [
            gpu.buffer(bytemuck::bytes_of(frame), BufferUsages::UNIFORM),
            storage(bytemuck::cast_slice(tiles)),
            storage(bytemuck::cast_slice(vertices)),
            storage(bytemuck::cast_slice(heights)),
        ];
        let smooth = |address, compare| {
            gpu.device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                address_mode_u: address,
                address_mode_v: address,
                address_mode_w: address,
                compare,
                ..Default::default()
            })
        };
        let samplers =
            [smooth(AddressMode::ClampToEdge, None), smooth(AddressMode::Repeat, None), smooth(AddressMode::ClampToEdge, Some(CompareFunction::GreaterEqual))];
        let views = [&images.colors, &images.slopes, &images.shadows]
            .map(|t| t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() }));
        let bumps = images.bumps.create_view(&Default::default());
        let pass = |pipeline: RenderPipeline, first: &[u32], second: &[u32], lit: &TextureView| {
            let shared = |&b: &u32| (b, if b < 4 { buffers[b as usize].as_entire_binding() } else { BindingResource::Sampler(&samplers[b as usize - 4]) });
            let own = |&b: &u32| {
                let view = [&views[0], &views[1], &views[2], &images.transmittance, lit, &images.depth, &bumps, &images.clouds][b as usize];
                (b, BindingResource::TextureView(view))
            };
            let mut groups = Vec::new();
            if !first.is_empty() {
                groups.push(gpu.group(&pipeline, 0, &first.iter().map(shared).collect::<Vec<_>>()));
            }
            if !second.is_empty() {
                groups.push(gpu.group(&pipeline, 1, &second.iter().map(own).collect::<Vec<_>>()));
            }
            Pass { pipeline, groups }
        };
        let over = BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let synth =
            pass(gpu.pipeline("whole_vs", Some("synth_fs"), &[TextureFormat::Rgba8Unorm, TextureFormat::Rg8Unorm], None, None), &[1, 3], &[], &images.lit);
        let transmittance = pass(gpu.pipeline("whole_vs", Some("transmittance_fs"), &[HDR], None, None), &[], &[], &images.lit);
        prepare(gpu, images, tiles.len() as u32, &synth, &transmittance);
        let indices = grid();
        Scene {
            tiles: tiles.len() as u32,
            index_count: indices.len() as u32,
            indices: gpu.buffer(bytemuck::cast_slice(&indices), BufferUsages::INDEX),
            shadow: pass(gpu.pipeline("shadow_vs", None, &[], Some(true), None), &[0, 1, 2], &[], &images.lit),
            ground: pass(gpu.pipeline("ground_vs", Some("ground_fs"), &[HDR], Some(true), None), &[0, 1, 2, 4, 6], &[0, 1, 2, 3], &images.lit),
            air: pass(gpu.pipeline("whole_vs", Some("air_fs"), &[HDR], None, None), &[0, 4, 6], &[2, 3, 4, 5], &images.lit),
            cloud: pass(gpu.pipeline("whole_vs", Some("cloud_fs"), &[HDR], None, None), &[0, 4, 5], &[3, 5, 6], &images.lit),
            dust: pass(gpu.pipeline("dust_vs", Some("dust_fs"), &[HDR], Some(false), Some(over)), &[0, 1, 4, 6], &[2, 3], &images.lit),
            finish: pass(gpu.pipeline("whole_vs", Some("finish_fs"), &[SCREEN], None, None), &[0, 4], &[4, 7], &images.aired),
        }
    }

    /// One picture, from its shadows to its last byte.
    pub fn draw(&self, gpu: &Gpu, images: &Images) -> Vec<u8> {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        for c in 0..CASCADES {
            self.solid(&mut encoder, &self.shadow, None, &layer(&images.shadows, c), c << 16);
        }
        self.solid(&mut encoder, &self.ground, Some(&images.lit), &images.depth, 0);
        whole(&mut encoder, &self.air, &[&images.aired], 0);
        whole(&mut encoder, &self.cloud, &[&images.clouds], 0);
        self.specks(&mut encoder, images);
        whole(&mut encoder, &self.finish, &[&images.screen.create_view(&Default::default())], 0);
        read(gpu, encoder, &images.screen, images.size)
    }

    fn solid(&self, encoder: &mut CommandEncoder, pass: &Pass, color: Option<&TextureView>, depth: &TextureView, first: u32) {
        let mut on = begin(encoder, color.as_slice(), Some((depth, LoadOp::Clear(0.0))), LoadOp::Clear(Color::TRANSPARENT));
        pass.set(&mut on);
        on.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        on.draw_indexed(0..self.index_count, 0, first..first + self.tiles);
    }

    fn specks(&self, encoder: &mut CommandEncoder, images: &Images) {
        let mut on = begin(encoder, &[&images.aired], Some((&images.depth, LoadOp::Load)), LoadOp::Load);
        self.dust.set(&mut on);
        on.draw(0..4, 0..SPECKS);
    }
}

impl Pass {
    fn set(&self, on: &mut RenderPass) {
        on.set_pipeline(&self.pipeline);
        for (i, group) in self.groups.iter().enumerate() {
            on.set_bind_group(i as u32, group, &[]);
        }
    }
}

fn begin<'a>(encoder: &'a mut CommandEncoder, colors: &[&TextureView], depth: Option<(&TextureView, LoadOp<f32>)>, load: LoadOp<Color>) -> RenderPass<'a> {
    let colors: Vec<_> = colors
        .iter()
        .map(|view| Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load, store: StoreOp::Store } }))
        .collect();
    encoder.begin_render_pass(&RenderPassDescriptor {
        color_attachments: &colors,
        depth_stencil_attachment: depth.map(|(view, load)| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations { load, store: StoreOp::Store }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}

fn whole(encoder: &mut CommandEncoder, pass: &Pass, targets: &[&TextureView], instance: u32) {
    let mut on = begin(encoder, targets, None, LoadOp::Clear(Color::TRANSPARENT));
    pass.set(&mut on);
    on.draw(0..3, instance..instance + 1);
}

/// What is made once: the tiles' color and slope, the air's table, and the noise.
fn prepare(gpu: &Gpu, images: &Images, tiles: u32, synth: &Pass, transmittance: &Pass) {
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    for i in 0..tiles {
        whole(&mut encoder, synth, &[&layer(&images.colors, i), &layer(&images.slopes, i)], i);
    }
    whole(&mut encoder, transmittance, &[&images.transmittance], 0);
    gpu.queue.write_texture(
        images.bumps.as_image_copy(),
        &bumps(),
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(BUMPS), rows_per_image: Some(BUMPS) },
        images.bumps.size(),
    );
    gpu.queue.submit([encoder.finish()]);
}

/// Smooth noise that repeats, with a bump every eight cells.
fn bumps() -> Vec<u8> {
    let dice = |x: u32, y: u32, z: u32| {
        let h = ((x & 7) | (y & 7) << 3 | (z & 7) << 6).wrapping_add(17).wrapping_mul(0x9E37_79B1);
        f32::from(((h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D) >> 24) as u8)
    };
    let value = |i: u32| {
        let at = [i % BUMPS, i / BUMPS % BUMPS, i / BUMPS / BUMPS];
        let cell = at.map(|v| v / 8);
        let f = at.map(|v| (v % 8) as f32 / 8.0).map(|f| f * f * (3.0 - 2.0 * f));
        let corners = (0..8u32).map(|k| {
            let on = [k & 1, k >> 1 & 1, k >> 2];
            let weight: f32 = (0..3).map(|a| if on[a] == 1 { f[a] } else { 1.0 - f[a] }).product();
            weight * dice(cell[0] + on[0], cell[1] + on[1], cell[2] + on[2])
        });
        corners.sum::<f32>() as u8
    };
    (0..BUMPS.pow(3)).map(value).collect()
}

/// The grid of a tile with its skirt, as triangles.
fn grid() -> Vec<u32> {
    let row = ROW as u32;
    let square = |i: u32| {
        let a = i / (row - 1) * row + i % (row - 1);
        [a, a + row, a + 1, a + 1, a + row, a + row + 1]
    };
    (0..(GRID as u32 + 1).pow(2)).flat_map(square).collect()
}

fn read(gpu: &Gpu, mut encoder: CommandEncoder, from: &Texture, size: [u32; 2]) -> Vec<u8> {
    let row = (size[0] * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
    let buffer = gpu.device.create_buffer(&BufferDescriptor { label: None, size: u64::from(row * size[1]), usage, mapped_at_creation: false });
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(size[1]) };
    encoder.copy_texture_to_buffer(from.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout }, from.size());
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("readable"));
    gpu.device.poll(PollType::wait_indefinitely()).expect("the driver answers");
    let bytes = buffer.get_mapped_range(..).expect("readable").to_vec();
    bytes.chunks_exact(row as usize).flat_map(|line| line[..size[0] as usize * 4].to_vec()).collect()
}
