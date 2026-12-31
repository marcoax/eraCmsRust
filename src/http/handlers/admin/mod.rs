pub mod dashboard;
pub mod gallery_media;
pub mod gallery_media_forms;
pub mod gallery_orders;
pub mod impersonations;
pub mod list_changes;
pub mod list_exports;
pub mod list_selections;
pub mod list_suggestions;
pub mod lists;
pub mod media;
pub mod password_reset_links;
pub mod password_resets;
pub mod placeholder_content;
pub mod sections;
pub mod sessions;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::admin_locales::admin_label;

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

/// The Website Locales, the Primary Locale first: the form has a panel for each when there is more than one.
pub(super) fn website_locales() -> Vec<String> {
    let config = laravel::config();
    let locales = config.section::<crate::config::website_locales::WebsiteLocales>();

    std::iter::once(locales.primary.as_str())
        .chain(locales.secondary())
        .map(str::to_owned)
        .collect()
}

pub(super) fn list_query(request: &laravel::http::Request) -> String {
    request
        .uri()
        .query()
        .map_or_else(String::new, |query| format!("?{query}"))
}
