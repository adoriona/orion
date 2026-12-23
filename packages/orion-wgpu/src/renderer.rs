use orion_core::{DisplayList, GlyphKey, ImageId, Ui};
use wgpu::util::DeviceExt;

use crate::atlas::{ATLAS_SIZE, Atlas, GLYPHS, IMAGES};
use crate::instance::{Globals, Instance, VERTICES_PER_INSTANCE, instance_buffer};
use crate::labels;
use crate::pipeline::{bind_group, bind_group_layout, render_pipeline};

const INITIAL_CAPACITY: usize = 1024;

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    atlas: Atlas<GlyphKey>,
    images: Atlas<ImageId>,
    instances: wgpu::Buffer,
    capacity: usize,
    count: u32,
    scratch: Vec<Instance>,
}

fn globals_for(width: u32, height: u32) -> Globals {
    Globals {
        viewport: [width.max(1) as f32, height.max(1) as f32],
        atlas: [ATLAS_SIZE as f32; 2],
    }
}

impl Renderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = bind_group_layout(device);
        let globals = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(labels::GLOBALS),
            contents: bytemuck::bytes_of(&globals_for(1, 1)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let atlas = Atlas::new(device, &GLYPHS);
        let images = Atlas::new(device, &IMAGES);
        Self {
            pipeline: render_pipeline(device, &layout, format),
            bind_group: bind_group(device, &layout, &globals, &atlas.texture, &images.texture),
            globals,
            atlas,
            images,
            instances: instance_buffer(device, INITIAL_CAPACITY),
            capacity: INITIAL_CAPACITY,
            count: 0,
            scratch: Vec::new(),
        }
    }

    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, ui: &mut Ui) {
        for glyph in ui.take_glyph_uploads() {
            self.atlas
                .upload(queue, glyph.key, glyph.width, glyph.height, &glyph.data);
        }
        for image in ui.take_image_uploads() {
            self.images
                .upload(queue, image.id, image.width, image.height, &image.data);
        }
        self.prepare_list(device, queue, ui.display_list());
    }

    pub fn prepare_list(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, list: &DisplayList) {
        let (atlas, images) = (&self.atlas, &self.images);
        self.scratch.clear();
        self.scratch
            .extend(list.placed().filter_map(|(item, turn)| {
                Instance::from_item(item, turn, |k| atlas.slot(k), |id| images.slot(id))
            }));
        if self.scratch.len() > self.capacity {
            self.capacity = self.scratch.len().next_power_of_two();
            self.instances = instance_buffer(device, self.capacity);
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&self.scratch));
        let globals = globals_for(list.width, list.height);
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
        self.count = self.scratch.len() as u32;
    }

    pub fn render(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.count == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.instances.slice(..));
        pass.draw(0..VERTICES_PER_INSTANCE, 0..self.count);
    }

    pub fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        clear: wgpu::Color,
    ) {
        let descriptor = wgpu::CommandEncoderDescriptor {
            label: Some(labels::FRAME),
        };
        let mut encoder = device.create_command_encoder(&descriptor);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(labels::UI_PASS),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.render(&mut pass);
        drop(pass);
        queue.submit([encoder.finish()]);
    }

    pub fn instance_count(&self) -> u32 {
        self.count
    }
}
