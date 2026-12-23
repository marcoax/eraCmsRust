use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value};

use super::{Tag, TagInput, TagTextInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::slug::{available_slug, slug_from_title};
use crate::models::translated_text::{Texts, drop_blank, reject_taken_slug};

impl AdminForm for Tag {
    type Input = TagInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(tag: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        Tag::text_form_values(tag).await
    }

    async fn create_record(input: TagInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: TagInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Tag)]
pub struct TagValues {
    slug: Option<String>,
    #[fill(skip)]
    texts: Texts<TagTextInput>,
}

impl AdminFormProcessor for Tag {
    type Prepared = TagValues;

    /// A new tag always gets a slug; a saved one keeps its own when the request leaves the field out.
    async fn prepare(record: Option<&Self>, mut input: TagInput, _: &AdminUser) -> laravel::Result<TagValues> {
        let config = laravel::config();
        let title = Self::field_spec().submitted_text("title", input.title.clone())?;
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let slug = match record {
            Some(tag) if input.slug.is_missing() => tag.slug.clone(),
            _ => Some(resolve_slug(input.slug, record.map(|tag| tag.id), &title).await?),
        };

        Ok(TagValues { slug, texts })
    }

    async fn insert(values: &TagValues) -> laravel::Result<Self> {
        create!(Tag { ..values })
            .await
            .map_err(|error| reject_taken_slug(error, "slug"))
    }

    async fn change(&mut self, values: &TagValues) -> laravel::Result<()> {
        update!(self { ..values })
            .await
            .map_err(|error| reject_taken_slug(error, "slug"))
    }

    async fn write_dependents(&self, values: &TagValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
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
