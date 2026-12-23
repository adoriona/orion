use std::ffi::{c_char, c_void};

use orion_core::{DrawItem, GlyphKey, GlyphUpload, ImageUpload, Turn};

pub const ORION_ABI_VERSION: u32 = 4;

pub const ORION_PERMISSION_STATE_READ: u32 = 1 << 0;
pub const ORION_PERMISSION_COMMAND_UI: u32 = 1 << 1;
pub const ORION_PERMISSION_COMMAND_GAMEPLAY: u32 = 1 << 2;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrionStatus {
    Ok = 0,
    Error = 1,
    InvalidArgument = 2,
    /// The UI hit its memory or time limit and was stopped: free the runtime and fall back.
    LimitExceeded = 3,
    /// Orion failed inside this runtime. It does nothing more: free it and create a new one.
    Crashed = 4,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrionLogLevel {
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
}

pub type OrionLogFn =
    Option<unsafe extern "C" fn(user: *mut c_void, level: OrionLogLevel, message: *const c_char)>;

#[repr(C)]
pub struct OrionConfig {
    pub abi_version: u32,
    pub bundle_dir: *const c_char,
    pub host_schema_json: *const c_char,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub log: OrionLogFn,
    pub log_user: *mut c_void,
    /// Run the bundle as an untrusted community UI: limits on, only the silent permissions.
    pub community: bool,
    /// Community memory limit in bytes; 0 picks the default.
    pub memory_limit: usize,
    /// Community time limit per call into the UI, in milliseconds; 0 picks the default.
    pub time_limit_ms: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrionDrawKind {
    Rect = 0,
    Glyph = 1,
    Image = 2,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OrionGlyphKey {
    pub font: u16,
    pub glyph: u16,
    pub size: u16,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct OrionDrawItem {
    pub kind: OrionDrawKind,
    pub rect: [f32; 4],
    /// For pictures, what multiplies them: the tint and the opacity.
    pub color: [f32; 4],
    pub clip: [f32; 4],
    pub radius: f32,
    /// Top, right, bottom, left.
    pub border_widths: [f32; 4],
    pub border_color: [f32; 4],
    /// Sides this item draws, one bit each in the order of `border_widths`.
    pub border_sides: u8,
    pub glyph: OrionGlyphKey,
    pub image: u32,
    /// The piece of the picture to stretch over `rect`, in pixels of the picture.
    pub source: [f32; 4],
    /// A piece of a frame: when it is turned, its edges touch the next one and are not smoothed.
    pub joined: bool,
    /// Its texels are flat squares, without smoothing. A host that only smooths may ignore it.
    pub pixelated: bool,
    /// Its box is turned, flipped or stretched: `rect` and `clip` are as before that.
    pub turned: bool,
    /// `a, b, c, d, e, f` of the CSS `matrix()`, from there to the screen.
    pub matrix: [f32; 6],
    /// What can be seen of a turned item, on screen.
    pub screen_clip: [f32; 4],
}

#[repr(C)]
pub struct OrionImageUpload {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub rgba: *const u8,
}

#[repr(C)]
pub struct OrionGlyphUpload {
    pub key: OrionGlyphKey,
    pub width: u32,
    pub height: u32,
    pub alpha: *const u8,
}

#[repr(C)]
pub struct OrionCommand {
    pub id: u64,
    pub name: *const c_char,
    pub args_json: *const c_char,
}

impl From<GlyphKey> for OrionGlyphKey {
    fn from(key: GlyphKey) -> Self {
        Self {
            font: key.font,
            glyph: key.glyph,
            size: key.size,
        }
    }
}

const STILL: OrionDrawItem = OrionDrawItem {
    kind: OrionDrawKind::Rect,
    rect: [0.0; 4],
    color: [0.0; 4],
    clip: [0.0; 4],
    radius: 0.0,
    border_widths: [0.0; 4],
    border_color: [0.0; 4],
    border_sides: 0,
    glyph: OrionGlyphKey {
        font: 0,
        glyph: 0,
        size: 0,
    },
    image: 0,
    source: [0.0; 4],
    joined: false,
    pixelated: false,
    turned: false,
    matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    screen_clip: [0.0; 4],
};

impl OrionDrawItem {
    pub(crate) fn new((item, turn): (&DrawItem, Option<&Turn>)) -> Self {
        let Some(turn) = turn else {
            return Self::upright(item);
        };
        let [a, b, c, d] = turn.matrix.linear;
        let [e, f] = turn.matrix.offset;
        Self {
            turned: true,
            matrix: [a, b, c, d, e, f],
            screen_clip: turn.clip,
            ..Self::upright(item)
        }
    }

    fn upright(item: &DrawItem) -> Self {
        match *item {
            DrawItem::Rect {
                rect,
                color,
                radius,
                border_widths,
                border_color,
                sides,
                clip,
            } => Self {
                kind: OrionDrawKind::Rect,
                rect,
                color,
                clip,
                radius,
                border_widths,
                border_color,
                border_sides: sides,
                ..STILL
            },
            DrawItem::Glyph {
                rect,
                key,
                color,
                clip,
            } => Self {
                kind: OrionDrawKind::Glyph,
                rect,
                color,
                clip,
                glyph: key.into(),
                ..STILL
            },
            DrawItem::Image {
                rect,
                image,
                source,
                color,
                radius,
                joined,
                pixelated,
                clip,
            } => Self {
                kind: OrionDrawKind::Image,
                rect,
                color,
                clip,
                radius,
                image,
                source,
                joined,
                pixelated,
                ..STILL
            },
        }
    }
}

impl From<&ImageUpload> for OrionImageUpload {
    fn from(upload: &ImageUpload) -> Self {
        Self {
            id: upload.id,
            width: upload.width,
            height: upload.height,
            rgba: upload.data.as_ptr(),
        }
    }
}

impl From<&GlyphUpload> for OrionGlyphUpload {
    fn from(upload: &GlyphUpload) -> Self {
        Self {
            key: upload.key.into(),
            width: upload.width,
            height: upload.height,
            alpha: upload.data.as_ptr(),
        }
    }
}
