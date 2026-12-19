use taffy::Display;

use crate::Viewport;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::layout::{Layout, is_text_run};
use crate::style::TextAlign;
use crate::text::Fonts;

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
    },
    Glyph {
        rect: [f32; 4],
        key: GlyphKey,
        color: [f32; 4],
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

pub(crate) fn build(
    doc: &Document,
    layout: &Layout,
    fonts: &mut Fonts,
    viewport: Viewport,
    out: &mut DisplayList,
) {
    out.items.clear();
    out.width = (viewport.width * viewport.scale).round() as u32;
    out.height = (viewport.height * viewport.scale).round() as u32;
    paint_node(
        doc,
        layout,
        fonts,
        viewport.scale,
        doc.root(),
        [0.0, 0.0],
        1.0,
        out,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_node(
    doc: &Document,
    layout: &Layout,
    fonts: &mut Fonts,
    scale: f32,
    key: NodeKey,
    origin: [f32; 2],
    opacity: f32,
    out: &mut DisplayList,
) {
    let node = doc.get(key);
    let style = &node.style;
    if style.layout.display == Display::None {
        return;
    }
    let local = layout.local_box(doc, key);
    let x = origin[0] + local[0];
    let y = origin[1] + local[1];
    let opacity = opacity * style.opacity;
    let phys = [x * scale, y * scale, local[2] * scale, local[3] * scale];

    let is_text = matches!(node.kind, NodeKind::Text(_));
    if !is_text {
        let border = layout.border(doc, key);
        if style.background[3] > 0.0 || (border > 0.0 && style.border_color[3] > 0.0) {
            out.items.push(DrawItem::Rect {
                rect: phys,
                color: faded(style.background, opacity),
                radius: style.border_radius * scale,
                border_width: border * scale,
                border_color: faded(style.border_color, opacity),
            });
        }
    }

    if is_text || is_text_run(doc, key) {
        let text_box = layout.text_box(doc, key);
        let content_x = x + text_box[0];
        let content_y = y + text_box[1];
        let content_w = text_box[2];
        let text = doc.text_content(key);
        let text_layout = fonts.layout(
            &text,
            style.font_size,
            style.line_height,
            Some(content_w + 0.5),
        );
        let size = (style.font_size * scale).round().max(1.0) as u16;
        let color = faded(style.color, opacity);
        for (i, line) in text_layout.lines.iter().enumerate() {
            let offset = match style.text_align {
                TextAlign::Left => 0.0,
                TextAlign::Center => (content_w - line.width) / 2.0,
                TextAlign::Right => content_w - line.width,
            };
            let baseline =
                ((content_y + i as f32 * text_layout.line_height + text_layout.baseline) * scale)
                    .round();
            for &(glyph, gx) in &line.glyphs {
                let key = GlyphKey {
                    font: 0,
                    glyph,
                    size,
                };
                let info = fonts.glyph(key);
                if info.width == 0 || info.height == 0 {
                    continue;
                }
                let px = ((content_x + offset + gx) * scale).round() + info.xmin as f32;
                let py = baseline - info.ymin as f32 - info.height as f32;
                out.items.push(DrawItem::Glyph {
                    rect: [px, py, info.width as f32, info.height as f32],
                    key,
                    color,
                });
            }
        }
        return;
    }

    for &child in &node.children {
        paint_node(doc, layout, fonts, scale, child, [x, y], opacity, out);
    }
}
