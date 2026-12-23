use laravel::http::Request;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;

use super::{Category, CategoryTextInput};
use crate::admin_fields::RequiredTextField;
use crate::admin_form::AdminSection;

#[laravel::input]
#[derive(Default, Serialize)]
pub struct CategoryInput {
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<CategoryTextInput>,
}

impl From<&Category> for CategoryInput {
    /// The translated text comes from `extra_values`.
    fn from(_: &Category) -> Self {
        Self::default()
    }
}

impl ValidatesRequest for CategoryInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Category::field_spec().rules(rules, None))
    }
}
