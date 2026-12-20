use std::ffi::c_char;
use std::ptr;

use crate::runtime::text;
use crate::{OrionDrawItem, OrionGlyphUpload, OrionImageUpload, OrionRuntime};

/// The current display list, valid until the next call to this function or `orion_update`.
///
/// # Safety
/// `runtime` must be a live runtime; `count` writable; `width` and `height` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_display_list(
    runtime: *mut OrionRuntime,
    count: *mut usize,
    width: *mut u32,
    height: *mut u32,
) -> *const OrionDrawItem {
    let Some(r) = (unsafe { runtime.as_mut() }) else {
        return ptr::null();
    };
    let (items, w, h) = r.display_list();
    unsafe {
        count.write(items.len());
        if let Some(width) = width.as_mut() {
            *width = w;
        }
        if let Some(height) = height.as_mut() {
            *height = h;
        }
    }
    items.as_ptr()
}

/// Glyph bitmaps (8-bit alpha, `width * height` bytes) the host has not seen yet; valid until the
/// next call to this function.
///
/// # Safety
/// `runtime` must be a live runtime; `count` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_take_glyph_uploads(
    runtime: *mut OrionRuntime,
    count: *mut usize,
) -> *const OrionGlyphUpload {
    let Some(r) = (unsafe { runtime.as_mut() }) else {
        return ptr::null();
    };
    let uploads = r.take_glyph_uploads();
    unsafe { count.write(uploads.len()) };
    uploads.as_ptr()
}

/// Pictures for `ORION_DRAW_KIND_IMAGE` items (RGBA8, premultiplied alpha, `width * height * 4`
/// bytes) the host has not seen yet; valid until the next call to this function. Items whose image
/// never shows up here are host textures registered with `orion_set_image` and no pixels.
///
/// # Safety
/// `runtime` must be a live runtime; `count` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_take_image_uploads(
    runtime: *mut OrionRuntime,
    count: *mut usize,
) -> *const OrionImageUpload {
    let Some(r) = (unsafe { runtime.as_mut() }) else {
        return ptr::null();
    };
    let uploads = r.take_image_uploads();
    unsafe { count.write(uploads.len()) };
    uploads.as_ptr()
}

/// Text of the first element with `class`, for tests and tools; valid until the next call.
///
/// # Safety
/// `runtime` must be a live runtime; `class_name` NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_text_by_class(
    runtime: *mut OrionRuntime,
    class_name: *const c_char,
) -> *const c_char {
    let Some(r) = (unsafe { runtime.as_mut() }) else {
        return ptr::null();
    };
    let Ok(class) = (unsafe { text(class_name) }) else {
        return ptr::null();
    };
    r.text_by_class(class)
}

/// Box `[x, y, width, height]` of the first element with `class`; false if there is none.
///
/// # Safety
/// `runtime` must be a live runtime; `class_name` NUL-terminated UTF-8; `out` holds 4 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_box_by_class(
    runtime: *mut OrionRuntime,
    class_name: *const c_char,
    out: *mut f32,
) -> bool {
    let (Some(r), Ok(class)) = (unsafe { runtime.as_ref() }, unsafe { text(class_name) }) else {
        return false;
    };
    let ui = &r.runtime.ui;
    let Some(rect) = ui
        .elements_by_class(class)
        .first()
        .and_then(|&id| ui.node_box(id))
    else {
        return false;
    };
    unsafe { ptr::copy_nonoverlapping(rect.as_ptr(), out, 4) };
    true
}
