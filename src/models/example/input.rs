use std::collections::HashSet;

use laravel::http::Request;
use laravel::validation::{InvalidInput, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{Example, ExampleTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;
use crate::models::{
    Article,
    coordinates::coordinate_text,
    date_fields::{date_text, time_text},
    media::ValidCrop,
};
#[laravel::input]
#[derive(Debug, Default, Clone, Serialize)]
pub struct ExampleInput {
    pub article_id: Option<u64>,
    pub article_2_id: Option<u64>,
    pub article_3_id: Option<u64>,
    #[serde(default)]
    pub example_articles: Vec<u64>,
    #[serde(serialize_with = "serialize_optional")]
    pub date: Sometimes<Option<String>>,
    pub date_start: Option<String>,
    pub date_end: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub time: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub code: Sometimes<Option<String>>,
    pub lat: Option<String>,
    pub lng: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub color: Sometimes<Option<String>>,
    #[validate(label = "external url")]
    #[serde(serialize_with = "serialize_optional")]
    pub link: Sometimes<Option<String>>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    /// The cropped image the Example keeps: only its own, or none.
    pub image_crop_media_id: Option<u64>,
    /// A new crop, as a data URI, which replaces the kept one.
    #[validate(ValidCrop)]
    pub image_crop: Option<String>,
    pub sort: Option<i32>,
    pub is_active: bool,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description_2: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`.
    #[serde(skip_serializing)]
    pub secondary: Option<ExampleTextInput>,
}

impl ExampleInput {
    /// An input with only its title, for code that builds one outside a request.
    pub fn titled(title: &str) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::default()
        }
    }
}

impl From<&Example> for ExampleInput {
    /// The Example's own fields as the form shows them: its text and its Articles come from `extra_values`.
    fn from(example: &Example) -> Self {
        Self {
            article_id: example.article_id,
            article_2_id: example.article_2_id,
            article_3_id: example.article_3_id,
            date: Sometimes::Present(date_text(example.date)),
            date_start: date_text(example.date_start),
            date_end: date_text(example.date_end),
            time: Sometimes::Present(time_text(example.time)),
            code: Sometimes::Present(example.code.clone()),
            lat: coordinate_text(example.lat.as_ref()),
            lng: coordinate_text(example.lng.as_ref()),
            color: Sometimes::Present(example.color.clone()),
            link: Sometimes::Present(example.link.clone()),
            image_media_id: example.image_media_id,
            doc_media_id: example.doc_media_id,
            image_crop_media_id: example.image_crop_media_id,
            sort: Some(example.sort),
            is_active: example.is_active,
            ..Self::default()
        }
    }
}

impl ExampleInput {
    pub(super) async fn validate_articles(&self) -> laravel::Result<()> {
        let singles = [
            ("article_id", self.article_id),
            ("article_2_id", self.article_2_id),
            ("article_3_id", self.article_3_id),
        ];
        let mut ids: Vec<_> = singles
            .iter()
            .filter_map(|(_, id)| *id)
            .chain(self.example_articles.iter().copied())
            .filter(|&id| i64::try_from(id).is_ok())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let mut existing = HashSet::with_capacity(ids.len());
        for chunk in ids.chunks(1_000) {
            existing.extend(
                Article::query()
                    .filter(Article::id.is_in(chunk))
                    .pluck(Article::id)
                    .await?,
            );
        }

        let mut errors = InvalidInput::new();
        if self.article_2_id.is_none() {
            errors.add("article_2_id", "form.articleRequired");
        }
        for (field, id) in singles {
            if id.is_some_and(|id| !existing.contains(&id)) {
                errors.add(field, "form.invalidArticle");
            }
        }
        if self.example_articles.iter().any(|id| !existing.contains(id)) {
            errors.add("example_articles", "form.invalidArticles");
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }
        Ok(())
    }
}

impl ValidatesRequest for ExampleInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("example").and_then(|id| id.parse().ok());
        Ok(Example::field_spec().rules(rules, current_id))
    }
}
