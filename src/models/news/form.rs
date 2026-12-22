use laravel::db;
use laravel::model::{create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value, json};

use super::{News, NewsInput, Tag};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminSection, FieldKind, FormField};
use crate::admin_list::today;
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::date_fields::{date_text, parse_date, parse_optional};
use crate::models::media::claim_media;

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

    async fn create_record(mut input: NewsInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let published_at = resolve_optional(parse_optional(&input.published_at, parse_date)?, None);
        let link = resolve_optional(input.link, None);
        let video = resolve_optional(input.video, None);
        let image = resolve_optional(input.image_media_id, None);
        let doc = resolve_optional(input.doc_media_id, None);
        let sort = resolve_optional(input.sort, None);

        db::transaction(async |_| {
            claim_media::<Self>(None, &[("image_media_id", image), ("doc_media_id", doc)]).await?;
            let news = create!(News {
                published_at: published_at,
                link: link.clone(),
                video: video.clone(),
                image_media_id: image,
                doc_media_id: doc,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;
            news.save_texts(&texts).await?;
            news.sync_tags(&input.tags).await?;

            Ok(news)
        })
        .await
    }

    async fn update_record(mut self, mut input: NewsInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let published_at = resolve_optional(parse_optional(&input.published_at, parse_date)?, self.published_at);
        let link = resolve_optional(input.link, self.link.clone());
        let video = resolve_optional(input.video, self.video.clone());
        let image = resolve_optional(input.image_media_id, self.image_media_id);
        let doc = resolve_optional(input.doc_media_id, self.doc_media_id);
        let sort = resolve_optional(input.sort, self.sort);

        db::transaction(async |_| {
            claim_media::<Self>(Some(self.id), &[("image_media_id", image), ("doc_media_id", doc)]).await?;
            update!(self {
                published_at: published_at,
                link: link.clone(),
                video: video.clone(),
                image_media_id: image,
                doc_media_id: doc,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;
            self.save_texts(&texts).await?;
            self.sync_tags(&input.tags).await
        })
        .await
    }
}

impl News {
    async fn sync_tags(&self, tags: &Sometimes<Vec<u64>>) -> laravel::Result<()> {
        if let Sometimes::Present(ids) = tags {
            self.tags().sync(ids).await?;
        }

        Ok(())
    }
}
