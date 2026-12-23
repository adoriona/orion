use std::ops::Range;

use taffy::{Display, Overflow};

use super::{DrawItem, Frame, GlyphKey, Painter, faded, visible};
use crate::dom::{Node, NodeKey};
use crate::layout::{is_text_run, text_style};
use crate::style::{ComputedStyle, TextAlign, TextOverflow};
use crate::text::{Direction, PlacedGlyph, TextLine};

const ELLIPSIS: &str = "\u{2026}";
const LAYOUT_SLACK: f32 = 0.5;

fn align_offset(style: &ComputedStyle, free: f32) -> f32 {
    let rtl = style.direction == Direction::Rtl;
    if free < 0.0 {
        return if rtl { free } else { 0.0 };
    }
    match style.text_align {
        TextAlign::Center => free / 2.0,
        TextAlign::Left => 0.0,
        TextAlign::Right => free,
        TextAlign::Start if rtl => free,
        TextAlign::End if !rtl => free,
        TextAlign::Start | TextAlign::End => 0.0,
    }
}

fn cuts_text(node: &Node) -> bool {
    let layout = &node.style.layout;
    node.style.text_overflow == TextOverflow::Ellipsis
        && layout.overflow.x != Overflow::Visible
        && layout.display == Display::Block
}

/// The glyphs that fit in `room`, from the side where the line starts. One always stays.
fn fitting(line: &TextLine, room: f32, rtl: bool) -> Range<usize> {
    let glyphs = &line.glyphs;
    let count = glyphs.len();
    if rtl {
        let first = glyphs.partition_point(|glyph| glyph.x < line.width - room);
        return first.min(count.saturating_sub(1))..count;
    }
    let ends = glyphs.iter().skip(1).map(|glyph| glyph.x);
    let fit = ends.chain([line.width]).take_while(|&end| end <= room);
    0..fit.count().max(1).min(count)
}

impl Painter<'_> {
    pub(super) fn text(&mut self, key: NodeKey, frame: Frame) {
        let doc = self.walk.doc;
        let node = doc.get(key);
        let style = &node.style;
        let text_box = self.walk.layout.text_box(doc, key);
        let content_x = frame.origin[0] + text_box[0];
        let content_y = frame.origin[1] + text_box[1];
        let content_w = text_box[2];
        let scale = self.walk.scale;
        let bounds = [content_x, content_y, content_w, text_box[3]].map(|v| v * scale);
        if !visible(bounds, frame.clip) {
            return;
        }
        let text = doc.text_content(key);
        let layout = self
            .fonts
            .layout(&text, &text_style(style), Some(content_w + LAYOUT_SLACK));
        let ink = Ink {
            size: glyph_size(style.font_size, scale),
            color: faded(style.color, frame.opacity),
            clip: frame.clip,
        };
        let cut = cuts_text(node) && is_text_run(doc, key);
        for (i, line) in layout.lines.iter().enumerate() {
            let free = content_w - line.width;
            let offset = align_offset(style, free);
            let top = content_y + i as f32 * layout.line_height;
            let origin = [
                content_x + offset,
                ((top + layout.baseline) * scale).round(),
            ];
            if cut && free < -LAYOUT_SLACK {
                self.cut_line(line, style, content_w, origin, ink);
            } else {
                self.line(&line.glyphs, origin, ink);
            }
        }
    }

    fn cut_line(
        &mut self,
        line: &TextLine,
        style: &ComputedStyle,
        width: f32,
        origin: [f32; 2],
        ink: Ink,
    ) {
        let mark = self.fonts.layout(ELLIPSIS, &text_style(style), None);
        let rtl = style.direction == Direction::Rtl;
        let kept = fitting(line, width - mark.width, rtl);
        let end = line.glyphs.get(kept.end).map_or(line.width, |next| next.x);
        let start = line.glyphs.get(kept.start).map_or(0.0, |first| first.x);
        let at = if rtl { start - mark.width } else { end };
        self.line(&line.glyphs[kept], origin, ink);
        if let Some(mark) = mark.lines.first() {
            self.line(&mark.glyphs, [origin[0] + at, origin[1]], ink);
        }
    }

    /// Glyphs of one line from `origin` (logical x, physical baseline y).
    pub(super) fn line(&mut self, glyphs: &[PlacedGlyph], origin: [f32; 2], ink: Ink) {
        let scale = self.walk.scale;
        for placed in glyphs {
            let key = GlyphKey {
                font: placed.font,
                glyph: placed.glyph,
                size: ink.size,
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
                color: ink.color,
                clip: ink.clip,
            });
        }
    }
}

/// What every glyph of a text shares.
#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub size: u16,
    pub color: [f32; 4],
    pub clip: [f32; 4],
}

pub(super) fn glyph_size(font_size: f32, scale: f32) -> u16 {
    (font_size * scale).round().max(1.0) as u16
}
