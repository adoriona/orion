use std::collections::HashMap;

use crate::error::Error;
use crate::messages;
use crate::paint::{GlyphKey, GlyphUpload};

#[derive(Debug, Clone, Copy)]
pub(crate) struct GlyphInfo {
    pub width: u32,
    pub height: u32,
    pub xmin: i32,
    pub ymin: i32,
}

#[derive(Debug, Default)]
pub(crate) struct TextLine {
    pub glyphs: Vec<(u16, f32)>,
    pub width: f32,
}

#[derive(Debug, Default)]
pub(crate) struct TextLayout {
    pub lines: Vec<TextLine>,
    pub width: f32,
    pub line_height: f32,
    pub baseline: f32,
}

impl TextLayout {
    pub fn height(&self) -> f32 {
        self.lines.len() as f32 * self.line_height
    }
}

#[derive(Default)]
pub(crate) struct Fonts {
    fonts: Vec<fontdue::Font>,
    glyphs: HashMap<GlyphKey, GlyphInfo>,
    uploads: Vec<GlyphUpload>,
}

impl Fonts {
    pub fn add(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(|e| Error::new(messages::bad_font(e)))?;
        self.fonts.push(font);
        Ok(())
    }

    pub fn layout(
        &self,
        text: &str,
        size: f32,
        line_height: f32,
        max_width: Option<f32>,
    ) -> TextLayout {
        let Some(font) = self.fonts.first() else {
            return TextLayout::default();
        };
        let line_box = size * line_height;
        let baseline = match font.horizontal_line_metrics(size) {
            Some(m) => (line_box - (m.ascent - m.descent)) / 2.0 + m.ascent,
            None => size,
        };
        let mut layout = TextLayout {
            line_height: line_box,
            baseline,
            ..Default::default()
        };
        let space = font.lookup_glyph_index(' ');
        let space_advance = font.metrics_indexed(space, size).advance_width;
        let mut line = TextLine::default();
        for word in text.split_whitespace() {
            let mut glyphs = Vec::new();
            let mut pen = 0.0;
            let mut prev = None;
            for c in word.chars() {
                let index = font.lookup_glyph_index(c);
                if let Some(p) = prev {
                    pen += font.horizontal_kern_indexed(p, index, size).unwrap_or(0.0);
                }
                glyphs.push((index, pen));
                pen += font.metrics_indexed(index, size).advance_width;
                prev = Some(index);
            }
            let start = if line.glyphs.is_empty() {
                0.0
            } else {
                line.width + space_advance
            };
            if !line.glyphs.is_empty() && max_width.is_some_and(|max| start + pen > max + 0.01) {
                layout.lines.push(std::mem::take(&mut line));
                line.glyphs.extend(glyphs);
                line.width = pen;
            } else {
                line.glyphs
                    .extend(glyphs.into_iter().map(|(g, x)| (g, x + start)));
                line.width = start + pen;
            }
        }
        if !line.glyphs.is_empty() {
            layout.lines.push(line);
        }
        layout.width = layout.lines.iter().map(|l| l.width).fold(0.0, f32::max);
        layout
    }

    pub fn glyph(&mut self, key: GlyphKey) -> GlyphInfo {
        if let Some(info) = self.glyphs.get(&key) {
            return *info;
        }
        let font = &self.fonts[key.font as usize];
        let (metrics, data) = font.rasterize_indexed(key.glyph, key.size as f32);
        let info = GlyphInfo {
            width: metrics.width as u32,
            height: metrics.height as u32,
            xmin: metrics.xmin,
            ymin: metrics.ymin,
        };
        self.glyphs.insert(key, info);
        if info.width > 0 && info.height > 0 {
            self.uploads.push(GlyphUpload {
                key,
                width: info.width,
                height: info.height,
                data,
            });
        }
        info
    }

    pub fn take_uploads(&mut self) -> Vec<GlyphUpload> {
        std::mem::take(&mut self.uploads)
    }
}
