use std::rc::Rc;

use taffy::{Display, Position, Style};

use super::keyframes::AnimationLists;
use super::motion::TransitionSpec;
use super::pictures::{BorderImage, ViewBox};
use super::transform::{Shift, Transform};
use crate::geometry::Matrix;
use crate::text::{Direction, NORMAL_WEIGHT, WhiteSpace};

const DEFAULT_FONT_SIZE: f32 = 16.0;
const DEFAULT_LINE_HEIGHT: LineHeight = LineHeight::Factor(1.25);
const OPAQUE_BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const UNTINTED: [f32; 4] = [1.0; 4];
const TRANSPARENT: [f32; 4] = [0.0; 4];

/// A number follows the font size of who inherits it, a length stays as it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum LineHeight {
    Factor(f32),
    Px(f32),
}

impl LineHeight {
    pub fn factor(self, font_size: f32) -> f32 {
        match self {
            Self::Factor(factor) => factor,
            Self::Px(px) => px / font_size,
        }
    }
}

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
    pub line_height: LineHeight,
    pub letter_spacing: f32,
    pub text_align: TextAlign,
    pub white_space: WhiteSpace,
    pub text_overflow: TextOverflow,
    pub takes_pointer: bool,
    pub z_index: Option<i32>,
    pub direction: Direction,
    pub opacity: f32,
    pub transform: Transform,
    pub transform_origin: Shift,
    /// The transform is on its way: text keeps its glyphs and stretches them.
    pub in_motion: bool,
    pub transition: TransitionSpec,
    pub animation: Option<Rc<AnimationLists>>,
    pub view_box: Option<ViewBox>,
    pub tint: [f32; 4],
    /// Pictures keep their texels as flat squares.
    pub pixelated: bool,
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
            letter_spacing: 0.0,
            text_align: TextAlign::Start,
            white_space: WhiteSpace::NORMAL,
            text_overflow: TextOverflow::Clip,
            takes_pointer: true,
            z_index: None,
            direction: Direction::Ltr,
            opacity: 1.0,
            transform: Transform::default(),
            transform_origin: Shift::CENTRE,
            in_motion: false,
            transition: TransitionSpec::default(),
            animation: None,
            view_box: None,
            tint: UNTINTED,
            pixelated: false,
            border_image: None,
        }
    }
}

impl ComputedStyle {
    #[inline]
    pub fn matrix(&self, size: [f32; 2]) -> Option<Matrix> {
        if self.transform.is_none() {
            return None;
        }
        self.transform.matrix(size, self.transform_origin)
    }

    fn same_font(&self, other: &Self) -> bool {
        self.font_size == other.font_size
            && self.line_height == other.line_height
            && self.letter_spacing == other.letter_spacing
            && self.font_weight == other.font_weight
            && self.font_families == other.font_families
    }

    pub fn same_inherited(&self, other: &Self) -> bool {
        self.color == other.color
            && self.same_font(other)
            && self.text_align == other.text_align
            && self.white_space == other.white_space
            && self.takes_pointer == other.takes_pointer
            && self.pixelated == other.pixelated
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
        let mut style = Self {
            color: parent.color,
            font_size: parent.font_size,
            font_families: Rc::clone(&parent.font_families),
            font_weight: parent.font_weight,
            line_height: parent.line_height,
            letter_spacing: parent.letter_spacing,
            text_align: parent.text_align,
            white_space: parent.white_space,
            takes_pointer: parent.takes_pointer,
            pixelated: parent.pixelated,
            direction: parent.direction,
            ..Self::default()
        };
        style.layout.direction = parent.layout.direction;
        style
    }

    /// What the root inherits: the default font size times the player's text scale.
    pub fn scaled_default(text_scale: f32) -> Self {
        Self {
            font_size: DEFAULT_FONT_SIZE * text_scale,
            ..Self::default()
        }
    }
}
