mod access;
mod bridge;
mod input;
mod messages;
mod output;
mod runtime;
mod sandbox;
mod text_input;
mod types;

use std::ffi::c_char;
use std::ptr;

pub use access::*;
pub use bridge::*;
pub use input::*;
pub use output::*;
pub use runtime::OrionRuntime;
pub use sandbox::*;
pub use text_input::*;
pub use types::*;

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
    match unsafe { OrionRuntime::create(config) } {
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
        drop(unsafe { Box::from_raw(runtime) });
    }
}

pub(crate) unsafe fn with(
    runtime: *mut OrionRuntime,
    f: impl FnOnce(&mut OrionRuntime) -> Result<(), String>,
) -> OrionStatus {
    match unsafe { runtime.as_mut() } {
        Some(runtime) => runtime.run(f),
        None => OrionStatus::InvalidArgument,
    }
}

/// The message of the last call that returned `ORION_STATUS_ERROR`, valid until the next call.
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

/// Moves the pointer, updating hover state.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_move(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.pointer_move(x, y).map_err(|e| e.to_string())
        })
    }
}

/// Presses the pointer at (x, y).
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_down(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.pointer_down(x, y).map_err(|e| e.to_string())
        })
    }
}

/// Releases the pointer at (x, y); a press and release on the same element is a click.
///
/// # Safety
/// `runtime` must be a live runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_pointer_up(
    runtime: *mut OrionRuntime,
    x: f32,
    y: f32,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            r.runtime.pointer_up(x, y).map_err(|e| e.to_string())
        })
    }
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
    unsafe { runtime.as_mut() }.is_some_and(|r| r.runtime.ui.scroll_by(x, y, dx, dy))
}
