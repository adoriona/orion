use std::ffi::{c_char, c_void};

use orion_core::{DrawItem, GlyphKey, GlyphUpload, ImageUpload};

pub const ORION_ABI_VERSION: u32 = 3;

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

impl From<&DrawItem> for OrionDrawItem {
    fn from(item: &DrawItem) -> Self {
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
                glyph: OrionGlyphKey::default(),
                image: 0,
                source: [0.0; 4],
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
                radius: 0.0,
                border_widths: [0.0; 4],
                border_color: [0.0; 4],
                border_sides: 0,
                glyph: key.into(),
                image: 0,
                source: [0.0; 4],
            },
            DrawItem::Image {
                rect,
                image,
                source,
                color,
                radius,
                clip,
            } => Self {
                kind: OrionDrawKind::Image,
                rect,
                color,
                clip,
                radius,
                border_widths: [0.0; 4],
                border_color: [0.0; 4],
                border_sides: 0,
                glyph: OrionGlyphKey::default(),
                image,
                source,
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
