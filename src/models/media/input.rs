use laravel::http::Request;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};

use super::{Media, MediaTextInput};

/// The metadata of a Gallery Media as its edit form submits it: an omitted field keeps the stored value.
#[laravel::input]
#[derive(Default)]
pub struct MediaInput {
    pub title: Option<String>,
    pub alt: Sometimes<Option<String>>,
    pub description: Sometimes<Option<String>>,
    pub media_category_id: Sometimes<Option<u64>>,
    pub lang: Sometimes<Option<String>>,
    pub sort: Sometimes<Option<i32>>,
    pub is_active: Sometimes<bool>,
    pub secondary: Option<std::collections::BTreeMap<String, MediaTextInput>>,
}

impl ValidatesRequest for MediaInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Media::field_spec().rules(rules, None))
    }
}
