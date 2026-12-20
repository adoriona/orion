use std::ffi::c_char;
use std::ptr;

use orion_core::Key;

use crate::runtime::text;
use crate::{OrionRuntime, OrionStatus, with};

pub const ORION_KEY_BACKSPACE: u32 = 0;
pub const ORION_KEY_DELETE: u32 = 1;
pub const ORION_KEY_LEFT: u32 = 2;
pub const ORION_KEY_RIGHT: u32 = 3;
pub const ORION_KEY_HOME: u32 = 4;
pub const ORION_KEY_END: u32 = 5;
pub const ORION_KEY_ENTER: u32 = 6;

const KEYS: &[(u32, Key)] = &[
    (ORION_KEY_BACKSPACE, Key::Backspace),
    (ORION_KEY_DELETE, Key::Delete),
    (ORION_KEY_LEFT, Key::Left),
    (ORION_KEY_RIGHT, Key::Right),
    (ORION_KEY_HOME, Key::Home),
    (ORION_KEY_END, Key::End),
    (ORION_KEY_ENTER, Key::Enter),
];

/// Text typed into the focused `<input>` (UTF-8, from the keyboard, an IME or a soft keyboard).
/// Does nothing while no text field has focus.
///
/// # Safety
/// `runtime` must be a live runtime; `utf8` NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_text_input(
    runtime: *mut OrionRuntime,
    utf8: *const c_char,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let typed = text(utf8)?;
            r.runtime.text_input(typed).map_err(|e| e.to_string())
        })
    }
}

/// An editing key (`ORION_KEY_*`) for the focused `<input>`: caret moves, deletes, Enter commits
/// (`change` event). Send these instead of the left/right actions while a field has focus.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_key(runtime: *mut OrionRuntime, key: u32) -> OrionStatus {
    let Some(key) = KEYS.iter().find(|(code, _)| *code == key).map(|e| e.1) else {
        return OrionStatus::InvalidArgument;
    };
    unsafe { with(runtime, |r| r.runtime.key(key).map_err(|e| e.to_string())) }
}

/// Writes the focused `<input>`'s box (x, y, width, height) to `out` and returns true; false
/// while no text field has focus. Open the soft keyboard or place the IME window there.
///
/// # Safety
/// `runtime` must be a live runtime; `out` holds 4 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_text_input_rect(runtime: *mut OrionRuntime, out: *mut f32) -> bool {
    let Some(r) = (unsafe { runtime.as_mut() }) else {
        return false;
    };
    let Some(rect) = r.runtime.ui.text_input_rect() else {
        return false;
    };
    unsafe { ptr::copy_nonoverlapping(rect.as_ptr(), out, 4) };
    true
}
