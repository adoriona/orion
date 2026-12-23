mod access;
mod bridge;
mod guard;
mod input;
mod messages;
mod output;
mod runtime;
mod sandbox;
mod text_input;
mod types;

use std::ffi::c_char;
use std::ptr;

use orion_js::Error;

pub use access::*;
pub use bridge::*;
pub use input::*;
pub use output::*;
pub use runtime::OrionRuntime;
pub use sandbox::*;
pub use text_input::*;
pub use types::*;

pub(crate) use guard::{guarded, with};

#[unsafe(no_mangle)]
pub extern "C" fn orion_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

fn copy_error(message: &str, out: *mut c_char, len: usize) {
    if out.is_null() || len == 0 {
        return;
    }
    let bytes = message.as_bytes();
    let n = bytes.len().min(len - 1);
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast::<u8>(), n);
        *out.add(n) = 0;
    }
}

/// Loads the bundle in `config.bundle_dir` and returns a runtime, or null with the reason in `error`.
///
/// # Safety
/// `config` must point to a valid `OrionConfig`; `error` must hold `error_len` bytes or be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_runtime_new(
    config: *const OrionConfig,
    error: *mut c_char,
    error_len: usize,
) -> *mut OrionRuntime {
    let Some(config) = (unsafe { config.as_ref() }) else {
        copy_error(messages::NULL_CONFIG, error, error_len);
        return ptr::null_mut();
    };
    let created = guard::caught(|| unsafe { OrionRuntime::create(config) });
    match created.and_then(|runtime| runtime) {
        Ok(runtime) => Box::into_raw(Box::new(runtime)),
        Err(e) => {
            copy_error(&e, error, error_len);
            ptr::null_mut()
        }
    }
}

/// # Safety
/// `runtime` must come from `orion_runtime_new` and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_runtime_free(runtime: *mut OrionRuntime) {
    if !runtime.is_null() {
        let runtime = unsafe { Box::from_raw(runtime) };
        let _ = guard::caught(|| drop(runtime));
    }
}

/// The message of the last call that did not return `ORION_STATUS_OK`, valid until the next call.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_last_error(runtime: *const OrionRuntime) -> *const c_char {
    match unsafe { runtime.as_ref() } {
        Some(runtime) => runtime.error(),
        None => messages::NULL_RUNTIME.as_ptr(),
    }
}

/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_set_viewport(
    runtime: *mut OrionRuntime,
    width: f32,
    height: f32,
    scale: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.ui.set_viewport(width, height, scale);
            Ok(())
        })
    }
}

/// Runs timers and animation frames, applies the UI's changes and lays it out. `changed` (may be
/// null) tells whether the display list differs from the last frame.
///
/// # Safety
/// `runtime` must be a live runtime; `changed` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_update(
    runtime: *mut OrionRuntime,
    now_ms: f64,
    changed: *mut bool,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let result = r.runtime.update(now_ms).map_err(|e| e.to_string())?;
            if let Some(out) = changed.as_mut() {
                *out = result;
            }
            Ok(())
        })
    }
}

/// Writes a yes or no for a host that asked for it.
pub(crate) unsafe fn answer(out: *mut bool, result: Result<bool, Error>) -> Result<(), String> {
    let value = result.map_err(|e| e.to_string())?;
    if let Some(out) = unsafe { out.as_mut() } {
        *out = value;
    }
    Ok(())
}

/// Moves the pointer, updating hover state. `over` (when not null)
/// receives whether the pointer is over something of the UI: any element inside the root that does
/// not have `pointer-events: none`. The game keeps the input when it is not.
///
/// # Safety
/// `runtime` must be a live runtime; `over` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_move(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
    over: *mut bool,
) -> OrionStatus {
    unsafe { with(runtime, |r| answer(over, r.runtime.pointer_move(x, y))) }
}

/// Says where the pointer is before it first moves: what is under it takes its hover style, and no
/// element hears of it until the pointer does move.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_rest(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.pointer_rest(x, y);
            Ok(())
        })
    }
}

/// Presses the pointer at (x, y). `over` as in
/// `orion_pointer_move`.
///
/// # Safety
/// `runtime` must be a live runtime; `over` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_down(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
    over: *mut bool,
) -> OrionStatus {
    unsafe { with(runtime, |r| answer(over, r.runtime.pointer_down(x, y))) }
}

/// Releases the pointer at (x, y); a press and release on the same element is a click. `over` as in
/// `orion_pointer_move`.
///
/// # Safety
/// `runtime` must be a live runtime; `over` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_up(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
    over: *mut bool,
) -> OrionStatus {
    unsafe { with(runtime, |r| answer(over, r.runtime.pointer_up(x, y))) }
}

/// Scrolls the innermost scrollable box under (x, y). Returns whether anything moved.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_scroll(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
) -> bool {
    unsafe { guarded(runtime, false, |r| r.runtime.ui.scroll_by(x, y, dx, dy)) }
}
