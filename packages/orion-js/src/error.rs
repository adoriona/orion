use std::fmt;

use rquickjs::{Ctx, Value};

use crate::messages;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsError {
    pub message: String,
    pub stack: Option<String>,
    /// The UI hit its memory or time limit; the runtime refuses further work.
    pub limit: bool,
}

impl JsError {
    pub(crate) fn plain(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            stack: None,
            limit: false,
        }
    }

    pub(crate) fn limit(message: impl Into<String>) -> Self {
        Self {
            limit: true,
            ..Self::plain(message)
        }
    }

    pub(crate) fn caught(value: Value<'_>) -> Self {
        if let Some(exception) = value.as_exception() {
            return Self {
                message: exception.message().unwrap_or_default(),
                stack: exception.stack(),
                limit: false,
            };
        }
        match value.as_string() {
            Some(s) => Self::plain(s.to_string().unwrap_or_default()),
            None => Self::plain(messages::thrown_value(&value)),
        }
    }

    pub(crate) fn from_engine(ctx: &Ctx<'_>, error: rquickjs::Error) -> Self {
        match error {
            rquickjs::Error::Exception => Self::caught(ctx.catch()),
            other => Self::plain(other.to_string()),
        }
    }
}

impl fmt::Display for JsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        if let Some(stack) = self.stack.as_deref().filter(|s| !s.is_empty()) {
            write!(f, "\n{stack}")?;
        }
        Ok(())
    }
}

impl std::error::Error for JsError {}

#[derive(Debug)]
pub enum Error {
    Js(JsError),
    Core(orion_core::Error),
    Host(String),
    Bundle(String),
    Limit(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Js(e) => write!(f, "{}: {e}", messages::JS_PREFIX),
            Error::Core(e) => write!(f, "{}: {e}", messages::CORE_PREFIX),
            Error::Host(e) => write!(f, "{}: {e}", messages::HOST_PREFIX),
            Error::Bundle(e) => write!(f, "{}: {e}", messages::BUNDLE_PREFIX),
            Error::Limit(e) => write!(f, "{}: {e}", messages::LIMIT_PREFIX),
        }
    }
}

impl std::error::Error for Error {}

impl From<JsError> for Error {
    fn from(e: JsError) -> Self {
        if e.limit {
            Error::Limit(e.message)
        } else {
            Error::Js(e)
        }
    }
}

impl From<orion_core::Error> for Error {
    fn from(e: orion_core::Error) -> Self {
        Error::Core(e)
    }
}
