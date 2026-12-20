// Each test binary uses a different subset of these helpers.
#![allow(dead_code)]

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use orion_capi::*;

pub const COUNTER_DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/counter/dist");
pub const SHOP_DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/shop/dist");
pub const SHOP_SCHEMA: &str = include_str!("../../../../apps/shop/host.schema.json");
pub const SETTINGS_DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/settings/dist");
pub const DEMO_SCHEMA: &str = include_str!("../../../../apps/demo/host.schema.json");
pub const HANG_AFTER_LOAD: &str = "setTimeout(() => { for (;;) {} }, 0);";
pub const TIME_LIMIT_MS: u32 = 20;
pub const ERROR_LEN: usize = 256;

pub struct Runtime(pub *mut OrionRuntime);

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe { orion_runtime_free(self.0) };
    }
}

pub fn config(dir: &CStr) -> OrionConfig {
    OrionConfig {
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
    }
}

pub fn create(config: &OrionConfig) -> Result<Runtime, String> {
    let mut error = [0 as c_char; ERROR_LEN];
    let runtime = unsafe { orion_runtime_new(config, error.as_mut_ptr(), ERROR_LEN) };
    if runtime.is_null() {
        let message = unsafe { CStr::from_ptr(error.as_ptr()) };
        return Err(message.to_string_lossy().into_owned());
    }
    Ok(Runtime(runtime))
}

pub fn counter() -> Runtime {
    let dir = CString::new(COUNTER_DIST).unwrap();
    create(&config(&dir)).expect("counter bundle loads (run `dev.sh build` first)")
}

pub fn frame(runtime: &Runtime, now_ms: f64) -> bool {
    let mut changed = false;
    let status = unsafe { orion_update(runtime.0, now_ms, &mut changed) };
    assert_eq!(status, OrionStatus::Ok);
    changed
}

pub fn text(runtime: &Runtime, class: &str) -> Option<String> {
    let class = CString::new(class).unwrap();
    let text = unsafe { orion_text_by_class(runtime.0, class.as_ptr()) };
    (!text.is_null()).then(|| {
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    })
}

pub fn last_error(runtime: &Runtime) -> String {
    unsafe { CStr::from_ptr(orion_last_error(runtime.0)) }
        .to_string_lossy()
        .into_owned()
}
