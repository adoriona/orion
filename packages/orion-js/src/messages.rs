use std::fmt::{Debug, Display};

pub const JS_PREFIX: &str = "js";
pub const CORE_PREFIX: &str = "core";
pub const HOST_PREFIX: &str = "host";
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
