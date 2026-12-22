use laravel::http::Request;
use laravel::validation::{DatabaseRules, Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{Widget, WidgetTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;
use crate::models::date_fields::date_text;
use crate::models::page_link::PageLink;

#[laravel::input]
#[derive(Serialize)]
pub struct WidgetInput {
    #[serde(serialize_with = "serialize_optional")]
    pub code: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub date_start: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub date_end: Sometimes<Option<String>>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub subtitle: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub btn_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub icon: Sometimes<Option<String>>,
    /// Omitted keeps the stored image, `null` detaches it.
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub link: Sometimes<Option<String>>,
    pub is_one_time: bool,
    pub is_active: bool,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    // The form never shows the slug and the SEO texts, so the field spec holds no rules for them.
    #[serde(serialize_with = "serialize_optional")]
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<WidgetTextInput>,
}

/// What Create shows.
impl Default for WidgetInput {
    fn default() -> Self {
        let spec = Widget::field_spec();
        Self {
            code: Sometimes::default(),
            date_start: Sometimes::default(),
            date_end: Sometimes::default(),
            title: None,
            subtitle: Sometimes::default(),
            btn_title: Sometimes::default(),
            description: Sometimes::default(),
            icon: Sometimes::default(),
            image_media_id: Sometimes::default(),
            link: Sometimes::default(),
            is_one_time: spec.checkbox_default("is_one_time"),
            is_active: spec.checkbox_default("is_active"),
            sort: Sometimes::default(),
            slug: Sometimes::default(),
            seo_title: Sometimes::default(),
            seo_description: Sometimes::default(),
            seo_no_index: Sometimes::default(),
            secondary: None,
        }
    }
}

impl From<&Widget> for WidgetInput {
    /// The translated text comes from `extra_values`; the record's own fields are shown here.
    fn from(widget: &Widget) -> Self {
        Self {
            code: Sometimes::Present(widget.code.clone()),
            date_start: Sometimes::Present(date_text(widget.date_start)),
            date_end: Sometimes::Present(date_text(widget.date_end)),
            icon: Sometimes::Present(widget.icon.clone()),
            image_media_id: Sometimes::Present(widget.image_media_id),
            is_one_time: widget.is_one_time,
            is_active: widget.is_active,
            sort: Sometimes::Present(widget.sort),
            ..Self::default()
        }
    }
}

impl ValidatesRequest for WidgetInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The spec has neither uniqueness for an optional text nor `PageLink`: the input appends them.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("widget").and_then(|id| id.parse::<u64>().ok());

        Ok(Widget::field_spec()
            .rules(rules, current_id)
            .field(
                "code",
                [Rule::from(
                    Rule::unique(Widget::code).ignore(current_id).message("list.codeTaken"),
                )],
            )
            .field("link", [Rule::custom(PageLink)]))
    }
}
