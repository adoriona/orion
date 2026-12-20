use orion_wgpu::Renderer;

use crate::bundle::Bundle;
use crate::gpu::CLEAR;

const FRAME_LABEL: &str = "orion-demo frame";
const PASS_LABEL: &str = "orion-demo layers";

pub struct Layers {
    app: Renderer,
    overlay: Renderer,
}

impl Layers {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self {
            app: Renderer::new(device, format),
            overlay: Renderer::new(device, format),
        }
    }

    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bundle: &mut Bundle) {
        self.app.prepare(device, queue, &mut bundle.runtime.ui);
        if let Some(ui) = bundle.overlay.as_mut() {
            self.overlay.prepare(device, queue, ui);
        }
    }

    pub fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        bundle: &Bundle,
    ) {
        let descriptor = wgpu::CommandEncoderDescriptor {
            label: Some(FRAME_LABEL),
        };
        let mut encoder = device.create_command_encoder(&descriptor);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(PASS_LABEL),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.app.render(&mut pass);
        if bundle.overlay.is_some() {
            self.overlay.render(&mut pass);
        }
        drop(pass);
        queue.submit([encoder.finish()]);
    }
}
