mod chain;
mod itemize;
mod key_hash;
mod lines;
mod shape;

use std::collections::HashMap;
use std::rc::Rc;

use crate::error::Error;
use crate::messages;
use crate::paint::{GlyphKey, GlyphUpload};

pub(crate) use chain::{NORMAL_WEIGHT, families};
use key_hash::KeyHash;
pub(crate) use lines::Direction;
use shape::ShapePlans;

const LAYOUT_CACHE_LIMIT: usize = 4096;

#[derive(Debug, Clone, Copy)]
pub(crate) struct GlyphInfo {
    pub width: u32,
    pub height: u32,
    pub xmin: i32,
    pub ymin: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PlacedGlyph {
    pub font: u16,
    pub glyph: u16,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Default)]
pub(crate) struct TextLine {
    pub glyphs: Vec<PlacedGlyph>,
    pub width: f32,
}

#[derive(Debug, Default)]
pub(crate) struct TextLayout {
    pub lines: Vec<TextLine>,
    pub width: f32,
    pub line_height: f32,
    pub baseline: f32,
    /// False for a text that is one line at any width.
    pub breakable: bool,
}

impl TextLayout {
    pub fn height(&self) -> f32 {
        self.lines.len() as f32 * self.line_height
    }
}

/// The CSS property of the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WhiteSpace {
    /// Keeps spaces as typed instead of joining them.
    pub keeps_spaces: bool,
    /// A line break in the text breaks the line.
    pub keeps_lines: bool,
    pub wraps: bool,
}

impl WhiteSpace {
    pub const NORMAL: Self = Self::new(false, false, true);
    pub const NOWRAP: Self = Self::new(false, false, false);
    pub const PRE: Self = Self::new(true, true, false);
    pub const PRE_WRAP: Self = Self::new(true, true, true);
    pub const PRE_LINE: Self = Self::new(false, true, true);
    /// The value of an `<input>`: one line, as typed.
    pub const FIELD: Self = Self::new(true, false, false);

    const fn new(keeps_spaces: bool, keeps_lines: bool, wraps: bool) -> Self {
        Self {
            keeps_spaces,
            keeps_lines,
            wraps,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct TextStyle {
    pub families: Rc<str>,
    pub weight: u16,
    pub size: f32,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub direction: Direction,
    pub white_space: WhiteSpace,
}

#[derive(PartialEq, Eq, Hash)]
struct LayoutKey {
    text: String,
    families: Rc<str>,
    weight: u16,
    size: u32,
    line_height: u32,
    letter_spacing: u32,
    max_width: Option<u32>,
    direction: Direction,
    white_space: WhiteSpace,
}

pub(crate) struct FontFace {
    pub family: Rc<str>,
    pub weight: u16,
    pub raster: fontdue::Font,
    pub shaping: harfrust::Font,
}

#[derive(Default)]
pub(crate) struct Fonts {
    faces: Vec<FontFace>,
    glyphs: HashMap<GlyphKey, GlyphInfo, KeyHash>,
    uploads: Vec<GlyphUpload>,
    layouts: HashMap<LayoutKey, Rc<TextLayout>>,
    chains: HashMap<(Rc<str>, u16), Rc<[u16]>>,
    plans: ShapePlans,
}

impl Fonts {
    pub fn add(&mut self, bytes: &[u8], family: &str, weight: u16) -> Result<(), Error> {
        let raster = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(|e| Error::new(messages::bad_font(e)))?;
        let shaping = harfrust::Font::new(bytes.to_vec(), 0)
            .ok_or_else(|| Error::new(messages::bad_font(messages::NO_SFNT)))?;
        self.faces.push(FontFace {
            family: families(std::iter::once(family)),
            weight,
            raster,
            shaping,
        });
        self.chains.clear();
        self.layouts.clear();
        self.plans.clear();
        Ok(())
    }

    pub fn layout(
        &mut self,
        text: &str,
        style: &TextStyle,
        max_width: Option<f32>,
    ) -> Rc<TextLayout> {
        let max_width = max_width.filter(|_| style.white_space.wraps);
        let key = LayoutKey {
            text: text.to_owned(),
            families: Rc::clone(&style.families),
            weight: style.weight,
            size: style.size.to_bits(),
            line_height: style.line_height.to_bits(),
            letter_spacing: style.letter_spacing.to_bits(),
            max_width: max_width.map(f32::to_bits),
            direction: style.direction,
            white_space: style.white_space,
        };
        if let Some(layout) = self.layouts.get(&key) {
            return Rc::clone(layout);
        }
        if self.layouts.len() >= LAYOUT_CACHE_LIMIT {
            self.layouts.clear();
        }
        if let Some(line) = max_width.and_then(|width| self.one_line(text, style, width)) {
            self.layouts.insert(key, Rc::clone(&line));
            return line;
        }
        let chain = self.chain(style);
        let layout = Rc::new(lines::layout(
            &self.faces,
            &chain,
            &mut self.plans,
            text,
            style,
            max_width,
        ));
        self.layouts.insert(key, Rc::clone(&layout));
        layout
    }

    fn chain(&mut self, style: &TextStyle) -> Rc<[u16]> {
        let faces = &self.faces;
        let chain = self
            .chains
            .entry((Rc::clone(&style.families), style.weight))
            .or_insert_with(|| chain::chain(faces, &style.families, style.weight));
        Rc::clone(chain)
    }

    /// The unwrapped text when it is what `max_width` gives too, so most texts are shaped once.
    fn one_line(&mut self, text: &str, style: &TextStyle, width: f32) -> Option<Rc<TextLayout>> {
        let whole = self.layout(text, style, None);
        (!whole.breakable || whole.width <= width).then_some(whole)
    }

    pub fn glyph(&mut self, key: GlyphKey) -> GlyphInfo {
        if let Some(info) = self.glyphs.get(&key) {
            return *info;
        }
        let font = &self.faces[key.font as usize].raster;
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
