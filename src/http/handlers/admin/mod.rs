pub mod article_list_changes;
pub mod article_selections;
pub mod articles;
pub mod dashboard;
pub mod media;
pub mod sessions;

use serde::Serialize;
use serde_json::{Map, Value};

/// A toast for the next admin page: its text is a Label key with its parameters, translated by the page.
#[derive(Serialize)]
pub struct Notice {
    kind: &'static str,
    label: &'static str,
    params: Map<String, Value>,
}

impl Notice {
    pub fn success(label: &'static str) -> Self {
        Self {
            kind: "success",
            label,
            params: Map::new(),
        }
    }

    pub fn error(label: &'static str) -> Self {
        Self {
            kind: "error",
            ..Self::success(label)
        }
    }

    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.params.insert(name.to_owned(), value.into());
        self
    }

    pub fn flash(self) -> laravel::Result<()> {
        laravel::inertia::flash("notice", self)
    }
}
