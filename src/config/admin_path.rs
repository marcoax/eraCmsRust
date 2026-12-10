use std::fmt;
use std::str::FromStr;

use laravel::config::Section;

const MIN_LENGTH: usize = 8;

/// First path segments the application already answers on, routes and static mounts alike.
pub(crate) const RESERVED_PREFIXES: [&str; 8] = [
    "api",
    "up",
    "storage",
    "media",
    "build",
    "admin",
    "broadcasting",
    "_workflow",
];

#[derive(Debug, Clone, Section)]
pub struct AdminPath {
    #[env("ERACMS_ADMIN_PATH", default = Prefix("admin-era".to_owned()))]
    pub prefix: Prefix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefix(String);

impl Prefix {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn contains(&self, path: &str) -> bool {
        path.strip_prefix('/')
            .and_then(|path| path.strip_prefix(self.as_str()))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

impl fmt::Display for Prefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Prefix {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if RESERVED_PREFIXES.contains(&value) {
            return Err("it is a reserved prefix of the application");
        }
        if value.contains('/') {
            return Err("it must not contain `/`");
        }
        if value.chars().count() < MIN_LENGTH {
            return Err("it must be at least 8 characters long");
        }
        if !value
            .chars()
            .all(|character| matches!(character, 'a'..='z' | '0'..='9' | '-'))
        {
            return Err("it may only contain lowercase letters, numbers and hyphens");
        }
        if value.starts_with('-') || value.ends_with('-') {
            return Err("it must not start or end with a hyphen");
        }
        if value.contains("--") {
            return Err("its hyphens must be single");
        }

        Ok(Self(value.to_owned()))
    }
}
