use std::ffi::c_char;
use std::ptr;

use crate::{OrionRuntime, OrionStatus, guarded, with};

/// The accessibility tree as JSON: an array of `{id, parent, role, name, value?, range?, level?,
/// bounds, focusable, focused, disabled, states?}` in document order, bounds in logical pixels.
/// Hosts hand it to the platform screen reader API. Valid until the next call that returns text.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_accessibility_json(runtime: *mut OrionRuntime) -> *const c_char {
    unsafe {
        guarded(runtime, ptr::null(), |r| {
            let json = r.runtime.ui.accessibility_json();
            r.hold_text(json)
        })
    }
}

/// Text size multiplier (clamped to 0.5..3) from the system or the game's options.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_set_text_scale(
    runtime: *mut OrionRuntime,
    scale: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.ui.set_text_scale(scale);
            Ok(())
        })
    }
}
