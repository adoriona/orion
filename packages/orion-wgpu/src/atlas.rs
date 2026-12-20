use std::collections::HashMap;
use std::hash::Hash;

use crate::labels;

pub(crate) const ATLAS_SIZE: u32 = 2048;
const PADDING: u32 = 1;

pub(crate) struct AtlasKind {
    label: &'static str,
    format: wgpu::TextureFormat,
    bytes_per_pixel: u32,
}

pub(crate) const GLYPHS: AtlasKind = AtlasKind {
    label: labels::ATLAS,
    format: wgpu::TextureFormat::R8Unorm,
    bytes_per_pixel: 1,
};

pub(crate) const IMAGES: AtlasKind = AtlasKind {
    label: labels::IMAGE_ATLAS,
    format: wgpu::TextureFormat::Rgba8Unorm,
    bytes_per_pixel: 4,
};

pub(crate) struct Atlas<K> {
    pub texture: wgpu::Texture,
    bytes_per_pixel: u32,
    slots: HashMap<K, [f32; 4]>,
    cursor: [u32; 2],
    row_height: u32,
}

impl<K: Eq + Hash + Copy> Atlas<K> {
    pub fn new(device: &wgpu::Device, kind: &AtlasKind) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(kind.label),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: kind.format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Self {
            texture,
            bytes_per_pixel: kind.bytes_per_pixel,
            slots: HashMap::new(),
            cursor: [PADDING, PADDING],
            row_height: 0,
        }
    }

    pub fn slot(&self, key: &K) -> Option<[f32; 4]> {
        self.slots.get(key).copied()
    }

    pub fn upload(&mut self, queue: &wgpu::Queue, key: K, width: u32, height: u32, data: &[u8]) {
        let reused = self
            .slots
            .get(&key)
            .filter(|s| s[2] == width as f32 && s[3] == height as f32)
            .map(|s| [s[0] as u32, s[1] as u32]);
        let Some([x, y]) = reused.or_else(|| self.place(width, height)) else {
            return;
        };
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * self.bytes_per_pixel),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let slot = [x as f32, y as f32, width as f32, height as f32];
        self.slots.insert(key, slot);
    }

    fn place(&mut self, width: u32, height: u32) -> Option<[u32; 2]> {
        if self.cursor[0] + width + PADDING > ATLAS_SIZE {
            self.cursor = [PADDING, self.cursor[1] + self.row_height + PADDING];
            self.row_height = 0;
        }
        if self.cursor[1] + height + PADDING > ATLAS_SIZE {
            return None;
        }
        let origin = self.cursor;
        self.cursor[0] += width + PADDING;
        self.row_height = self.row_height.max(height);
        Some(origin)
    }
}
