use taffy::{Display, Style};

const DEFAULT_FONT_SIZE: f32 = 16.0;
const DEFAULT_LINE_HEIGHT: f32 = 1.25;
const OPAQUE_BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const TRANSPARENT: [f32; 4] = [0.0; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub(crate) struct ComputedStyle {
    pub layout: Style,
    pub background: [f32; 4],
    pub color: [f32; 4],
    pub border_color: [f32; 4],
    pub border_radius: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub text_align: TextAlign,
    pub opacity: f32,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            layout: Style {
                display: Display::Block,
                ..Style::default()
            },
            background: TRANSPARENT,
            color: OPAQUE_BLACK,
            border_color: OPAQUE_BLACK,
            border_radius: 0.0,
            font_size: DEFAULT_FONT_SIZE,
            line_height: DEFAULT_LINE_HEIGHT,
            text_align: TextAlign::Left,
            opacity: 1.0,
        }
    }
}

impl ComputedStyle {
    pub fn inherit(parent: &ComputedStyle) -> Self {
        Self {
            color: parent.color,
            font_size: parent.font_size,
            line_height: parent.line_height,
            text_align: parent.text_align,
            ..Self::default()
        }
    }
}
