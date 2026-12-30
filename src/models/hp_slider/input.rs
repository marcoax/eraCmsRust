use laravel::http::Request;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{HpSlider, HpSliderTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;
use crate::models::page_link::PageLink;

#[laravel::input]
#[derive(Serialize)]
pub struct HpSliderInput {
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub link: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub btn_title: Sometimes<Option<String>>,
    /// Omitted keeps the stored image, `null` detaches it.
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<std::collections::BTreeMap<String, HpSliderTextInput>>,
}

/// What Create shows.
impl Default for HpSliderInput {
    fn default() -> Self {
        Self {
            title: None,
            description: Sometimes::default(),
            link: Sometimes::default(),
            btn_title: Sometimes::default(),
            image_media_id: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: HpSlider::field_spec().checkbox_default("is_active"),
            secondary: None,
        }
    }
}

impl From<&HpSlider> for HpSliderInput {
    /// The translated text comes from `extra_values`; the record's own fields are shown here.
    fn from(slide: &HpSlider) -> Self {
        Self {
            image_media_id: Sometimes::Present(slide.image_media_id),
            sort: Sometimes::Present(slide.sort),
            is_active: slide.is_active,
            ..Self::default()
        }
    }
}

impl ValidatesRequest for HpSliderInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The spec has no `PageLink`: the input appends it.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("hp_slider").and_then(|id| id.parse().ok());

        Ok(HpSlider::field_spec()
            .rules(rules, current_id)
            .field("link", [Rule::custom(PageLink)]))
    }
}
