use laravel::db;
use laravel::model::{create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value};

use super::{SLUG, TITLE, Tag, TagInput, TagTranslation};
use crate::admin_form::{AdminForm, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::slug::{available_slug, slug_from_title};
use crate::models::translated_text::{Texts, drop_blank, reject_taken_slug};
use crate::models::translated_title::{SecondaryTitle, TitleInput, translated_title};

impl AdminForm for Tag {
    type Input = TagInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            Tag::SECONDARY_TITLE.form_field(),
            FormField::text("slug", "field.slug", FieldKind::ClearableInput, &SLUG),
        ])
    }

    async fn extra_values(tag: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        Tag::title_form_values(tag).await
    }

    async fn create_record(mut input: TagInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let (title, titles) = input.take_titles(config.section::<WebsiteLocales>())?;
        let slug = resolve_slug(input.slug, None, &title).await?;
        db::transaction(async |_| {
            let tag = create!(Tag { slug: Some(slug) })
                .await
                .map_err(|error| reject_taken_slug(error, "slug"))?;
            tag.save_titles(&titles).await?;
            Ok(tag)
        })
        .await
    }

    async fn update_record(mut self, mut input: TagInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let (title, titles) = input.take_titles(config.section::<WebsiteLocales>())?;
        db::transaction(async |_| {
            if matches!(&input.slug, Sometimes::Present(_)) {
                let slug = resolve_slug(input.slug, Some(self.id), &title).await?;
                update!(self { slug: Some(slug) })
                    .await
                    .map_err(|error| reject_taken_slug(error, "slug"))?;
            } else {
                update!(self { ..input }).await?;
            }
            self.save_titles(&titles).await
        })
        .await
    }
}

impl TagInput {
    fn take_titles<'a>(&mut self, locales: &'a WebsiteLocales) -> laravel::Result<(String, Texts<'a, TitleInput>)> {
        let title = TITLE.require("title", self.title.take())?;
        let secondary = self.secondary.take().map(|text| TitleInput { title: text.title });
        let titles = Tag::SECONDARY_TITLE.texts(title.clone(), secondary, locales)?;
        Ok((title, titles))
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

translated_title! {
    record: Tag,
    translation: TagTranslation,
    secondary_title: SecondaryTitle::Required(TITLE),
}
