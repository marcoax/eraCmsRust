use super::{
    Article,
    article::lock_article_writes,
    coordinates::parse_coordinate,
    date_fields::{parse_date, parse_optional, parse_time},
    media::{CroppedImage, Media, delete_unless_kept},
    translated_text::{no_reserved_slug, translated_fields},
};
use crate::{
    admin_fields::{SORT, resolve_optional},
    admin_form::AdminSection,
    config::website_locales::WebsiteLocales,
};
use laravel::db;
use laravel::model::{BelongsTo, BelongsToMany, Changes, Draft, HasMany, HasOne, create, model, update};
use laravel::numeric::Decimal;
use laravel::time::{
    Timestamp,
    civil::{Date, Time},
};
use laravel::validation::{InvalidInput, Rule, Validate};

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use factory::ExampleFactory;
pub use input::ExampleInput;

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
