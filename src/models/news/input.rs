use laravel::http::Request;
use laravel::validation::{Field, Rule, RuleError, Rules, Sometimes, ValidatesRequest, ValidationRule};
use serde::Serialize;

use super::{News, NewsTextInput, Tag};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;
use crate::models::date_fields::date_text;
use crate::models::page_link::PageLink;

#[laravel::input]
#[derive(Serialize)]
pub struct NewsInput {
    #[serde(serialize_with = "serialize_optional")]
    pub published_at: Sometimes<Option<String>>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub subtitle: Sometimes<Option<String>>,
    /// Omitted keeps the stored slug, blank generates it from the title.
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    /// Omitted keeps the stored tags, an empty list removes them. Shown by the form through `extra_values`.
    #[serde(skip_serializing)]
    pub tags: Sometimes<Vec<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub link: Sometimes<Option<String>>,
    /// Omitted keeps the stored file, `null` detaches it, as for `doc_media_id`.
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub doc_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub video: Sometimes<Option<String>>,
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
    pub secondary: Option<NewsTextInput>,
}

/// What Create shows, with the publication date `extra_values` proposes.
impl Default for NewsInput {
    fn default() -> Self {
        Self {
            published_at: Sometimes::default(),
            title: None,
            subtitle: Sometimes::default(),
            slug: Sometimes::default(),
            description: Sometimes::default(),
            tags: Sometimes::default(),
            link: Sometimes::default(),
            image_media_id: Sometimes::default(),
            doc_media_id: Sometimes::default(),
            video: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: News::field_spec().checkbox_default("is_active"),
            seo_title: Sometimes::default(),
            seo_description: Sometimes::default(),
            seo_no_index: Sometimes::default(),
            secondary: None,
        }
    }
}

impl From<&News> for NewsInput {
    /// The translated text and the tags come from `extra_values`; the record's own fields are shown here.
    fn from(news: &News) -> Self {
        Self {
            published_at: Sometimes::Present(date_text(news.published_at)),
            link: Sometimes::Present(news.link.clone()),
            image_media_id: Sometimes::Present(news.image_media_id),
            doc_media_id: Sometimes::Present(news.doc_media_id),
            video: Sometimes::Present(news.video.clone()),
            sort: Sometimes::Present(news.sort),
            is_active: news.is_active,
            ..Self::default()
        }
    }
}

impl ValidatesRequest for NewsInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The spec has neither `PageLink` nor the existence of the chosen tags: the input appends them.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("news").and_then(|id| id.parse().ok());
        let rules = News::field_spec()
            .rules(rules, current_id)
            .field("link", [Rule::custom(PageLink)]);

        Ok(match &self.tags {
            Sometimes::Present(chosen) => rules.field("tags", [Rule::custom(ExistingTags(chosen.clone()))]),
            Sometimes::Missing => rules,
        })
    }
}

/// Passes when every chosen tag exists.
struct ExistingTags(Vec<u64>);

impl ValidationRule for ExistingTags {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let mut chosen = self.0.clone();
        chosen.sort_unstable();
        chosen.dedup();
        // The database refuses a number beyond its integers instead of finding nothing.
        let storable = chosen.iter().all(|&id| i64::try_from(id).is_ok());
        if storable && Tag::query().filter(Tag::id.is_in(&chosen)).count().await? as usize == chosen.len() {
            Ok(())
        } else {
            Err(field.reject("form.invalidTags"))
        }
    }
}
