use std::collections::HashMap;

use laravel::model::{BelongsTo, Changes, Draft, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rule, Validate};

use super::translated_text::{no_reserved_slug, translated_fields};
use super::{Product, TranslationBuilder, lock_table_writes};
use crate::admin_form::{RelationOption, ancestors_from};
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use input::CategoryInput;

/// What a Project or a Product is filed under. Categories nest through `parent_id`.
#[model]
pub struct Category {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub image_media_id: Option<u64>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<CategoryTranslation>,
    #[has_one(filter = CategoryTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<Option<CategoryTranslation>>,
    #[has_many]
    pub products: HasMany<Product>,
}

translated_fields! {
    record: Category,
    translation: CategoryTranslation(category_id, category),
    text_input: CategoryTextInput,
    input: CategoryInput,
    text_fields: { description, },
    slug_and_seo: slug(Some(no_reserved_slug)),
    rich_text: [description],
}

impl Category {
    /// The Categories a relation offers, by title in the Primary Locale, the order eraCms PHP gives the options of a
    /// translated relation. As a parent of `child`, neither it nor its descendants are offered.
    pub(super) async fn options(child: Option<u64>) -> laravel::Result<Vec<RelationOption>> {
        let categories = Category::query()
            .left_join_translation()
            .order_by(CategoryTranslation::title)
            .order_by(Category::id)
            .get()
            .await?;
        let parents: HashMap<u64, Option<u64>> = categories
            .iter()
            .map(|category| (category.id, category.parent_id))
            .collect();

        let mut options = Vec::new();
        for category in &categories {
            let Some(text) = category.translation.as_ref() else {
                continue;
            };
            if let Some(child) = child {
                let parent_of = |id| std::future::ready(Ok(parents.get(&id).copied().flatten()));
                if ancestors_from(Some(category.id), parent_of).await?.contains(&child) {
                    continue;
                }
            }
            options.push(RelationOption {
                value: category.id,
                label: text.title.clone(),
            });
        }

        Ok(options)
    }

    /// Refuses a parent that is the Category itself or one of its descendants. The lock keeps the hierarchy as read
    /// until the save ends.
    async fn reject_parent_cycle(&self, parent_id: Option<u64>) -> laravel::Result<()> {
        lock_table_writes::<Category>().await?;
        let parent_of = async |id| Ok(Category::find(id).await?.and_then(|category| category.parent_id));
        if ancestors_from(parent_id, parent_of).await?.contains(&self.id) {
            return Err(InvalidInput::new().with("parent_id", "form.categoryCycle").into());
        }

        Ok(())
    }
}
