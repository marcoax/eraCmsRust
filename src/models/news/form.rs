use laravel::model::{Fill, create, update};
use laravel::time::civil::Date;
use laravel::validation::Sometimes;
use serde_json::{Map, Value, json};

use super::{News, NewsInput, NewsTextInput, Tag};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField};
use crate::admin_list::today;
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::date_fields::{date_text, parse_date, parse_optional};
use crate::models::translated_text::Texts;

impl AdminForm for News {
    type Input = NewsInput;

    async fn fields(record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let upload = async |key, stored: Option<u64>| admin_form::media_upload(Self::SECTION, key, &spec, stored).await;
        let populated = [
            (
                "tags",
                FieldKind::MultipleSelect {
                    options: super::list::tag_options(|value, label| admin_form::RelationOption { value, label })
                        .await?,
                },
            ),
            (
                "image_media_id",
                upload("image_media_id", record.and_then(|news| news.image_media_id)).await?,
            ),
            (
                "doc_media_id",
                upload("doc_media_id", record.and_then(|news| news.doc_media_id)).await?,
            ),
        ];

        Ok(spec.form_fields_with(populated))
    }

    /// A new record starts with today as its publication date, as in eraCms PHP.
    async fn extra_values(record: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        let mut values = Self::text_form_values(record).await?;
        let tags = match record {
            Some(news) => news.tags().query().order_by(Tag::id).pluck(Tag::id).await?,
            None => {
                values.insert("published_at".into(), json!(date_text(Some(today()?))));
                Vec::new()
            }
        };
        values.insert("tags".into(), json!(tags));

        Ok(values)
    }

    async fn create_record(input: NewsInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: NewsInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(News)]
pub struct NewsValues {
    published_at: Sometimes<Option<Date>>,
    link: Sometimes<Option<String>>,
    video: Sometimes<Option<String>>,
    image_media_id: Option<u64>,
    doc_media_id: Option<u64>,
    sort: Sometimes<Option<i32>>,
    is_active: bool,
    /// Omitted keeps the stored tags, an empty list removes them.
    #[fill(skip)]
    tags: Sometimes<Vec<u64>>,
    #[fill(skip)]
    texts: Texts<NewsTextInput>,
}

impl AdminFormProcessor for News {
    type Prepared = NewsValues;

    async fn prepare(record: Option<&Self>, mut input: NewsInput, _: &AdminUser) -> laravel::Result<NewsValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(NewsValues {
            published_at: parse_optional(&input.published_at, parse_date)?,
            link: input.link,
            video: input.video,
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|news| news.image_media_id)),
            doc_media_id: resolve_optional(input.doc_media_id, record.and_then(|news| news.doc_media_id)),
            sort: input.sort,
            is_active: input.is_active,
            tags: input.tags,
            texts,
        })
    }

    fn media_claims(values: &NewsValues) -> Vec<(&'static str, Option<u64>)> {
        vec![
            ("image_media_id", values.image_media_id),
            ("doc_media_id", values.doc_media_id),
        ]
    }

    async fn insert(values: &NewsValues) -> laravel::Result<Self> {
        create!(News { ..values }).await
    }

    async fn change(&mut self, values: &NewsValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &NewsValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await?;
        if let Sometimes::Present(ids) = &values.tags {
            self.tags().sync(ids).await?;
        }

        Ok(())
    }
}
