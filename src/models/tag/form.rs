use laravel::db;
use laravel::model::{create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value, json};

use super::{SLUG, TITLE, Tag, TagInput, TagTranslation};
use crate::admin_form::{AdminForm, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::slug::{available_slug, slug_from_title};
use crate::models::translated_text::{drop_blank, reject_taken_slug};

impl AdminForm for Tag {
    type Input = TagInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::text("title", "field.title", FieldKind::Input, &TITLE).required_in_each_locale(),
            FormField::text("slug", "field.slug", FieldKind::ClearableInput, &SLUG),
        ])
    }

    async fn extra_values(tag: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        if let Some(locale) = laravel::config().section::<WebsiteLocales>().secondary() {
            let title = tag.and_then(|tag| tag.title_in(locale)).unwrap_or_default();
            values.insert("secondary".into(), json!({ "title": title }));
        }
        Ok(values)
    }

    async fn create_record(mut input: TagInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let titles = input.take_titles(config.section::<WebsiteLocales>())?;
        let slug = resolve_slug(input.slug, None, &titles[0].1).await?;
        db::transaction(async |_| {
            let tag = create!(Tag { slug: slug })
                .await
                .map_err(|error| reject_taken_slug(error, "slug"))?;
            tag.save_titles(titles).await?;
            Ok(tag)
        })
        .await
    }

    async fn update_record(mut self, mut input: TagInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let titles = input.take_titles(config.section::<WebsiteLocales>())?;
        db::transaction(async |_| {
            if matches!(&input.slug, Sometimes::Present(_)) {
                let slug = resolve_slug(input.slug, Some(self.id), &titles[0].1).await?;
                update!(self { slug: slug })
                    .await
                    .map_err(|error| reject_taken_slug(error, "slug"))?;
            } else {
                update!(self { ..input }).await?;
            }
            self.save_titles(titles).await
        })
        .await
    }
}

impl TagInput {
    fn take_titles<'a>(&mut self, locales: &'a WebsiteLocales) -> laravel::Result<Vec<(&'a str, String)>> {
        let primary = TITLE.require("title", self.title.take())?;
        let mut titles = vec![(locales.primary.as_str(), primary)];
        if let Some(locale) = locales.secondary() {
            let title = TITLE.require("secondary.title", self.secondary.take().and_then(|text| text.title))?;
            titles.push((locale, title));
        }
        Ok(titles)
    }
}

impl Tag {
    async fn save_titles(&self, titles: Vec<(&str, String)>) -> laravel::Result<()> {
        for (locale, title) in titles {
            let existing = self
                .translations()
                .filter(TagTranslation::locale.eq(locale))
                .first()
                .await?;
            if let Some(mut text) = existing {
                update!(text { title: title }).await?;
            } else {
                create!(TagTranslation {
                    tag_id: self.id,
                    locale: locale,
                    title: title
                })
                .await?;
            }
        }
        Ok(())
    }
}

async fn resolve_slug(
    input: Sometimes<Option<String>>,
    id: Option<u64>,
    title: &str,
) -> laravel::Result<Option<String>> {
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
    let slug = match given {
        Some(slug) => available_slug(&slug.to_lowercase(), 1, taken).await?,
        None => slug_from_title(title, "slug", 1, taken).await?,
    };
    Ok(Some(slug))
}
