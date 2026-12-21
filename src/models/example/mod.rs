use std::collections::HashSet;

use super::{
    Article,
    article::lock_article_writes,
    coordinates::parse_coordinate,
    date_fields::{date_text, parse_date, parse_optional, parse_time, time_text},
    media::{CroppedImage, Media, ValidCrop, attachment_rules, delete_unless_kept},
    translated_text::{no_reserved_slug, translated_fields},
};
use crate::models::coordinates::coordinate_text;
use crate::{
    admin_fields::{RequiredTextField, SORT, resolve_optional, serialize_optional},
    admin_form::AdminSection,
    config::website_locales::WebsiteLocales,
};
use laravel::db;
use laravel::http::Request;
use laravel::model::{
    BelongsTo, BelongsToMany, Changes, Draft, Faker, HasMany, HasOne, IntoCreate, create, factory, model, update,
};
use laravel::numeric::Decimal;
use laravel::time::{
    Timestamp,
    civil::{Date, Time},
};
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes, Validate, ValidatesRequest};
use serde::Serialize;

mod fields;
mod form;
mod list;

#[model]
pub struct Example {
    pub id: u64,
    pub article_id: Option<u64>,
    pub article_2_id: Option<u64>,
    pub article_3_id: Option<u64>,
    pub date: Option<Date>,
    pub date_start: Option<Date>,
    pub date_end: Option<Date>,
    pub time: Option<Time>,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
    pub code: Option<String>,
    pub color: Option<String>,
    pub link: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub image_crop_media_id: Option<u64>,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
    #[has_one(filter = ExampleTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ExampleTranslation>,
    #[belongs_to_many(table = "example_article")]
    pub articles: BelongsToMany<Article>,
}
translated_fields! {
    record: Example,
    translation: ExampleTranslation(example_id, example),
    text_input: ExampleTextInput,
    input: ExampleInput,
    text_fields: {
        description_2,
        description,
    },
    slug_and_seo: slug(Some(no_reserved_slug)),
    rich_text: [description_2],
}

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

impl Example {
    pub async fn save_form(id: Option<u64>, mut input: ExampleInput) -> laravel::Result<Example> {
        SORT.validate("sort", input.sort).await?;
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let date = parse_optional(&input.date, parse_date)?;
        let date_start = parse_date(input.date_start.as_deref())?;
        let date_end = parse_date(input.date_end.as_deref())?;
        let time = parse_optional(&input.time, parse_time)?;
        let lat = parse_coordinate(input.lat.as_deref())?;
        let lng = parse_coordinate(input.lng.as_deref())?;
        let cropped = match input.image_crop.as_deref().and_then(CroppedImage::of_image) {
            Some(image) => Some(Media::store_cropped(&image, Self::SECTION).await?),
            None => None,
        };
        let image_crop_media_id = cropped.as_ref().map(|media| media.id).or(input.image_crop_media_id);
        let saved = db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            input.validate_articles().await?;
            super::media::validate_attachments::<Self>(input.image_media_id, input.doc_media_id, None, id).await?;
            let example = if let Some(id) = id {
                let mut record = Example::find_or_fail(id).await?;
                let old_image = record.image_media_id;
                let old_doc = record.doc_media_id;
                let old_crop = record.image_crop_media_id;
                if cropped.is_none() && input.image_crop_media_id.is_some_and(|kept| Some(kept) != old_crop) {
                    return Err(InvalidInput::new().with("image_crop_media_id", "media.taken").into());
                }
                let sort = input.sort.unwrap_or(record.sort);
                update!(record {
                    article_id: input.article_id,
                    article_2_id: input.article_2_id,
                    article_3_id: input.article_3_id,
                    date: resolve_optional(date, record.date),
                    date_start: date_start,
                    date_end: date_end,
                    time: resolve_optional(time, record.time),
                    lat: lat.clone(),
                    lng: lng.clone(),
                    code: resolve_optional(input.code.clone(), record.code.clone()),
                    color: resolve_optional(input.color.clone(), record.color.clone()),
                    link: resolve_optional(input.link.clone(), record.link.clone()),
                    image_media_id: input.image_media_id,
                    doc_media_id: input.doc_media_id,
                    image_crop_media_id: image_crop_media_id,
                    sort: sort,
                    is_active: input.is_active
                })
                .await?;
                delete_unless_kept(old_image, input.image_media_id).await?;
                delete_unless_kept(old_doc, input.doc_media_id).await?;
                delete_unless_kept(old_crop, image_crop_media_id).await?;
                record
            } else {
                if cropped.is_none() && input.image_crop_media_id.is_some() {
                    return Err(InvalidInput::new().with("image_crop_media_id", "media.taken").into());
                }
                let sort = match input.sort {
                    Some(sort) => sort,
                    None => Example::query()
                        .max(Example::sort)
                        .await?
                        .unwrap_or(-1_i32)
                        .checked_add(1)
                        .ok_or_else(|| InvalidInput::new().with("sort", "No automatic sort value is available."))?,
                };
                create!(Example {
                    article_id: input.article_id,
                    article_2_id: input.article_2_id,
                    article_3_id: input.article_3_id,
                    date: resolve_optional(date, None),
                    date_start: date_start,
                    date_end: date_end,
                    time: resolve_optional(time, None),
                    lat: lat.clone(),
                    lng: lng.clone(),
                    code: resolve_optional(input.code.clone(), None),
                    color: resolve_optional(input.color.clone(), None),
                    link: resolve_optional(input.link.clone(), None),
                    image_media_id: input.image_media_id,
                    doc_media_id: input.doc_media_id,
                    image_crop_media_id: image_crop_media_id,
                    sort: sort,
                    is_active: input.is_active
                })
                .await?
            };
            example.save_texts(&texts).await?;
            example.articles().sync(&input.example_articles).await?;
            Ok(example)
        })
        .await;
        let media_id = cropped.as_ref().map(|media| media.id);
        // An after-commit failure leaves the new crop attached to the saved Example.
        if saved
            .as_ref()
            .is_err_and(|error| error.downcast_ref::<db::AfterCommitError>().is_none())
            && let Some(media) = cropped
            && let Err(error) = media.delete().await
        {
            tracing::error!(media = media_id, %error, "Cannot delete the crop of a failed save");
        }
        saved
    }
}

impl ExampleInput {
    async fn validate_articles(&self) -> laravel::Result<()> {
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
            errors.add("article_2_id", "Choose an Article.");
        }
        for (field, id) in singles {
            if id.is_some_and(|id| !existing.contains(&id)) {
                errors.add(field, "The selected Article does not exist.");
            }
        }
        if self.example_articles.iter().any(|id| !existing.contains(id)) {
            errors.add("example_articles", "One or more selected Articles do not exist.");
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
        attachment_rules(request, Example::field_spec().rules(rules, None))
    }
}

#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        create!(Example {
            translation: ExampleTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
            },
        })
    }
}
