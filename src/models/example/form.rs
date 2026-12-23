use std::collections::HashSet;

use laravel::db;
use laravel::model::{Fill, create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::{Date, Time};
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Map, Value, json};

use super::{Article, Example, ExampleInput, ExampleTextInput};
use crate::admin_fields::SORT;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::website_locales::WebsiteLocales;
use crate::models::article::lock_article_writes;
use crate::models::coordinates::parse_coordinate;
use crate::models::date_fields::{parse_date, parse_optional, parse_time};
use crate::models::media::{CroppedImage, Media};
use crate::models::translated_text::Texts;

/// The fields that show a Field Kind without a column to save it in.
const UNSAVED: [&str; 6] = [
    "password",
    "file_name",
    "multiple_articles",
    "language",
    "email",
    "typed_password",
];

impl AdminForm for Example {
    type Input = ExampleInput;

    async fn fields(example: Option<&Example>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let mut nodes = Article::tree_nodes().await?;
        nodes.sort_by(|a, b| a.title.cmp(&b.title).then(a.id.cmp(&b.id)));
        let options: Vec<_> = nodes
            .iter()
            .map(|node| RelationOption {
                value: node.id,
                label: node.title.clone(),
            })
            .collect();
        let tree = admin_form::parent_tree(nodes, None);
        let upload =
            async |key, media_id: Option<u64>| admin_form::media_upload(Example::SECTION, key, &spec, media_id).await;
        let populated = [
            (
                "article_id",
                FieldKind::Select {
                    options: options.clone(),
                },
            ),
            (
                "article_2_id",
                FieldKind::SearchableSelect {
                    options: options.clone(),
                },
            ),
            ("article_3_id", tree),
            (
                "multiple_articles",
                FieldKind::MultipleSelect {
                    options: options.clone(),
                },
            ),
            (
                "image_media_id",
                upload("image_media_id", example.and_then(|example| example.image_media_id)).await?,
            ),
            (
                "image_crop_media_id",
                admin_form::image_crop(
                    "image_crop",
                    admin_form::SQUARE_CROPPER,
                    example.and_then(|example| example.image_crop_media_id),
                )
                .await?,
            ),
            (
                "doc_media_id",
                upload("doc_media_id", example.and_then(|example| example.doc_media_id)).await?,
            ),
            ("example_articles", FieldKind::RelationCheckboxes { options }),
        ];
        Ok(spec.form_fields_with(populated))
    }

    /// The per-locale fields come from the translated text block, and the checked Articles from their relation. A new
    /// Example starts active. eraCms PHP keeps neither the password nor a file name: the generated password is never
    /// saved, and an Example has no file name. The keys of `UNSAVED` only show their Field Kind.
    async fn extra_values(example: Option<&Example>) -> laravel::Result<Map<String, Value>> {
        let mut values = Example::text_form_values(example).await?;
        let example_articles = match example {
            Some(example) => {
                example
                    .articles()
                    .query()
                    .order_by(Article::id.asc())
                    .pluck(Article::id)
                    .await?
            }
            None => Vec::new(),
        };
        values.insert("example_articles".into(), json!(example_articles));
        values.extend(UNSAVED.map(|key| (key.to_owned(), Value::Null)));
        match example {
            Some(example) => {
                values.insert("created_at".into(), json!(example.created_at.to_string()));
                values.insert("updated_at".into(), json!(example.updated_at.to_string()));
            }
            None => {
                values.insert(
                    "is_active".into(),
                    json!(Self::field_spec().checkbox_default("is_active")),
                );
            }
        }

        Ok(values)
    }

    async fn create_record(input: ExampleInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        Example::save_form(None, input).await
    }

    async fn update_record(self, input: ExampleInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        Example::save_form(Some(self.id), input).await.map(drop)
    }
}

#[derive(Fill)]
#[fills(Example)]
pub struct ExampleValues {
    article_id: Option<u64>,
    article_2_id: Option<u64>,
    article_3_id: Option<u64>,
    date: Sometimes<Option<Date>>,
    date_start: Option<Date>,
    date_end: Option<Date>,
    time: Sometimes<Option<Time>>,
    lat: Option<Decimal>,
    lng: Option<Decimal>,
    code: Sometimes<Option<String>>,
    color: Sometimes<Option<String>>,
    link: Sometimes<Option<String>>,
    image_media_id: Option<u64>,
    doc_media_id: Option<u64>,
    image_crop_media_id: Option<u64>,
    is_active: bool,
    /// `None` keeps the stored position, and puts a new Example last.
    #[fill(skip)]
    sort: Option<i32>,
    #[fill(skip)]
    cropped: Option<Media>,
    #[fill(skip)]
    articles: Vec<u64>,
    #[fill(skip)]
    texts: Texts<ExampleTextInput>,
}

