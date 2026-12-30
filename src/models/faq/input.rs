use laravel::http::Request;
use laravel::validation::{InvalidInput, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{Faq, FaqTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

const DESCRIPTION_REQUIRED: &str = "form.descriptionRequired";

#[laravel::input]
#[derive(Serialize)]
pub struct FaqInput {
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    /// Omitted keeps the stored image, `null` detaches it.
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    // The form never shows the slug, so the field spec holds no rules for it.
    #[serde(serialize_with = "serialize_optional")]
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<std::collections::BTreeMap<String, FaqTextInput>>,
}

/// What Create shows.
impl Default for FaqInput {
    fn default() -> Self {
        Self {
            title: None,
            description: Sometimes::default(),
            image_media_id: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: Faq::field_spec().checkbox_default("is_active"),
            slug: Sometimes::default(),
            seo_title: Sometimes::default(),
            seo_description: Sometimes::default(),
            seo_no_index: Sometimes::default(),
            secondary: None,
        }
    }
}

impl From<&Faq> for FaqInput {
    /// The translated text comes from `extra_values`; the record's own fields are shown here.
    fn from(faq: &Faq) -> Self {
        Self {
            image_media_id: Sometimes::Present(faq.image_media_id),
            sort: Sometimes::Present(faq.sort),
            is_active: faq.is_active,
            ..Self::default()
        }
    }
}

impl ValidatesRequest for FaqInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        // Validation skips an omitted `Sometimes` field, `required` included.
        if self.description.is_missing() {
            return Err(InvalidInput::new().with("description", DESCRIPTION_REQUIRED).into());
        }

        let current_id = request.route("faq").and_then(|id| id.parse().ok());

        Ok(Faq::field_spec().rules(rules, current_id))
    }
}
