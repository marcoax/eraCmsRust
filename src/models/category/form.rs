use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value};

use super::{Category, CategoryInput, CategoryTextInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for Category {
    type Input = CategoryInput;

    async fn fields(category: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let mut populated = admin_form::media_uploads(category).await?;
        populated.push((
            "parent_id",
            FieldKind::Select {
                options: Category::options(category.map(|category| category.id)).await?,
            },
        ));

        Ok(Self::field_spec().form_fields_with(populated))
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

#[derive(Fill)]
#[fills(Category)]
pub struct CategoryValues {
    parent_id: Sometimes<Option<u64>>,
    image_media_id: Option<u64>,
    sort: Sometimes<Option<i32>>,
    is_active: bool,
    #[fill(skip)]
    texts: Texts<CategoryTextInput>,
}

impl AdminFormProcessor for Category {
    type Prepared = CategoryValues;

    async fn prepare(
        record: Option<&Self>,
        mut input: CategoryInput,
        _: &AdminUser,
    ) -> laravel::Result<CategoryValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(CategoryValues {
            parent_id: input.parent_id,
            image_media_id: resolve_optional(
                input.image_media_id,
                record.and_then(|category| category.image_media_id),
            ),
            sort: input.sort,
            is_active: input.is_active,
            texts,
        })
    }

    fn media_claims(values: &CategoryValues) -> Vec<(&'static str, Option<u64>)> {
        vec![("image_media_id", values.image_media_id)]
    }

    async fn insert(values: &CategoryValues) -> laravel::Result<Self> {
        create!(Category { ..values }).await
    }

    async fn change(&mut self, values: &CategoryValues) -> laravel::Result<()> {
        if let Sometimes::Present(parent_id) = values.parent_id {
            self.reject_parent_cycle(parent_id).await?;
        }
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &CategoryValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
