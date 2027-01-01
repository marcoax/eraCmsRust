use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value};

use super::{Category, CategoryInput};
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, FormTexts};
use crate::models::{AdminUser, HasTree, lock_table_writes};

impl AdminForm for Category {
    type Input = CategoryInput;

    async fn fields(category: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let mut populated = admin_form::media_uploads(category).await?;
        populated.push((
            "parent_id",
            FieldKind::tree::<Category>(category.map(|category| category.id)).await?,
        ));

        Ok(Self::field_spec().form_fields_with(populated))
    }

    async fn extra_values(category: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        Category::text_form_values(category).await
    }
}

#[derive(Fill)]
#[fills(Category)]
pub struct CategoryValues {
    parent_id: Sometimes<Option<u64>>,
    image_media_id: Sometimes<Option<u64>>,
    sort: Sometimes<Option<i32>>,
    is_active: bool,
}

impl AdminFormProcessor for Category {
    type Prepared = CategoryValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(_: Option<&Self>, input: CategoryInput, _: &AdminUser) -> laravel::Result<CategoryValues> {
        Ok(CategoryValues {
            parent_id: input.parent_id,
            image_media_id: input.image_media_id,
            sort: input.sort,
            is_active: input.is_active,
        })
    }

    async fn insert(values: &CategoryValues) -> laravel::Result<Self> {
        if let Sometimes::Present(parent_id) = values.parent_id {
            lock_table_writes::<Category>().await?;
            Category::reject_invalid_parent(None, parent_id).await?;
        }
        create!(Category { ..values }).await
    }

    async fn change(&mut self, values: &CategoryValues) -> laravel::Result<()> {
        if let Sometimes::Present(parent_id) = values.parent_id {
            lock_table_writes::<Category>().await?;
            Category::reject_invalid_parent(Some(self.id), parent_id).await?;
        }
        update!(self { ..values }).await
    }
}
