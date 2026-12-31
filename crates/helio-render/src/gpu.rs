//! Small helpers over wgpu: shaders with includes, bind groups by position, targets, buffers.
//!
//! Only what WebGPU guarantees by default is used, so that the same passes run on Metal, Vulkan,
//! DirectX and in a browser: no 64-bit shader floats, no 64-bit atomics, no mesh shaders, no rays
//! (docs/tech/08, section 4), at most 4 bind groups and 4 storage textures per stage.

use std::borrow::Cow;
use std::collections::HashSet;

use wgpu::util::DeviceExt;
use wgpu::*;

use crate::profile::{Work, color};

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

/// The device and its queue. Both are cheap handles.
#[derive(Clone)]
pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
}

/// One entry of a bind group. Its position in the list is its binding number.
pub enum Bind<'a> {
    Uniform(&'a Buffer),
    /// Read-only storage buffer.
    Storage(&'a Buffer),
    StorageRw(&'a Buffer),
    /// A texture read with a filtering sampler or `textureLoad`.
    Tex(&'a TextureView, TextureViewDimension),
    /// A 32-bit float texture, which must not be filtered.
    TexUnfiltered(&'a TextureView, TextureViewDimension),
    TexUint(&'a TextureView, TextureViewDimension),
    Depth(&'a TextureView, TextureViewDimension),
    Sampler(&'a Sampler),
    /// One that never mixes neighbors, and so may read depth too.
    SamplerNearest(&'a Sampler),
    SamplerCompare(&'a Sampler),
    StorageTex(&'a TextureView, TextureFormat, TextureViewDimension),
    /// Read and write. WebGPU allows this only for r32float, r32uint and r32sint.
    StorageTexRw(&'a TextureView, TextureFormat, TextureViewDimension),
}

impl Bind<'_> {
    fn ty(&self) -> BindingType {
        let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let texture = |sample_type, view_dimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
        match *self {
            Bind::Uniform(_) => buffer(BufferBindingType::Uniform),
            Bind::Storage(_) => buffer(BufferBindingType::Storage { read_only: true }),
            Bind::StorageRw(_) => buffer(BufferBindingType::Storage { read_only: false }),
            Bind::Tex(_, d) => texture(TextureSampleType::Float { filterable: true }, d),
            Bind::TexUnfiltered(_, d) => texture(TextureSampleType::Float { filterable: false }, d),
            Bind::TexUint(_, d) => texture(TextureSampleType::Uint, d),
            Bind::Depth(_, d) => texture(TextureSampleType::Depth, d),
            Bind::Sampler(_) => BindingType::Sampler(SamplerBindingType::Filtering),
            Bind::SamplerNearest(_) => BindingType::Sampler(SamplerBindingType::NonFiltering),
            Bind::SamplerCompare(_) => BindingType::Sampler(SamplerBindingType::Comparison),
            Bind::StorageTex(_, format, view_dimension) => BindingType::StorageTexture { access: StorageTextureAccess::WriteOnly, format, view_dimension },
            Bind::StorageTexRw(_, format, view_dimension) => BindingType::StorageTexture { access: StorageTextureAccess::ReadWrite, format, view_dimension },
        }
    }

    fn resource(&self) -> BindingResource<'_> {
        match self {
            Bind::Uniform(b) | Bind::Storage(b) | Bind::StorageRw(b) => b.as_entire_binding(),
            Bind::Tex(v, _) | Bind::TexUnfiltered(v, _) | Bind::TexUint(v, _) | Bind::Depth(v, _) | Bind::StorageTex(v, ..) | Bind::StorageTexRw(v, ..) => {
                BindingResource::TextureView(v)
            }
            Bind::Sampler(s) | Bind::SamplerNearest(s) | Bind::SamplerCompare(s) => BindingResource::Sampler(s),
        }
    }
}

impl Gpu {
    /// A layout matching `binds`. Resources only supply their types here.
    pub fn layout(&self, label: &str, visibility: ShaderStages, binds: &[Bind]) -> BindGroupLayout {
        let entries: Vec<_> = binds.iter().enumerate().map(|(i, b)| BindGroupLayoutEntry { binding: i as u32, visibility, ty: b.ty(), count: None }).collect();
        self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
    }

    pub fn bind(&self, label: &str, layout: &BindGroupLayout, binds: &[Bind]) -> BindGroup {
        let entries: Vec<_> = binds.iter().enumerate().map(|(i, b)| BindGroupEntry { binding: i as u32, resource: b.resource() }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    /// A layout and group in one, for images that never change. A `None` leaves its binding number out.
    pub fn bind_some(&self, label: &str, visibility: ShaderStages, binds: &[Option<Bind>]) -> (BindGroupLayout, BindGroup) {
        let used = || binds.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i as u32, b)));
        let layout: Vec<_> = used().map(|(binding, b)| BindGroupLayoutEntry { binding, visibility, ty: b.ty(), count: None }).collect();
        let layout = self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &layout });
        let entries: Vec<_> = used().map(|(binding, b)| BindGroupEntry { binding, resource: b.resource() }).collect();
        let group = self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout: &layout, entries: &entries });
        (layout, group)
    }

    fn pipeline_layout(&self, label: &str, groups: &[&BindGroupLayout]) -> PipelineLayout {
        let groups: Vec<_> = groups.iter().map(|g| Some(*g)).collect();
        self.device.create_pipeline_layout(&PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &groups, immediate_size: 0 })
    }

    /// Loads `shaders/<name>.wgsl`, replacing each `//!include <file>` line once with that file.
    pub fn shader(&self, name: &str) -> ShaderModule {
        let mut done = HashSet::new();
        let source = expand(name, &mut done);
        self.device.create_shader_module(ShaderModuleDescriptor { label: Some(name), source: ShaderSource::Wgsl(Cow::Owned(source)) })
    }

    pub fn compute(&self, module: &ShaderModule, entry: &str, groups: &[&BindGroupLayout]) -> ComputePipeline {
        self.compute_with(module, entry, groups, &[])
    }

    /// The same, with values for the shader's `override` constants, which the driver builds into its code.
    pub fn compute_with(&self, module: &ShaderModule, entry: &str, groups: &[&BindGroupLayout], constants: &[(&str, f64)]) -> ComputePipeline {
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(entry),
            layout: Some(&self.pipeline_layout(entry, groups)),
            module,
            entry_point: Some(entry),
            compilation_options: PipelineCompilationOptions { constants, ..Default::default() },
            cache: None,
        })
    }

    /// A pass that covers the whole target with the fragment entry `entry` of `module`.
    /// The module must include `fullscreen`.
    pub fn fullscreen(
        &self,
        module: &ShaderModule,
        entry: &str,
        groups: &[&BindGroupLayout],
        format: TextureFormat,
        blend: Option<BlendState>,
    ) -> RenderPipeline {
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(&self.pipeline_layout(entry, groups)),
            vertex: VertexState { module, entry_point: Some("fullscreen_vs"), compilation_options: PipelineCompilationOptions::default(), buffers: &[] },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module,
                entry_point: Some(entry),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// A pass that draws the scene's vertices with reversed depth.
    #[allow(clippy::too_many_arguments)]
    pub fn geometry(
        &self,
        module: &ShaderModule,
        vs: &str,
        fs: Option<&str>,
        groups: &[&BindGroupLayout],
        buffers: &[Option<VertexBufferLayout>],
        targets: &[Option<ColorTargetState>],
        cull: Option<Face>,
        bias: DepthBiasState,
    ) -> RenderPipeline {
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(vs),
            layout: Some(&self.pipeline_layout(vs, groups)),
            vertex: VertexState { module, entry_point: Some(vs), compilation_options: PipelineCompilationOptions::default(), buffers },
            primitive: PrimitiveState { cull_mode: cull, ..Default::default() },
            depth_stencil: Some(DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Greater),
                stencil: StencilState::default(),
                bias,
            }),
            multisample: MultisampleState::default(),
            fragment: fs.map(|entry| FragmentState { module, entry_point: Some(entry), compilation_options: PipelineCompilationOptions::default(), targets }),
            multiview_mask: None,
            cache: None,
        })
    }

    pub fn uniform<T: bytemuck::Pod>(&self, label: &str, value: &T) -> Buffer {
        self.device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::bytes_of(value),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        })
    }

    pub fn buffer_with(&self, label: &str, contents: &[u8], usage: BufferUsages) -> Buffer {
        self.device.create_buffer_init(&util::BufferInitDescriptor { label: Some(label), contents, usage })
    }

    pub fn texture(&self, label: &str, size: [u32; 3], dimension: TextureDimension, format: TextureFormat, usage: TextureUsages, mips: u32) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
            mip_level_count: mips,
            sample_count: 1,
            dimension,
            format,
            usage,
            view_formats: &[],
        })
    }

    /// A 2D image that one pass draws and others read. Compute can't write it: many cards keep only such images in fewer
    /// bytes.
    pub fn target(&self, label: &str, size: [u32; 2], format: TextureFormat) -> TextureView {
        self.flat(label, size, format, TextureUsages::RENDER_ATTACHMENT)
    }

    /// A 2D image that a compute pass writes and others read.
    pub fn image(&self, label: &str, size: [u32; 2], format: TextureFormat) -> TextureView {
        self.flat(label, size, format, TextureUsages::STORAGE_BINDING)
    }

    fn flat(&self, label: &str, size: [u32; 2], format: TextureFormat, written: TextureUsages) -> TextureView {
        let usage = written | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC | TextureUsages::COPY_DST;
        self.texture(label, [size[0].max(1), size[1].max(1), 1], TextureDimension::D2, format, usage, 1).create_view(&Default::default())
    }

    /// A 3D grid that compute passes write and others read.
    pub fn grid(&self, label: &str, size: [u32; 3], format: TextureFormat) -> TextureView {
        let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC | TextureUsages::COPY_DST;
        self.texture(label, size, TextureDimension::D3, format, usage, 1).create_view(&Default::default())
    }

    pub fn upload(&self, texture: &Texture, layer: u32, bytes: &[u8], bytes_per_row: u32) {
        let size = texture.size();
        self.queue.write_texture(
            TexelCopyTextureInfo { texture, mip_level: 0, origin: Origin3d { x: 0, y: 0, z: layer }, aspect: TextureAspect::All },
            bytes,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: Some(size.height) },
            Extent3d { depth_or_array_layers: if texture.dimension() == TextureDimension::D3 { size.depth_or_array_layers } else { 1 }, ..size },
        );
    }
}

