use std::ffi::c_char;
use std::ptr;

use crate::runtime::text;
use crate::{OrionDrawItem, OrionGlyphUpload, OrionImageUpload, OrionRuntime, guarded};

/// The current display list, valid until the next call to this function or `orion_update`. After
/// a crash it is the last one this function returned.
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
    unsafe {
        guarded(runtime, (), OrionRuntime::refresh_display_list);
        let (items, w, h) = runtime
            .as_ref()
            .map_or((&[][..], 0, 0), OrionRuntime::display_list);
        count.write(items.len());
        if let Some(width) = width.as_mut() {
            *width = w;
        }
        if let Some(height) = height.as_mut() {
            *height = h;
        }
        items.as_ptr()
    }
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
    unsafe {
        count.write(0);
        guarded(runtime, ptr::null(), |r| {
            let uploads = r.take_glyph_uploads();
            count.write(uploads.len());
            uploads.as_ptr()
        })
    }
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
    unsafe {
        count.write(0);
        guarded(runtime, ptr::null(), |r| {
            let uploads = r.take_image_uploads();
            count.write(uploads.len());
            uploads.as_ptr()
        })
    }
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
    let Ok(class) = (unsafe { text(class_name) }) else {
        return ptr::null();
    };
    unsafe { guarded(runtime, ptr::null(), |r| r.text_by_class(class)) }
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
    let Ok(class) = (unsafe { text(class_name) }) else {
        return false;
    };
    let rect = unsafe {
        guarded(runtime, None, |r| {
            let ui = &r.runtime.ui;
            let id = *ui.elements_by_class(class).first()?;
            ui.node_box(id)
        })
    };
    let Some(rect) = rect else {
        return false;
    };
    unsafe { ptr::copy_nonoverlapping(rect.as_ptr(), out, 4) };
    true
}
