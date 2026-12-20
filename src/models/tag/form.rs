use laravel::db;
use laravel::model::{create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value};

use super::{SLUG, TITLE, Tag, TagInput};
use crate::admin_form::{AdminForm, AdminSection, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::slug::{available_slug, slug_from_title};
use crate::models::translated_text::{drop_blank, reject_taken_slug};

impl AdminForm for Tag {
    type Input = TagInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            Self::field_spec().form_field("title"),
            FormField::text("slug", "field.slug", FieldKind::ClearableInput, &SLUG),
        ])
    }

    async fn extra_values(tag: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        Tag::text_form_values(tag).await
    }

    async fn create_record(mut input: TagInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let title = TITLE.require("title", input.title.clone())?;
        let titles = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let slug = resolve_slug(input.slug, None, &title).await?;
        db::transaction(async |_| {
            let tag = create!(Tag { slug: Some(slug) })
                .await
                .map_err(|error| reject_taken_slug(error, "slug"))?;
            tag.save_texts(&titles).await?;
            Ok(tag)
        })
        .await
    }

    async fn update_record(mut self, mut input: TagInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let title = TITLE.require("title", input.title.clone())?;
        let titles = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        db::transaction(async |_| {
            if matches!(&input.slug, Sometimes::Present(_)) {
                let slug = resolve_slug(input.slug, Some(self.id), &title).await?;
                update!(self { slug: Some(slug) })
                    .await
                    .map_err(|error| reject_taken_slug(error, "slug"))?;
            } else {
                update!(self { ..input }).await?;
            }
            self.save_texts(&titles).await
        })
        .await
    }
}

async fn resolve_slug(input: Sometimes<Option<String>>, id: Option<u64>, title: &str) -> laravel::Result<String> {
    let given = match input {
        Sometimes::Present(value) => drop_blank(value),
        Sometimes::Missing => None,
    };
    let taken = |slug: String| async move {
        Tag::query()
            .filter(Tag::slug.eq(slug))
            .filter(id.map(|id| Tag::id.ne(id)))
            .exists()
            .await
    };
    match given {
        Some(slug) => available_slug(&slug.to_lowercase(), 1, taken).await,
        None => slug_from_title(title, "slug", 1, taken).await,
    }
}
