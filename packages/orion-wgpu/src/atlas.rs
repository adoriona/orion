use std::collections::HashMap;

use orion_core::{GlyphKey, GlyphUpload};

use crate::labels;

pub(crate) const ATLAS_SIZE: u32 = 2048;
const GLYPH_PADDING: u32 = 1;

pub(crate) struct Atlas {
    pub texture: wgpu::Texture,
    slots: HashMap<GlyphKey, [f32; 4]>,
    cursor: [u32; 2],
    row_height: u32,
}

impl Atlas {
    pub fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(labels::ATLAS),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let start = [GLYPH_PADDING, GLYPH_PADDING];
        Self {
            texture,
            slots: HashMap::new(),
            cursor: start,
            row_height: 0,
        }
    }

    pub fn slot(&self, key: &GlyphKey) -> Option<[f32; 4]> {
        self.slots.get(key).copied()
    }

    pub fn upload(&mut self, queue: &wgpu::Queue, glyph: &GlyphUpload) {
        let Some([x, y]) = self.place(glyph.width, glyph.height) else {
            return;
        };
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &glyph.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(glyph.width),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: glyph.width,
                height: glyph.height,
                depth_or_array_layers: 1,
            },
        );
        let slot = [x as f32, y as f32, glyph.width as f32, glyph.height as f32];
        self.slots.insert(glyph.key, slot);
    }

    fn place(&mut self, width: u32, height: u32) -> Option<[u32; 2]> {
        if self.cursor[0] + width + GLYPH_PADDING > ATLAS_SIZE {
            self.cursor = [
                GLYPH_PADDING,
                self.cursor[1] + self.row_height + GLYPH_PADDING,
            ];
            self.row_height = 0;
        }
        if self.cursor[1] + height + GLYPH_PADDING > ATLAS_SIZE {
            return None;
        }
        let origin = self.cursor;
        self.cursor[0] += width + GLYPH_PADDING;
        self.row_height = self.row_height.max(height);
        Some(origin)
    }
}
