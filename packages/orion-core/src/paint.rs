mod background;
mod border_image;
mod field;
mod image;
mod text;

use crate::Viewport;
use crate::dom::{NodeKey, NodeKind};
use crate::images::{ImageId, Images};
use crate::layout::is_text_run;
use crate::stacking::{Frame, Walk};
use crate::text::Fonts;

pub(crate) use field::Field;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub font: u16,
    pub glyph: u16,
    pub size: u16,
}

#[derive(Debug, Clone)]
pub struct GlyphUpload {
    pub key: GlyphKey,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

pub const ALL_SIDES: u8 = 0b1111;

#[derive(Debug, Clone, PartialEq)]
pub enum DrawItem {
    Rect {
        rect: [f32; 4],
        color: [f32; 4],
        radius: f32,
        /// Top, right, bottom, left.
        border_widths: [f32; 4],
        border_color: [f32; 4],
        /// The sides this item draws, one bit each in the same order; they meet at a slant.
        sides: u8,
        clip: [f32; 4],
    },
    Glyph {
        rect: [f32; 4],
        key: GlyphKey,
        color: [f32; 4],
        clip: [f32; 4],
    },
    Image {
        rect: [f32; 4],
        image: ImageId,
        /// The piece of the picture to stretch over `rect`, in its pixels.
        source: [f32; 4],
        /// Multiplies the picture: its tint, and how opaque it is.
        color: [f32; 4],
        radius: f32,
        clip: [f32; 4],
    },
}

#[derive(Debug, Clone, Default)]
pub struct DisplayList {
    pub items: Vec<DrawItem>,
    pub width: u32,
    pub height: u32,
}

fn faded(mut c: [f32; 4], opacity: f32) -> [f32; 4] {
    c[3] *= opacity;
    c
}

struct Painter<'a> {
    walk: Walk<'a>,
    images: &'a Images,
    fonts: &'a mut Fonts,
    field: Option<Field>,
    out: &'a mut DisplayList,
}

fn visible(rect: [f32; 4], clip: [f32; 4]) -> bool {
    rect[0] < clip[0] + clip[2]
        && rect[1] < clip[1] + clip[3]
        && rect[0] + rect[2] > clip[0]
        && rect[1] + rect[3] > clip[1]
}

pub(crate) fn build(
    walk: Walk,
    images: &Images,
    fonts: &mut Fonts,
    field: Option<Field>,
    viewport: Viewport,
    out: &mut DisplayList,
) {
    out.items.clear();
    out.width = (viewport.width * viewport.scale).round() as u32;
    out.height = (viewport.height * viewport.scale).round() as u32;
    let frame = Frame::new(out.width as f32, out.height as f32);
    let mut painter = Painter {
        walk,
        images,
        fonts,
        field,
        out,
    };
    painter.node(walk.doc.root(), frame);
}

impl Painter<'_> {
    fn node(&mut self, key: NodeKey, parent: Frame) {
        let walk = self.walk;
        let Some((frame, rect)) = walk.place(key, parent) else {
            return;
        };
        let node = walk.doc.get(key);
        if matches!(node.kind, NodeKind::Text(_)) {
            self.text(key, frame);
            return;
        }
        if visible(rect, frame.clip) {
            self.background(key, rect, frame);
            self.image(key, frame);
            self.field(key, frame);
        }
        let Some(inner) = walk.inside(key, frame, rect) else {
            return;
        };
        if is_text_run(walk.doc, key) {
            self.text(key, inner);
            return;
        }
        let layers = walk.layers(key, inner);
        for layer in &layers.behind {
            self.node(layer.key, layer.parent);
        }
        for &child in node.children.iter().filter(|&&c| walk.in_tree_order(c)) {
            self.node(child, inner);
        }
        for layer in &layers.front {
            self.node(layer.key, layer.parent);
        }
    }
}
