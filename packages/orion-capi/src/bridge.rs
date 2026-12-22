use std::ffi::c_char;
use std::ptr;

use crate::runtime::{json, text};
use crate::{OrionCommand, OrionRuntime, OrionStatus, guarded, with};

/// # Safety
/// `runtime` must be a live runtime; `key` and `value_json` NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_set_state(
    runtime: *mut OrionRuntime,
    key: *const c_char,
    value_json: *const c_char,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let (key, value) = (text(key)?, json(value_json)?);
            r.runtime.set_state(key, value).map_err(|e| e.to_string())
        })
    }
}

/// # Safety
/// `runtime` must be a live runtime; `name` and `payload_json` NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_emit(
    runtime: *mut OrionRuntime,
    name: *const c_char,
    payload_json: *const c_char,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let (name, payload) = (text(name)?, json(payload_json)?);
            r.runtime.emit(name, payload).map_err(|e| e.to_string())
        })
    }
}

/// Commands the UI sent since the last call; valid until the next call to this function.
///
/// # Safety
/// `runtime` must be a live runtime; `count` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_take_commands(
    runtime: *mut OrionRuntime,
    count: *mut usize,
) -> *const OrionCommand {
    unsafe {
        count.write(0);
        guarded(runtime, ptr::null(), |r| {
            let commands = r.take_commands();
            count.write(commands.len());
            commands.as_ptr()
        })
    }
}

/// Answers command `id`: `result_json` on success, or `error` (non-null) on failure.
///
/// # Safety
/// `runtime` must be a live runtime; strings NUL-terminated UTF-8 or null as described.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn orion_reply(
    runtime: *mut OrionRuntime,
    id: u64,
    result_json: *const c_char,
    error: *const c_char,
) -> OrionStatus {
    unsafe {
        with(runtime, |r| {
            let result = if error.is_null() {
                Ok(json(result_json)?)
            } else {
                Err(text(error)?.to_owned())
            };
            r.runtime.reply(id, result).map_err(|e| e.to_string())
        })
    }
}
