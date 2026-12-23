use std::ops::Range;

use taffy::{Display, Overflow};

use super::{DrawItem, Frame, GlyphKey, Painter, faded};
use crate::dom::{Node, NodeKey};
use crate::geometry::overlap;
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
    pub(super) fn text(&mut self, key: NodeKey, frame: &Frame) {
        let doc = self.walk.doc;
        let node = doc.get(key);
        let style = &node.style;
        let text_box = self.walk.layout.text_box(doc, key);
        let [content_x, content_y, content_w, _] = text_box;
        if !overlap(frame.rect(text_box), frame.clip) {
            return;
        }
        let text = doc.text_content(key);
        let layout = self
            .fonts
            .layout(&text, &text_style(style), Some(content_w + LAYOUT_SLACK));
        let color = faded(style.color, frame.opacity);
        let ink = &Ink::new(style.font_size, color, frame);
        let cut = cuts_text(node) && is_text_run(doc, key);
        for (i, line) in layout.lines.iter().enumerate() {
            let free = content_w - line.width;
            let offset = align_offset(style, free);
            let top = content_y + i as f32 * layout.line_height;
            let origin = [content_x + offset, top + layout.baseline];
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
        ink: &Ink,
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

    /// Glyphs of one line; `origin` is its start and baseline, in the coordinates of the box.
    pub(super) fn line(&mut self, glyphs: &[PlacedGlyph], origin: [f32; 2], ink: &Ink) {
        let Ink { frame, stretch, .. } = ink;
        let stretch = *stretch;
        let [left, baseline, ..] = frame.rect([origin[0], origin[1], 0.0, 0.0]);
        let snap = |v: f32| if ink.crisp { v.round() } else { v };
        let baseline = snap(baseline);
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
            let size = [info.width, info.height].map(|side| side as f32 * stretch);
            let x = snap(left + placed.x * frame.scale) + info.xmin as f32 * stretch;
            let y = snap(baseline + placed.y * frame.scale) - info.ymin as f32 * stretch;
            self.out.items.push(DrawItem::Glyph {
                rect: [x, y - size[1], size[0], size[1]],
                key,
                color: ink.color,
                clip: frame.clip,
            });
        }
    }
}

/// What every glyph of a text shares.
pub(super) struct Ink {
    size: u16,
    color: [f32; 4],
    frame: Frame,
    /// Pixels per pixel of the glyph as it was rasterised.
    stretch: f32,
    /// Glyphs fall on whole pixels.
    crisp: bool,
}

impl Ink {
    pub fn new(font_size: f32, color: [f32; 4], frame: &Frame) -> Self {
        let stretch = frame.scale / frame.glyph_scale;
        Self {
            size: (font_size * frame.glyph_scale).round().max(1.0) as u16,
            color,
            frame: frame.clone(),
            stretch,
            crisp: frame.space.is_none() && stretch == 1.0,
        }
    }
}
