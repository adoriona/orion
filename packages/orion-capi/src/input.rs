use std::ffi::c_char;

use orion_core::Action;

use crate::runtime::text;
use crate::{OrionRuntime, OrionStatus, answer, guarded, with};

pub const ORION_ACTION_UP: u32 = 0;
pub const ORION_ACTION_DOWN: u32 = 1;
pub const ORION_ACTION_LEFT: u32 = 2;
pub const ORION_ACTION_RIGHT: u32 = 3;
pub const ORION_ACTION_NEXT: u32 = 4;
pub const ORION_ACTION_PREVIOUS: u32 = 5;
pub const ORION_ACTION_ACTIVATE: u32 = 6;
pub const ORION_ACTION_CANCEL: u32 = 7;

const ACTIONS: &[(u32, Action)] = &[
    (ORION_ACTION_UP, Action::Up),
    (ORION_ACTION_DOWN, Action::Down),
    (ORION_ACTION_LEFT, Action::Left),
    (ORION_ACTION_RIGHT, Action::Right),
    (ORION_ACTION_NEXT, Action::Next),
    (ORION_ACTION_PREVIOUS, Action::Previous),
    (ORION_ACTION_ACTIVATE, Action::Activate),
    (ORION_ACTION_CANCEL, Action::Cancel),
];

/// Feeds one gamepad or keyboard action (`ORION_ACTION_*`): the arrows move focus to the nearest
/// focusable element in that direction, next/previous follow document order, activate clicks the
/// focused element and cancel sends a `cancel` event from it. The first action focuses the
/// `autofocus` element, or the first focusable one. In a container with `data-focus-wrap` the
/// arrows go round inside it.
///
/// `taken` (when not null) receives whether the UI did something with it: the focus moved, or a
/// listener heard the `click` or `cancel`. When nothing took a cancel, the host can close the
/// screen.
///
/// # Safety
/// `runtime` must be a live runtime; `taken` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_action(
    runtime: *mut OrionRuntime,
    action: u32,
    taken: *mut bool,
) -> OrionStatus {
    let Some(action) = ACTIONS
        .iter()
        .find(|(code, _)| *code == action)
        .map(|e| e.1)
    else {
        return OrionStatus::InvalidArgument;
    };
    unsafe { with(runtime, |r| answer(taken, r.runtime.action(action))) }
}

/// A finger touches the screen at (x, y). Only the first finger counts; `id` tells fingers apart.
/// `over` as in `orion_pointer_move`.
///
/// # Safety
/// `runtime` must be a live runtime; `over` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_touch_start(
    runtime: *mut OrionRuntime,
    id: u64,
    x: f32,
    y: f32,
    over: *mut bool,
) -> OrionStatus {
    unsafe { with(runtime, |r| answer(over, r.runtime.touch_start(id, x, y))) }
}

/// The finger moved. Past a few pixels over a scrollable element the touch becomes a scroll and
/// no longer clicks.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_touch_move(
    runtime: *mut OrionRuntime,
    id: u64,
    x: f32,
    y: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.touch_move(id, x, y).map_err(|e| e.to_string())
        })
    }
}

/// The finger lifted: a tap clicks, a scroll keeps gliding for a while (keep calling
/// `orion_update` while `orion_animating` is true).
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_touch_end(
    runtime: *mut OrionRuntime,
    id: u64,
    x: f32,
    y: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.touch_end(id, x, y).map_err(|e| e.to_string())
        })
    }
}

/// The system took the touch away (a gesture, a dialog): nothing is clicked.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_touch_cancel(runtime: *mut OrionRuntime, id: u64) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.touch_cancel(id);
            Ok(())
        })
    }
}

/// True while the UI keeps changing on its own (kinetic scrolling, transitions).
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_animating(runtime: *const OrionRuntime) -> bool {
    unsafe { guarded(runtime.cast_mut(), false, |r| r.runtime.ui.animating()) }
}

/// Reduced motion: transitions jump to their end value. Hosts pass the system setting here.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_set_reduced_motion(
    runtime: *mut OrionRuntime,
    reduced: bool,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.ui.set_reduced_motion(reduced);
            Ok(())
        })
    }
}

const BYTES_PER_PIXEL: usize = 4;

/// The picture behind `<img src="src">`: `rgba` holds `width * height * 4` bytes, rows top to
/// bottom, straight alpha. A null `rgba` registers only the size, for a texture the host draws
/// itself (`host:` names); its draw items carry the id written to `id` (when `id` is not null).
///
/// # Safety
/// `runtime` must be a live runtime; `src` NUL-terminated UTF-8; `rgba` null or readable for
/// `width * height * 4` bytes; `id` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_set_image(
    runtime: *mut OrionRuntime,
    src: *const c_char,
    width: u32,
    height: u32,
    rgba: *const u8,
    id: *mut u32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let src = text(src)?;
            let len = width as usize * height as usize * BYTES_PER_PIXEL;
            let pixels = (!rgba.is_null()).then(|| std::slice::from_raw_parts(rgba, len).to_vec());
            let image = r
                .runtime
                .ui
                .set_image(src, width, height, pixels)
                .map_err(|e| e.to_string())?;
            if let Some(id) = id.as_mut() {
                *id = image;
            }
            Ok(())
        })
    }
}

/// The font that `family` and `weight` of a style ask for from now on, and that draws what the others
/// lack; `bytes` is a TrueType or OpenType file and is copied. Returns
/// `ORION_STATUS_ERROR` when it cannot be read.
///
/// # Safety
/// `runtime` must be a live runtime; `bytes` readable for `len` bytes; `family` NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_add_font(
    runtime: *mut OrionRuntime,
    bytes: *const u8,
    len: usize,
    family: *const c_char,
    weight: u16,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let family = text(family)?;
            let bytes = std::slice::from_raw_parts(bytes, len);
            r.runtime
                .ui
                .add_font_face(bytes, family, weight)
                .map_err(|e| e.to_string())
        })
    }
}
