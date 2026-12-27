use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::{OrionRuntime, OrionStatus, messages};

fn reason(payload: &(dyn Any + Send)) -> String {
    let text = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    messages::panicked(text.unwrap_or(messages::UNKNOWN_PANIC))
}

/// Runs `f`, turning a panic into its message.
pub(crate) fn caught<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|payload| reason(payload.as_ref()))
}

/// Runs `f` on a runtime that has not crashed, or returns `refused`. A panic crashes the runtime.
///
/// # Safety
/// `runtime` must be null or a live runtime.
pub(crate) unsafe fn guarded<T>(
    runtime: *mut OrionRuntime,
    refused: T,
    f: impl FnOnce(&mut OrionRuntime) -> T,
) -> T {
    let Some(runtime) = (unsafe { runtime.as_mut() }).filter(|r| !r.crashed()) else {
        return refused;
    };
    match caught(|| f(runtime)) {
        Ok(value) => value,
        Err(message) => {
            runtime.crash(message);
            refused
        }
    }
}

/// Like `guarded`, for the functions that report a status.
///
/// # Safety
/// `runtime` must be null or a live runtime.
pub(crate) unsafe fn with(
    runtime: *mut OrionRuntime,
    f: impl FnOnce(&mut OrionRuntime) -> Result<(), String>,
) -> OrionStatus {
    if runtime.is_null() {
        return OrionStatus::InvalidArgument;
    }
    unsafe { guarded(runtime, OrionStatus::Crashed, |r| r.run(f)) }
}

#[cfg(test)]
mod tests {
    use std::ffi::{CStr, CString, c_char};
    use std::ptr;

    use super::*;
    use crate::*;

    const COUNTER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/counter/dist");

    fn counter() -> *mut OrionRuntime {
        let dir = CString::new(COUNTER).unwrap();
        let config = OrionConfig {
            abi_version: ORION_ABI_VERSION,
            bundle_dir: dir.as_ptr(),
            host_schema_json: ptr::null(),
            width: 640.0,
            height: 360.0,
            scale: 1.0,
            log: None,
            log_user: ptr::null_mut(),
            community: false,
            memory_limit: 0,
            time_limit_ms: 0,
        };
        let runtime = unsafe { orion_runtime_new(&config, ptr::null_mut(), 0) };
        assert!(!runtime.is_null(), "run `dev.sh build` first");
        let status = unsafe { orion_update(runtime, 0.0, ptr::null_mut()) };
        assert_eq!(status, OrionStatus::Ok);
        runtime
    }

    fn last_error(runtime: *const OrionRuntime) -> String {
        let message = unsafe { CStr::from_ptr(orion_last_error(runtime)) };
        message.to_string_lossy().into_owned()
    }

    fn drawn(runtime: *mut OrionRuntime) -> (usize, u32, u32) {
        let (mut count, mut width, mut height) = (0, 0, 0);
        unsafe { orion_display_list(runtime, &mut count, &mut width, &mut height) };
        (count, width, height)
    }

    fn crashed_counter() -> *mut OrionRuntime {
        let runtime = counter();
        drawn(runtime);
        let status = unsafe { with(runtime, |_| panic!("broken invariant")) };
        assert_eq!(status, OrionStatus::Crashed);
        runtime
    }

    #[test]
    fn a_panic_becomes_a_status_with_its_message() {
        let runtime = crashed_counter();
        assert!(last_error(runtime).contains("broken invariant"));
        unsafe { orion_runtime_free(runtime) };
    }

    #[test]
    fn a_crashed_runtime_refuses_every_later_call() {
        let runtime = crashed_counter();
        let text = c"{}".as_ptr();
        let id = ptr::null_mut();
        let statuses = unsafe {
            [
                orion_update(runtime, 16.0, ptr::null_mut()),
                orion_set_viewport(runtime, 10.0, 10.0, 1.0),
                orion_pointer_move(runtime, 1.0, 1.0, ptr::null_mut()),
                orion_pointer_rest(runtime, 1.0, 1.0),
                orion_pointer_down(runtime, 1.0, 1.0, ptr::null_mut()),
                orion_pointer_up(runtime, 1.0, 1.0, ptr::null_mut()),
                orion_action(runtime, ORION_ACTION_DOWN, ptr::null_mut()),
                orion_touch_start(runtime, 1, 1.0, 1.0, ptr::null_mut()),
                orion_touch_move(runtime, 1, 1.0, 1.0),
                orion_touch_end(runtime, 1, 1.0, 1.0),
                orion_touch_cancel(runtime, 1),
                orion_text_input(runtime, text),
                orion_key(runtime, ORION_KEY_HOME),
                orion_set_reduced_motion(runtime, true),
                orion_set_text_scale(runtime, 2.0),
                orion_set_state(runtime, text, text),
                orion_emit(runtime, text, text),
                orion_reply(runtime, 1, text, ptr::null()),
                orion_grant_permissions(runtime, 0),
                orion_set_image(runtime, text, 1, 1, ptr::null(), id),
                orion_add_font(runtime, text.cast(), 0, text, 400),
            ]
        };
        assert!(statuses.iter().all(|&s| s == OrionStatus::Crashed));
        let mut count = 9;
        let mut rect = [0.0f32; 4];
        unsafe {
            assert!(!orion_scroll(runtime, 1.0, 1.0, 0.0, 1.0));
            assert!(!orion_animating(runtime));
            assert!(!orion_text_input_rect(runtime, rect.as_mut_ptr()));
            assert!(!orion_box_by_class(runtime, text, rect.as_mut_ptr()));
            assert!(orion_accessibility_json(runtime).is_null());
            assert!(orion_text_by_class(runtime, text).is_null());
            assert!(orion_take_commands(runtime, &mut count).is_null());
            assert_eq!(count, 0);
        }
        assert!(last_error(runtime).contains("broken invariant"));
        unsafe { orion_runtime_free(runtime) };
    }

    #[test]
    fn a_crashed_runtime_keeps_its_last_frame() {
        let runtime = counter();
        let before = drawn(runtime);
        unsafe { with(runtime, |_| panic!("broken invariant")) };
        assert!(before.0 > 0);
        assert_eq!(drawn(runtime), before);
        unsafe { orion_runtime_free(runtime) };
    }

    #[test]
    fn a_crash_leaves_other_runtimes_alone() {
        let crashed = crashed_counter();
        let fresh = counter();
        assert!(drawn(fresh).0 > 0);
        unsafe {
            orion_runtime_free(crashed);
            assert_eq!(orion_update(fresh, 16.0, ptr::null_mut()), OrionStatus::Ok);
            orion_runtime_free(fresh);
        }
    }

    #[test]
    fn creating_a_runtime_reports_a_panic_too() {
        let mut error = [0 as c_char; 64];
        let made = caught(|| -> Result<(), String> { panic!("bad font") });
        copy_error(&made.unwrap_err(), error.as_mut_ptr(), error.len());
        let error = unsafe { CStr::from_ptr(error.as_ptr()) };
        assert!(error.to_string_lossy().contains("bad font"));
    }
}