impl ExampleValues {
    /// Stores a new crop, the last step that can fail: the save deletes it if it does not go through.
    async fn new(mut input: ExampleInput) -> laravel::Result<Self> {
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
            Some(image) => Some(Media::store_cropped(&image, Example::SECTION).await?),
            None => None,
        };

        Ok(Self {
            article_id: input.article_id,
            article_2_id: input.article_2_id,
            article_3_id: input.article_3_id,
            date,
            date_start,
            date_end,
            time,
            lat,
            lng,
            code: input.code,
            color: input.color,
            link: input.link,
            image_media_id: input.image_media_id,
            doc_media_id: input.doc_media_id,
            image_crop_media_id: cropped.as_ref().map(|media| media.id).or(input.image_crop_media_id),
            is_active: input.is_active,
            sort: input.sort,
            cropped,
            articles: input.example_articles,
            texts,
        })
    }

    /// Runs under the Article write lock, so no chosen Article is deleted before the save ends.
    async fn validate_articles(&self) -> laravel::Result<()> {
        let singles = [
            ("article_id", self.article_id),
            ("article_2_id", self.article_2_id),
            ("article_3_id", self.article_3_id),
        ];
        let mut ids: Vec<_> = singles
            .iter()
            .filter_map(|(_, id)| *id)
            .chain(self.articles.iter().copied())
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
        if self.articles.iter().any(|id| !existing.contains(id)) {
            errors.add("example_articles", "form.invalidArticles");
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }
        Ok(())
    }
}

impl AdminFormProcessor for Example {
    type Prepared = ExampleValues;

    async fn prepare(
        _: Option<&Self>,
        input: ExampleInput,
        _: &crate::models::AdminUser,
    ) -> laravel::Result<ExampleValues> {
        ExampleValues::new(input).await
    }

    fn media_claims(values: &ExampleValues) -> Vec<(&'static str, Option<u64>)> {
        // A new crop is stored by this save and attached to nothing yet: only a kept one is claimed.
        let kept_crop = values.image_crop_media_id.filter(|_| values.cropped.is_none());
        vec![
            ("image_media_id", values.image_media_id),
            ("doc_media_id", values.doc_media_id),
            ("image_crop_media_id", kept_crop),
        ]
    }

    async fn insert(values: &ExampleValues) -> laravel::Result<Self> {
        let sort = match values.sort {
            Some(sort) => sort,
            None => Example::query()
                .max(Example::sort)
                .await?
                .unwrap_or(-1_i32)
                .checked_add(1)
                .ok_or_else(|| InvalidInput::new().with("sort", "form.sortUnavailable"))?,
        };
        create!(Example { sort: sort, ..values }).await
    }

    async fn change(&mut self, values: &ExampleValues) -> laravel::Result<()> {
        update!(self {
            sort: values.sort.unwrap_or(self.sort),
            ..values
        })
        .await
    }

    async fn write_dependents(&self, values: &ExampleValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await?;
        self.articles().sync(&values.articles).await?;
        Ok(())
    }
}

impl Example {
    /// Saves a new Example, or the one `id` names, retrying a transaction the database cancels.
    pub async fn save_form(id: Option<u64>, input: ExampleInput) -> laravel::Result<Example> {
        let values = ExampleValues::new(input).await?;
        let saved = db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            values.validate_articles().await?;
            match id {
                Some(id) => {
                    let mut example = Example::find_or_fail(id).await?;
                    example.write_changes(&values).await?;
                    Ok(example)
                }
                None => Example::write_new(&values).await,
            }
        })
        .await;
        // An after-commit failure leaves the new crop attached to the saved Example.
        if saved
            .as_ref()
            .is_err_and(|error| error.downcast_ref::<db::AfterCommitError>().is_none())
            && let Some(media) = values.cropped
        {
            let id = media.id;
            if let Err(error) = media.delete().await {
                tracing::error!(media = id, %error, "Cannot delete the crop of a failed save");
            }
        }
        saved
    }
}
