use laravel::model::create;
use serde_json::{Map, Value};

use super::{Category, CategoryInput, CategoryTextInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for Category {
    type Input = CategoryInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(category: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        Category::text_form_values(category).await
    }

    async fn create_record(input: CategoryInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: CategoryInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

pub struct CategoryValues {
    texts: Texts<CategoryTextInput>,
}

impl AdminFormProcessor for Category {
    type Prepared = CategoryValues;

    async fn prepare(_: Option<&Self>, mut input: CategoryInput, _: &AdminUser) -> laravel::Result<CategoryValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(CategoryValues { texts })
    }

    async fn insert(_: &CategoryValues) -> laravel::Result<Self> {
        create!(Category {}).await
    }

    /// The record has no column of its own to write yet.
    async fn change(&mut self, _: &CategoryValues) -> laravel::Result<()> {
        Ok(())
    }

    async fn write_dependents(&self, values: &CategoryValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
