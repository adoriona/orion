mod border_image;
mod field;
mod image;

use taffy::{Display, Overflow};

use crate::Viewport;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::images::{ImageId, Images};
use crate::layout::{Layout, is_text_run, text_style};
use crate::style::{ComputedStyle, TextAlign};
use crate::text::Direction;
use crate::text::{Fonts, TextLine};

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

#[derive(Debug, Clone, PartialEq)]
pub enum DrawItem {
    Rect {
        rect: [f32; 4],
        color: [f32; 4],
        radius: f32,
        border_width: f32,
        border_color: [f32; 4],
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

fn align_offset(style: &ComputedStyle, free: f32) -> f32 {
    let rtl = style.direction == Direction::Rtl;
    match style.text_align {
        TextAlign::Center => free / 2.0,
        TextAlign::Left => 0.0,
        TextAlign::Right => free,
        TextAlign::Start if rtl => free,
        TextAlign::End if !rtl => free,
        TextAlign::Start | TextAlign::End => 0.0,
    }
}

fn faded(mut c: [f32; 4], opacity: f32) -> [f32; 4] {
    c[3] *= opacity;
    c
}

struct Painter<'a> {
    doc: &'a Document,
    images: &'a Images,
    layout: &'a Layout,
    fonts: &'a mut Fonts,
    field: Option<Field>,
    scale: f32,
    out: &'a mut DisplayList,
}

#[derive(Clone, Copy)]
struct Frame {
    origin: [f32; 2],
    opacity: f32,
    clip: [f32; 4],
}

fn intersect(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = (a[0] + a[2]).min(b[0] + b[2]);
    let y1 = (a[1] + a[3]).min(b[1] + b[3]);
    [x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)]
}

fn visible(rect: [f32; 4], clip: [f32; 4]) -> bool {
    rect[0] < clip[0] + clip[2]
        && rect[1] < clip[1] + clip[3]
        && rect[0] + rect[2] > clip[0]
        && rect[1] + rect[3] > clip[1]
}

pub(crate) fn build(
    doc: &Document,
    images: &Images,
    layout: &Layout,
    fonts: &mut Fonts,
    field: Option<Field>,
    viewport: Viewport,
    out: &mut DisplayList,
) {
    out.items.clear();
    out.width = (viewport.width * viewport.scale).round() as u32;
    out.height = (viewport.height * viewport.scale).round() as u32;
    let frame = Frame {
        origin: [0.0, 0.0],
        opacity: 1.0,
        clip: [0.0, 0.0, out.width as f32, out.height as f32],
    };
    let mut painter = Painter {
        doc,
        images,
        layout,
        fonts,
        field,
        scale: viewport.scale,
        out,
    };
    painter.node(doc.root(), frame);
}

impl Painter<'_> {
    fn node(&mut self, key: NodeKey, parent: Frame) {
        let node = self.doc.get(key);
        let style = &node.style;
        if style.layout.display == Display::None {
            return;
        }
        let local = self.layout.local_box(self.doc, key);
        let shift = style.shift([local[2], local[3]]);
        let x = parent.origin[0] + local[0] + shift[0];
        let y = parent.origin[1] + local[1] + shift[1];
        let scale = self.scale;
        let phys = [x * scale, y * scale, local[2] * scale, local[3] * scale];
        let frame = Frame {
            origin: [x, y],
            opacity: parent.opacity * style.opacity,
            clip: parent.clip,
        };
        let is_text = matches!(node.kind, NodeKind::Text(_));
        if !is_text && visible(phys, frame.clip) {
            self.background(key, phys, frame);
            self.image(key, [x, y], frame);
            self.field(key, [x, y], frame);
        }
        if is_text || is_text_run(self.doc, key) {
            self.text(key, frame);
            return;
        }
        let border = self.layout.border(self.doc, key);
        let clip = if clips(style) {
            let inset = border * scale;
            let inner = [
                phys[0] + inset,
                phys[1] + inset,
                phys[2] - 2.0 * inset,
                phys[3] - 2.0 * inset,
            ];
            intersect(frame.clip, inner)
        } else {
            frame.clip
        };
        if clip[2] <= 0.0 || clip[3] <= 0.0 {
            return;
        }
        let child_frame = Frame {
            origin: [x - node.scroll[0], y - node.scroll[1]],
            clip,
            ..frame
        };
        for &child in &node.children {
            self.node(child, child_frame);
        }
    }

    fn background(&mut self, key: NodeKey, phys: [f32; 4], frame: Frame) {
        let style = &self.doc.get(key).style;
        let border = self.layout.border(self.doc, key);
        let framed = self.has_border_image(style);
        if style.background[3] > 0.0 || (!framed && border > 0.0 && style.border_color[3] > 0.0) {
            self.out.items.push(DrawItem::Rect {
                rect: phys,
                color: faded(style.background, frame.opacity),
                radius: style.border_radius * self.scale,
                border_width: if framed { 0.0 } else { border * self.scale },
                border_color: faded(style.border_color, frame.opacity),
                clip: frame.clip,
            });
        }
        self.border_image(key, phys, frame);
    }

    fn text(&mut self, key: NodeKey, frame: Frame) {
        let style = &self.doc.get(key).style;
        let text_box = self.layout.text_box(self.doc, key);
        let content_x = frame.origin[0] + text_box[0];
        let content_y = frame.origin[1] + text_box[1];
        let content_w = text_box[2];
        let scale = self.scale;
        let bounds = [
            content_x * scale,
            content_y * scale,
            content_w * scale,
            text_box[3] * scale,
        ];
        if !visible(bounds, frame.clip) {
            return;
        }
        let text = self.doc.text_content(key);
        let text_layout = self
            .fonts
            .layout(&text, &text_style(style), Some(content_w + 0.5));
        let size = (style.font_size * scale).round().max(1.0) as u16;
        let color = faded(style.color, frame.opacity);
        for (i, line) in text_layout.lines.iter().enumerate() {
            let offset = align_offset(style, content_w - line.width);
            let baseline =
                ((content_y + i as f32 * text_layout.line_height + text_layout.baseline) * scale)
                    .round();
            self.line(
                line,
                [content_x + offset, baseline],
                size,
                color,
                frame.clip,
            );
        }
    }

    /// Glyphs of one line from `origin` (logical x, physical baseline y).
    fn line(
        &mut self,
        line: &TextLine,
        origin: [f32; 2],
        size: u16,
        color: [f32; 4],
        clip: [f32; 4],
    ) {
        let scale = self.scale;
        for placed in &line.glyphs {
            let key = GlyphKey {
                font: placed.font,
                glyph: placed.glyph,
                size,
            };
            let info = self.fonts.glyph(key);
            if info.width == 0 || info.height == 0 {
                continue;
            }
            let px = ((origin[0] + placed.x) * scale).round() + info.xmin as f32;
            let py = (origin[1] + placed.y * scale).round() - info.ymin as f32 - info.height as f32;
            self.out.items.push(DrawItem::Glyph {
                rect: [px, py, info.width as f32, info.height as f32],
                key,
                color,
                clip,
            });
        }
    }
}

fn clips(style: &ComputedStyle) -> bool {
    let overflow = style.layout.overflow;
    overflow.x != Overflow::Visible || overflow.y != Overflow::Visible
}
