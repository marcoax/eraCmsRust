use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value, json};

use super::{Category, Project, ProjectInput, ProjectTextInput, Tag};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::website_locales::WebsiteLocales;
use crate::models::translated_text::Texts;
use crate::models::{AdminUser, CategoryTranslation, HasTranslations, TagTranslation, TranslationBuilder};

impl AdminForm for Project {
    type Input = ProjectInput;

    async fn fields(project: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let mut populated = admin_form::media_uploads(project).await?;
        populated.push((
            "tags",
            FieldKind::MultipleSelect {
                options: tag_options().await?,
            },
        ));
        populated.push((
            "category_id",
            FieldKind::Select {
                options: category_options().await?,
            },
        ));

        Ok(Self::field_spec().form_fields_with(populated))
    }

    async fn extra_values(project: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        let mut values = Self::text_form_values(project).await?;
        let tags = match project {
            Some(project) => project.tags().query().order_by(Tag::id).pluck(Tag::id).await?,
            None => Vec::new(),
        };
        values.insert("tags".into(), json!(tags));

        Ok(values)
    }

    async fn create_record(input: ProjectInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: ProjectInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

/// Every Tag by its title in the Primary Locale, the order eraCms PHP gives the options of a translated relation.
async fn tag_options() -> laravel::Result<Vec<RelationOption>> {
    let tags = Tag::query()
        .join_translation()
        .order_by(TagTranslation::title)
        .order_by(Tag::id)
        .get()
        .await?;

    Ok(tags.iter().map(|tag| option(tag.id, tag)).collect())
}

async fn category_options() -> laravel::Result<Vec<RelationOption>> {
    let categories = Category::query()
        .join_translation()
        .order_by(CategoryTranslation::title)
        .order_by(Category::id)
        .get()
        .await?;

    Ok(categories
        .iter()
        .map(|category| option(category.id, category))
        .collect())
}

fn option(value: u64, record: &impl HasTranslations) -> RelationOption {
    RelationOption {
        value,
        label: record.primary_title().to_owned(),
    }
}

#[derive(Fill)]
#[fills(Project)]
pub struct ProjectValues {
    category_id: Sometimes<Option<u64>>,
    image_media_id: Option<u64>,
    doc_media_id: Option<u64>,
    video: Sometimes<Option<String>>,
    sort: Sometimes<Option<i32>>,
    is_active: bool,
    /// Omitted keeps the stored tags, an empty list removes them.
    #[fill(skip)]
    tags: Sometimes<Vec<u64>>,
    #[fill(skip)]
    texts: Texts<ProjectTextInput>,
}

impl AdminFormProcessor for Project {
    type Prepared = ProjectValues;

    async fn prepare(record: Option<&Self>, mut input: ProjectInput, _: &AdminUser) -> laravel::Result<ProjectValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(ProjectValues {
            category_id: input.category_id,
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|project| project.image_media_id)),
            doc_media_id: resolve_optional(input.doc_media_id, record.and_then(|project| project.doc_media_id)),
            video: input.video,
            sort: input.sort,
            is_active: input.is_active,
            tags: input.tags,
            texts,
        })
    }

    fn media_claims(values: &ProjectValues) -> Vec<(&'static str, Option<u64>)> {
        vec![
            ("image_media_id", values.image_media_id),
            ("doc_media_id", values.doc_media_id),
        ]
    }

    async fn insert(values: &ProjectValues) -> laravel::Result<Self> {
        create!(Project { ..values }).await
    }

    async fn change(&mut self, values: &ProjectValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &ProjectValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await?;
        if let Sometimes::Present(ids) = &values.tags {
            self.tags().sync(ids).await?;
        }

        Ok(())
    }
}
