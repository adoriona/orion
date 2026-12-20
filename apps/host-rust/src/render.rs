use std::path::Path;

use orion_js::UiRuntime;
use orion_wgpu::{OFFSCREEN_FORMAT, Offscreen, Renderer};

use crate::messages;

/// One device and renderer for every shot: glyph masks are uploaded once, so the renderer that
/// received them has to be the one that draws later frames.
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    offscreen: Offscreen,
}

impl Gpu {
    pub fn new(width: u32, height: u32) -> Self {
        let descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        let instance = wgpu::Instance::new(descriptor);
        let options = wgpu::RequestAdapterOptions::default();
        let adapter =
            pollster::block_on(instance.request_adapter(&options)).expect(messages::NO_ADAPTER);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect(messages::NO_DEVICE);
        let renderer = Renderer::new(&device, OFFSCREEN_FORMAT);
        let offscreen = Offscreen::new(&device, width, height);
        Self {
            device,
            queue,
            renderer,
            offscreen,
        }
    }

    pub fn write_png(&mut self, runtime: &mut UiRuntime, path: &Path) {
        self.renderer
            .prepare(&self.device, &self.queue, &mut runtime.ui);
        self.renderer.draw(
            &self.device,
            &self.queue,
            &self.offscreen.view,
            wgpu::Color::BLACK,
        );
        let rgba = self.offscreen.read_rgba(&self.device, &self.queue);
        let (width, height) = self.offscreen.size();
        let file = std::fs::File::create(path).expect(messages::NO_PNG);
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&rgba))
            .expect(messages::NO_PNG);
    }
}
