use std::fmt::{Debug, Display};

pub const JS_PREFIX: &str = "js";
pub const CORE_PREFIX: &str = "core";
pub const HOST_PREFIX: &str = "host";
pub const BUNDLE_PREFIX: &str = "bundle";
pub const LIMIT_PREFIX: &str = "limit";
pub const NO_HOST: &str = "no host schema is set (UiRuntime::set_host)";

pub fn thrown_value(value: impl Debug) -> String {
    format!("thrown value: {value:?}")
}

pub const LIST_TYPE_SHAPE: &str = "a list type is an array with exactly one item type";
pub const SCHEMA_MISSING_MODULES: &str = "host schema has no \"modules\" object";

pub fn bad_type(json: &impl Debug) -> String {
    format!("{json:?} is not a type (use a type name, [type] or {{field: type}})")
}

pub fn unknown_type(name: &str) -> String {
    format!("unknown type \"{name}\" (number, string, boolean, with ? for null)")
}

pub fn wrong_value(path: &str, value: &impl Debug) -> String {
    format!("{path}: {value:?} does not match the schema")
}

pub fn unknown_field(path: &str, field: &str) -> String {
    format!("{path}: field \"{field}\" is not in the schema")
}

pub fn bad_schema(error: impl Display) -> String {
    format!("host schema is not valid JSON: {error}")
}

pub fn schema_version(found: Option<u64>, expected: u64) -> String {
    format!("host schema version {found:?} is not supported (expected {expected})")
}

pub fn unknown_state(key: &str) -> String {
    format!("state key \"{key}\" is not in the host schema")
}

pub fn unknown_event(name: &str) -> String {
    format!("event \"{name}\" is not in the host schema")
}

pub fn unknown_command(name: &str) -> String {
    format!("command \"{name}\" is not in the host schema")
}

pub fn bad_args(id: u64, error: impl Display) -> String {
    format!("command {id}: arguments are not valid JSON: {error}")
}

pub fn unknown_reply(id: u64) -> String {
    format!("reply to command {id}, which is not pending")
}

pub fn unreadable(path: &std::path::Path, error: impl Display) -> String {
    format!("cannot read {}: {error}", path.display())
}

pub fn bad_manifest(error: impl Display) -> String {
    format!("orion.json is not valid JSON: {error}")
}

pub fn newer_contract(wanted: u64, supported: u32) -> String {
    format!("the UI needs CSS contract {wanted}, this runtime supports up to {supported}")
}

pub fn bad_version(text: &str) -> String {
    format!("{text:?} is not a MAJOR.MINOR.PATCH version")
}

pub fn host_api_mismatch(wanted: &str, found: impl Display) -> String {
    format!("the UI needs host API {wanted}, the host provides {found}")
}

pub fn host_api_missing(wanted: &str) -> String {
    format!("the UI needs host API {wanted}, the host schema has no \"api\" version")
}

pub fn unknown_permission(name: &str) -> String {
    format!("unknown permission {name:?}")
}

pub fn unknown_level(command: &str, level: &str) -> String {
    format!("{command}: unknown command level {level:?}, use \"ui\" or \"gameplay\"")
}

pub fn not_permitted(command: &str, permission: &str) -> String {
    format!("{command} needs the {permission} permission")
}

pub fn time_limit(ms: u128) -> String {
    format!("the UI ran longer than its {ms} ms limit and was stopped")
}

pub const OUT_OF_MEMORY: &str = "the UI ran out of its memory limit and was stopped";
pub const ENGINE_OUT_OF_MEMORY: &str = "out of memory";

pub fn bad_png(error: impl Display) -> String {
    format!("not a readable PNG: {error}")
}

pub const PNG_TOO_BIG: &str = "the picture is too large";
pub const PNG_INDEXED: &str = "indexed colours were not expanded";
pub const IMAGE_OUTSIDE: &str = "the path leaves the bundle folder";
pub const IMAGE_NOT_PNG: &str = "only .png files are loaded from the bundle";
pub const PICTURE_GAVE_UP: &str = "the picture could not be read";
pub const NO_IMAGE_FOLDER: &str = "this runtime has no bundle folder for pictures";
pub const BAD_DATA_URL: &str = "the data: URL is not valid base64";

pub fn image_failed(src: &str, reason: &str) -> String {
    format!("<img src={src:?}>: {reason}")
}