/// Draws a full-screen pass over `target`, keeping or clearing what is there.
pub fn draw_fullscreen(work: &mut Work, label: &str, target: &TextureView, keep: bool, pipeline: &RenderPipeline, groups: &[&BindGroup]) {
    let load = if keep { LoadOp::Load } else { LoadOp::Clear(Color::TRANSPARENT) };
    cover(&mut work.render(label, &[Some(color(target, load))], None), pipeline, groups);
}

/// Draws over the whole target of a pass.
pub fn cover(pass: &mut RenderPass, pipeline: &RenderPipeline, groups: &[&BindGroup]) {
    pass.set_pipeline(pipeline);
    for (i, group) in groups.iter().enumerate() {
        pass.set_bind_group(i as u32, *group, &[]);
    }
    pass.draw(0..3, 0..1);
}

fn expand(name: &str, done: &mut HashSet<String>) -> String {
    let source = crate::shaders::source(name);
    let mut out = String::with_capacity(source.len());
    for line in source.lines() {
        match line.strip_prefix("//!include ") {
            Some(file) if done.insert(file.trim().to_owned()) => out.push_str(&expand(file.trim(), done)),
            Some(_) => {}
            None => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

/// The value as a 16-bit float, rounded toward zero.
pub fn half_float(v: f32) -> u16 {
    let bits = v.clamp(-65_504.0, 65_504.0).to_bits();
    let sign = (bits >> 16 & 0x8000) as u16;
    let exponent = (bits >> 23 & 0xff) as i32 - 112;
    let size = if exponent >= 1 { (exponent as u32) << 10 | (bits >> 13) & 0x3ff } else { (v.abs() * 16_777_216.0) as u32 };
    sign | size as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_hold_their_value() {
        for (v, bits) in [(0.0, 0), (1.0, 0x3c00), (0.5, 0x3800), (-2.0, 0xc000), (65_504.0, 0x7bff), (1e9, 0x7bff), (2.0f32.powi(-24), 1)] {
            assert_eq!(half_float(v), bits, "{v}");
        }
    }
}
