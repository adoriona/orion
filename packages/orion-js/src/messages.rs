use std::fmt::Debug;

pub const JS_PREFIX: &str = "js";
pub const CORE_PREFIX: &str = "core";

pub fn thrown_value(value: impl Debug) -> String {
    format!("thrown value: {value:?}")
}
