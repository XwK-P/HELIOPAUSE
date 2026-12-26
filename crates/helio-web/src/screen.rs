//! The canvas and the graphics device behind it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use helio_render::gpu::Gpu;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::*;

use crate::error;

pub struct Screen {
    pub gpu: Gpu,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    lost: Arc<AtomicBool>,
}

impl Screen {
    pub async fn open(canvas: HtmlCanvasElement) -> Result<Screen, JsError> {
        let instance = Instance::new(InstanceDescriptor { backends: Backends::BROWSER_WEBGPU, ..InstanceDescriptor::new_without_display_handle() });
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas.clone()))?;
        let options = RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: Some(&surface), ..Default::default() };
        let adapter = instance.request_adapter(&options).await?;
        let descriptor = DeviceDescriptor {
            label: Some("HELIOPAUSE"),
            required_features: adapter.features() & Features::TIMESTAMP_QUERY,
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = adapter.request_device(&descriptor).await?;
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| error(&e.to_string())));
        let lost = Arc::new(AtomicBool::new(false));
        let mark = lost.clone();
        device.set_device_lost_callback(move |reason, message| {
            mark.store(true, Ordering::Relaxed);
            error(&format!("The graphics card was lost ({reason:?}): {message}"));
        });
        let mut config =
            surface.get_default_config(&adapter, canvas.width().max(8), canvas.height().max(8)).ok_or_else(|| JsError::new("The canvas can't be drawn to"))?;
        // The renderer writes light, and the display wants it encoded.
        config.view_formats = vec![config.format.add_srgb_suffix()];
        surface.configure(&device, &config);
        Ok(Screen { gpu: Gpu { device, queue }, surface, config, lost })
    }

    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    pub fn format(&self) -> TextureFormat {
        self.config.format.add_srgb_suffix()
    }

    pub fn resize(&mut self, [width, height]: [u32; 2]) {
        if [self.config.width, self.config.height] != [width, height] {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.gpu.device, &self.config);
        }
    }

    pub fn next(&self) -> Option<TextureView> {
        let (CurrentSurfaceTexture::Success(texture) | CurrentSurfaceTexture::Suboptimal(texture)) = self.surface.get_current_texture() else {
            return None;
        };
        Some(texture.texture.create_view(&TextureViewDescriptor { format: Some(self.format()), ..Default::default() }))
    }
}
