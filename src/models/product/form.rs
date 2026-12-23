use laravel::model::{Fill, create, update};
use laravel::numeric::Decimal;
use laravel::validation::Sometimes;
use serde_json::{Map, Value};

use super::fields::has_quantities;
use super::{Category, Product, ProductInput, ProductTextInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for Product {
    type Input = ProductInput;

    async fn fields(product: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let mut populated = admin_form::media_uploads(product).await?;
        populated.push((
            "category_id",
            FieldKind::Select {
                options: Category::options(None).await?,
            },
        ));

        Ok(Self::field_spec().form_fields_with(populated))
    }

    async fn extra_values(product: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        Self::text_form_values(product).await
    }

    async fn create_record(input: ProductInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: ProductInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Product)]
pub struct ProductValues {
    on_sale: bool,
    category_id: u64,
    code: Sometimes<Option<String>>,
    ean13: Sometimes<Option<String>>,
    price: Sometimes<Option<Decimal>>,
    full_price: Sometimes<Option<Decimal>>,
    image_media_id: Option<u64>,
    doc_media_id: Option<u64>,
    video: Sometimes<Option<String>>,
    /// Without the Store the quantities stay as stored, or start from the database defaults.
    quantity: Sometimes<i32>,
    quantity_step: Sometimes<i32>,
    min_quantity: Sometimes<i32>,
    max_quantity: Sometimes<Option<i32>>,
    sort: Sometimes<Option<i32>>,
    is_active: bool,
    #[fill(skip)]
    texts: Texts<ProductTextInput>,
}

impl AdminFormProcessor for Product {
    type Prepared = ProductValues;

    async fn prepare(record: Option<&Self>, mut input: ProductInput, _: &AdminUser) -> laravel::Result<ProductValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let spec = Self::field_spec();
        let has_quantities = has_quantities();
        let quantity = |value: Option<i32>| match value {
            Some(value) if has_quantities => Sometimes::Present(value),
            _ => Sometimes::Missing,
        };

        Ok(ProductValues {
            on_sale: input.on_sale,
            category_id: spec.submitted_relation("category_id", input.category_id)?,
            code: input.code,
            ean13: input.ean13,
            price: spec.submitted_optional_decimal("price", input.price)?,
            full_price: spec.submitted_optional_decimal("full_price", input.full_price)?,
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|product| product.image_media_id)),
            doc_media_id: resolve_optional(input.doc_media_id, record.and_then(|product| product.doc_media_id)),
            video: input.video,
            quantity: quantity(input.quantity),
            quantity_step: quantity(input.quantity_step),
            min_quantity: quantity(input.min_quantity),
            max_quantity: if has_quantities {
                input.max_quantity
            } else {
                Sometimes::Missing
            },
            sort: input.sort,
            is_active: input.is_active,
            texts,
        })
    }

    fn media_claims(values: &ProductValues) -> Vec<(&'static str, Option<u64>)> {
        vec![
            ("image_media_id", values.image_media_id),
            ("doc_media_id", values.doc_media_id),
        ]
    }

    async fn insert(values: &ProductValues) -> laravel::Result<Self> {
        create!(Product { ..values }).await
    }

    async fn change(&mut self, values: &ProductValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &ProductValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
