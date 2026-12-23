use std::rc::Rc;

use taffy::{Display, Position, Style};

use super::motion::{TransitionSpec, Translate};
use super::pictures::{BorderImage, ViewBox};
use crate::text::{Direction, NORMAL_WEIGHT, WhiteSpace};

const DEFAULT_FONT_SIZE: f32 = 16.0;
const DEFAULT_LINE_HEIGHT: f32 = 1.25;
const OPAQUE_BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const UNTINTED: [f32; 4] = [1.0; 4];
const TRANSPARENT: [f32; 4] = [0.0; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TextAlign {
    #[default]
    Start,
    End,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TextOverflow {
    #[default]
    Clip,
    Ellipsis,
}

#[derive(Debug, Clone)]
pub(crate) struct ComputedStyle {
    pub layout: Style,
    pub background: [f32; 4],
    pub color: [f32; 4],
    /// Top, right, bottom, left.
    pub border_colors: [[f32; 4]; 4],
    pub border_radius: f32,
    pub font_size: f32,
    pub font_families: Rc<str>,
    pub font_weight: u16,
    pub line_height: f32,
    pub text_align: TextAlign,
    pub white_space: WhiteSpace,
    pub text_overflow: TextOverflow,
    pub z_index: Option<i32>,
    pub direction: Direction,
    pub opacity: f32,
    pub translate: Translate,
    pub transition: TransitionSpec,
    pub view_box: Option<ViewBox>,
    pub tint: [f32; 4],
    pub border_image: Option<Rc<BorderImage>>,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            layout: Style {
                display: Display::Block,
                position: Position::Relative,
                ..Style::default()
            },
            background: TRANSPARENT,
            color: OPAQUE_BLACK,
            border_colors: [OPAQUE_BLACK; 4],
            border_radius: 0.0,
            font_size: DEFAULT_FONT_SIZE,
            font_families: Rc::default(),
            font_weight: NORMAL_WEIGHT,
            line_height: DEFAULT_LINE_HEIGHT,
            text_align: TextAlign::Start,
            white_space: WhiteSpace::NORMAL,
            text_overflow: TextOverflow::Clip,
            z_index: None,
            direction: Direction::Ltr,
            opacity: 1.0,
            translate: Translate::default(),
            transition: TransitionSpec::default(),
            view_box: None,
            tint: UNTINTED,
            border_image: None,
        }
    }
}

impl ComputedStyle {
    pub fn shift(&self, size: [f32; 2]) -> [f32; 2] {
        self.translate.offset(size)
    }

    /// A `transform` starts a stacking context, even one that leaves the box in place.
    pub fn moves(&self) -> bool {
        self.translate != Translate::default()
    }

    fn same_font(&self, other: &Self) -> bool {
        self.font_size == other.font_size
            && self.line_height == other.line_height
            && self.font_weight == other.font_weight
            && self.font_families == other.font_families
    }

    pub fn same_inherited(&self, other: &Self) -> bool {
        self.color == other.color
            && self.same_font(other)
            && self.text_align == other.text_align
            && self.white_space == other.white_space
            && self.direction == other.direction
    }

    pub fn same_layout(&self, other: &Self) -> bool {
        self.layout == other.layout
            && self.same_font(other)
            && self.direction == other.direction
            && self.white_space == other.white_space
            && self.view_box.map(|v| v.size) == other.view_box.map(|v| v.size)
    }

    pub fn inherit(parent: &ComputedStyle) -> Self {
        Self {
            color: parent.color,
            font_size: parent.font_size,
            font_families: Rc::clone(&parent.font_families),
            font_weight: parent.font_weight,
            line_height: parent.line_height,
            text_align: parent.text_align,
            white_space: parent.white_space,
            direction: parent.direction,
            layout: Style {
                direction: parent.layout.direction,
                ..Self::default().layout
            },
            ..Self::default()
        }
    }

    /// What the root inherits: the default font size times the player's text scale.
    pub fn scaled_default(text_scale: f32) -> Self {
        Self {
            font_size: DEFAULT_FONT_SIZE * text_scale,
            ..Self::default()
        }
    }
}
