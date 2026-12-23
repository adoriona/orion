mod background;
mod border_image;
mod field;
mod image;
mod text;

use std::ops::Range;

use crate::Viewport;
use crate::dom::{NodeKey, NodeKind};
use crate::geometry::Matrix;
use crate::images::{ImageId, Images};
use crate::layout::is_text_run;
use crate::stacking::{Frame, Space, Walk};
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
        /// It continues in the next piece of the frame, so its edges are not smoothed.
        joined: bool,
        clip: [f32; 4],
    },
}

/// Items of a box that is turned, flipped or stretched. Their coordinates are those of the box
/// before that, and `matrix` takes them to the screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub items: Range<usize>,
    pub matrix: Matrix,
    /// On screen, besides the `clip` of each item.
    pub clip: [f32; 4],
}

#[derive(Debug, Clone, Default)]
pub struct DisplayList {
    pub items: Vec<DrawItem>,
    /// In the order of their items; the ones in none of them are drawn as they are.
    pub turns: Vec<Turn>,
    pub width: u32,
    pub height: u32,
}

impl DisplayList {
    /// Each item with the turn it belongs to.
    pub fn placed(&self) -> impl Iterator<Item = (&DrawItem, Option<&Turn>)> {
        let mut turns = self.turns.iter().peekable();
        self.items.iter().enumerate().map(move |(index, item)| {
            while turns.next_if(|turn| turn.items.end <= index).is_some() {}
            let turn = turns.peek().copied();
            (item, turn.filter(|turn| turn.items.start <= index))
        })
    }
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
    out.turns.clear();
    let frame = Frame::new(viewport.width, viewport.height, viewport.scale);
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
        let first = self.out.items.len();
        if matches!(node.kind, NodeKind::Text(_)) {
            self.text(key, frame);
            self.turn(first, frame.space);
            return;
        }
        if visible(rect, frame.clip) {
            self.background(key, rect, frame);
            self.image(key, frame);
            self.field(key, frame);
            self.turn(first, frame.space);
        }
        let Some(inner) = walk.inside(key, frame, rect) else {
            return;
        };
        if is_text_run(walk.doc, key) {
            let first = self.out.items.len();
            self.text(key, inner);
            self.turn(first, inner.space);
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

    /// The items from `first` on belong to a turned box.
    fn turn(&mut self, first: usize, space: Option<Space>) {
        let end = self.out.items.len();
        let Some(space) = space.filter(|_| end > first) else {
            return;
        };
        let turn = Turn {
            items: first..end,
            matrix: space.to_screen,
            clip: space.clip,
        };
        match self.out.turns.last_mut() {
            Some(last) if last.items.end == first && last.matrix == turn.matrix => {
                last.items.end = end;
            }
            _ => self.out.turns.push(turn),
        }
    }
}
