use orion_core::DrawItem;

pub(crate) const VERTICES_PER_INSTANCE: u32 = 6;
pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4
];

const GLYPH_FLAG: f32 = 1.0;
const IMAGE_FLAG: f32 = 2.0;
const NO_COLOR: [f32; 4] = [0.0; 4];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Instance {
    rect: [f32; 4],
    uv: [f32; 4],
    color: [f32; 4],
    border_color: [f32; 4],
    params: [f32; 4],
    clip: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Globals {
    pub viewport: [f32; 2],
    pub atlas: [f32; 2],
}

impl Instance {
    pub fn from_item(
        item: &DrawItem,
        glyph_uv: impl Fn(&orion_core::GlyphKey) -> Option<[f32; 4]>,
        image_uv: impl Fn(&orion_core::ImageId) -> Option<[f32; 4]>,
    ) -> Option<Self> {
        match item {
            DrawItem::Rect {
                rect,
                color,
                radius,
                border_width,
                border_color,
                clip,
            } => Some(Instance {
                rect: *rect,
                uv: NO_COLOR,
                color: *color,
                border_color: *border_color,
                params: [*radius, *border_width, 0.0, 0.0],
                clip: *clip,
            }),
            DrawItem::Glyph {
                rect,
                key,
                color,
                clip,
            } => glyph_uv(key).map(|uv| Instance {
                rect: *rect,
                uv,
                color: *color,
                border_color: NO_COLOR,
                params: [0.0, 0.0, GLYPH_FLAG, 0.0],
                clip: *clip,
            }),
            DrawItem::Image {
                rect,
                image,
                opacity,
                radius,
                clip,
            } => image_uv(image).map(|uv| Instance {
                rect: *rect,
                uv,
                color: [1.0, 1.0, 1.0, *opacity],
                border_color: NO_COLOR,
                params: [*radius, 0.0, IMAGE_FLAG, 0.0],
                clip: *clip,
            }),
        }
    }
}

pub(crate) fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(crate::labels::INSTANCES),
        size: (capacity * std::mem::size_of::<Instance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
