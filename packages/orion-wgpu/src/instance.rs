use orion_core::{DrawItem, Matrix, Turn};

pub(crate) const VERTICES_PER_INSTANCE: u32 = 6;
pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
    6 => Float32x4, 7 => Float32x4, 8 => Float32x4
];

const GLYPH_FLAG: f32 = 1.0;
const IMAGE_FLAG: f32 = 2.0;
const PIXEL_IMAGE_FLAG: f32 = 3.0;
/// Turned, with its edges smoothed.
const TURNED: f32 = 1.0;
/// Turned, with edges that touch the next piece.
const TURNED_JOINED: f32 = 2.0;
const NONE: [f32; 4] = [0.0; 4];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Instance {
    rect: [f32; 4],
    /// Texels for glyphs and pictures, border widths for boxes.
    uv: [f32; 4],
    color: [f32; 4],
    border_color: [f32; 4],
    params: [f32; 4],
    clip: [f32; 4],
    linear: [f32; 4],
    offset: [f32; 4],
    screen_clip: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Globals {
    pub viewport: [f32; 2],
    pub atlas: [f32; 2],
}

impl Instance {
    const STILL: Self = Self {
        rect: NONE,
        uv: NONE,
        color: NONE,
        border_color: NONE,
        params: NONE,
        clip: NONE,
        linear: Matrix::IDENTITY.linear,
        offset: NONE,
        screen_clip: NONE,
    };

    pub fn from_item(
        item: &DrawItem,
        turn: Option<&Turn>,
        glyph_uv: impl Fn(&orion_core::GlyphKey) -> Option<[f32; 4]>,
        image_uv: impl Fn(&orion_core::ImageId) -> Option<[f32; 4]>,
    ) -> Option<Self> {
        let mut instance = Self::upright(item, glyph_uv, image_uv)?;
        if let Some(turn) = turn {
            let joined = matches!(item, DrawItem::Image { joined: true, .. });
            instance.params[3] = if joined { TURNED_JOINED } else { TURNED };
            instance.linear = turn.matrix.linear;
            instance.offset[..2].copy_from_slice(&turn.matrix.offset);
            instance.screen_clip = turn.clip;
        }
        Some(instance)
    }

    fn upright(
        item: &DrawItem,
        glyph_uv: impl Fn(&orion_core::GlyphKey) -> Option<[f32; 4]>,
        image_uv: impl Fn(&orion_core::ImageId) -> Option<[f32; 4]>,
    ) -> Option<Self> {
        match item {
            DrawItem::Rect {
                rect,
                color,
                radius,
                border_widths,
                border_color,
                sides,
                clip,
            } => Some(Instance {
                rect: *rect,
                uv: *border_widths,
                color: *color,
                border_color: *border_color,
                params: [*radius, f32::from(*sides), 0.0, 0.0],
                clip: *clip,
                ..Self::STILL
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
                border_color: NONE,
                params: [0.0, 0.0, GLYPH_FLAG, 0.0],
                clip: *clip,
                ..Self::STILL
            }),
            DrawItem::Image {
                rect,
                image,
                source,
                color,
                radius,
                pixelated,
                clip,
                ..
            } => image_uv(image).map(|uv| Instance {
                rect: *rect,
                uv: [uv[0] + source[0], uv[1] + source[1], source[2], source[3]],
                color: *color,
                border_color: NONE,
                params: [*radius, 0.0, image_flag(*pixelated), 0.0],
                clip: *clip,
                ..Self::STILL
            }),
        }
    }
}

fn image_flag(pixelated: bool) -> f32 {
    if pixelated {
        PIXEL_IMAGE_FLAG
    } else {
        IMAGE_FLAG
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
