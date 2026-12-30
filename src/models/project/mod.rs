use laravel::model::{BelongsTo, BelongsToMany, Changes, Draft, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::tag::taggable;
use super::translated_text::{no_reserved_slug, translated_fields};
use super::{Category, Tag};
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;
mod presenter;

pub use input::ProjectInput;

#[model]
pub struct Project {
    pub id: u64,
    pub category_id: Option<u64>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub video: Option<String>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<ProjectTranslation>,
    #[has_one(filter = ProjectTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ProjectTranslation>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to_many(table = "project_tag")]
    pub tags: BelongsToMany<Tag>,
}

taggable!(Project);

translated_fields! {
    record: Project,
    translation: ProjectTranslation(project_id, project),
    text_input: ProjectTextInput,
    input: ProjectInput,
    text_fields: {
        #[validate(max_length(255), label = "subtitle")]
        subtitle,
        #[validate(label = "project abstract")]
        r#abstract,
        #[validate(label = "description")]
        description,
        #[validate(max_length(255), label = "permalink")]
        permalink,
    },
    slug_and_seo: slug(Some(no_reserved_slug)),
    generated_when_blank: { permalink: Project::full_slug },
    rich_text: [r#abstract, description],
}
