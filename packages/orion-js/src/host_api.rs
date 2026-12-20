use std::fmt;

use crate::messages;

const CARET: char = '^';
const DOT: char = '.';

/// The version of a host's API (`"api"` in the host schema), compared with semver rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ApiVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl ApiVersion {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut parts = text.split(DOT).map(str::parse::<u64>);
        let mut next = || parts.next().and_then(Result::ok);
        match (next(), next(), next(), next()) {
            (Some(major), Some(minor), Some(patch), None) => Ok(Self {
                major,
                minor,
                patch,
            }),
            _ => Err(messages::bad_version(text)),
        }
    }

    /// Whether this version satisfies `range`: `^M.m.p` (same major, at least M.m.p; for 0.x the
    /// minor must match too) or an exact `M.m.p`.
    pub fn satisfies(self, range: &str) -> Result<bool, String> {
        let Some(base) = range.strip_prefix(CARET) else {
            return Ok(self == Self::parse(range)?);
        };
        let base = Self::parse(base)?;
        let same_line = if base.major == 0 {
            self.major == 0 && self.minor == base.minor
        } else {
            self.major == base.major
        };
        Ok(same_line && self >= base)
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}
