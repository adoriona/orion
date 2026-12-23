use std::ffi::CStr;
use std::fmt::Display;

use crate::types::ORION_ABI_VERSION;

pub const NULL_STRING: &str = "a string argument is null";
pub const NOT_UTF8: &str = "a string argument is not UTF-8";
pub const NULL_RUNTIME: &CStr = c"the runtime pointer is null";
pub const NULL_CONFIG: &str = "the config pointer is null";

pub const UNKNOWN_PANIC: &str = "no message";

pub fn panicked(reason: &str) -> String {
    format!("the UI crashed: {reason}; free this runtime and create a new one")
}

pub fn bad_json(error: impl Display) -> String {
    format!("not valid JSON: {error}")
}

pub fn abi_mismatch(found: u32) -> String {
    format!(
        "config.abi_version is {found}, this library implements {ORION_ABI_VERSION}: \
         build the host again with the orion.h of this library"
    )
}
