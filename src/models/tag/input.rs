use laravel::prelude::Request;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{Tag, TagTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input(fills = Tag)]
#[derive(Default, Serialize)]
pub struct TagInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[fill(skip)]
    #[serde(skip_serializing)]
    pub secondary: Option<TagTextInput>,
}

impl From<&Tag> for TagInput {
    fn from(tag: &Tag) -> Self {
        Self {
            title: Some(tag.translation.title.clone()),
            slug: Sometimes::Present(tag.slug.clone()),
            secondary: None,
        }
    }
}

impl ValidatesRequest for TagInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Tag::field_spec().rules(rules, None))
    }
}
