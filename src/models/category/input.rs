use laravel::http::Request;
use laravel::validation::{DatabaseRules, Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{Category, CategoryTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input]
#[derive(Serialize)]
pub struct CategoryInput {
    /// Omitted keeps the stored parent, `null` puts the Category at the root.
    #[validate(label = "category id")]
    #[serde(serialize_with = "serialize_optional")]
    pub parent_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    /// Omitted keeps the stored slug, blank generates it from the title.
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    /// Omitted keeps the stored file, `null` detaches it.
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<CategoryTextInput>,
}

/// What Create shows.
impl Default for CategoryInput {
    fn default() -> Self {
        Self {
            parent_id: Sometimes::default(),
            title: None,
            slug: Sometimes::default(),
            description: Sometimes::default(),
            image_media_id: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: Category::field_spec().checkbox_default("is_active"),
            seo_title: Sometimes::default(),
            seo_description: Sometimes::default(),
            seo_no_index: Sometimes::default(),
            secondary: None,
        }
    }
}

impl From<&Category> for CategoryInput {
    /// The translated text comes from `extra_values`; the record's own fields are shown here.
    fn from(category: &Category) -> Self {
        Self {
            parent_id: Sometimes::Present(category.parent_id),
            image_media_id: Sometimes::Present(category.image_media_id),
            sort: Sometimes::Present(category.sort),
            is_active: category.is_active,
            ..Self::default()
        }
    }
}

impl ValidatesRequest for CategoryInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The spec has no existence rule for the chosen parent: the input appends it. The save refuses a cycle.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("category").and_then(|id| id.parse().ok());
        let parent_exists: Rule = Rule::exists(Category::id).message("form.invalidCategory").into();

        Ok(Category::field_spec()
            .rules(rules, current_id)
            .field("parent_id", [parent_exists]))
    }
}
