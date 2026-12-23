use laravel::http::Request;
use laravel::validation::{DatabaseRules, Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;
use serde_json::{Value, json};

use super::fields::has_quantities;
use super::{Category, Product, ProductTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input]
#[derive(Serialize)]
pub struct ProductInput {
    pub on_sale: bool,
    pub category_id: Option<u64>,
    /// Omitted keeps the stored value, blank clears it, as for every `Sometimes` below.
    #[validate(label = "sku")]
    #[serde(serialize_with = "serialize_optional")]
    pub code: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub ean13: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub price: Sometimes<Option<Value>>,
    #[serde(serialize_with = "serialize_optional")]
    pub full_price: Sometimes<Option<Value>>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    /// Blank generates it from the title.
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub permalink: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub subtitle: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub doc_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub video: Sometimes<Option<String>>,
    /// Ignored with the other quantities while the Store is off.
    pub quantity: Option<i32>,
    pub quantity_step: Option<i32>,
    pub min_quantity: Option<i32>,
    #[serde(serialize_with = "serialize_optional")]
    pub max_quantity: Sometimes<Option<i32>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<ProductTextInput>,
}

/// What Create shows.
impl Default for ProductInput {
    fn default() -> Self {
        let spec = Product::field_spec();
        Self {
            on_sale: spec.checkbox_default("on_sale"),
            category_id: None,
            code: Sometimes::default(),
            ean13: Sometimes::default(),
            price: Sometimes::default(),
            full_price: Sometimes::default(),
            title: None,
            slug: Sometimes::default(),
            permalink: Sometimes::default(),
            subtitle: Sometimes::default(),
            description: Sometimes::default(),
            image_media_id: Sometimes::default(),
            doc_media_id: Sometimes::default(),
            video: Sometimes::default(),
            quantity: Some(0),
            quantity_step: Some(1),
            min_quantity: Some(1),
            max_quantity: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: spec.checkbox_default("is_active"),
            seo_title: Sometimes::default(),
            seo_description: Sometimes::default(),
            seo_no_index: Sometimes::default(),
            secondary: None,
        }
    }
}

impl From<&Product> for ProductInput {
    /// The translated text comes from `extra_values`; the record's own fields are shown here.
    fn from(product: &Product) -> Self {
        Self {
            on_sale: product.on_sale,
            category_id: product.category_id,
            code: Sometimes::Present(product.code.clone()),
            ean13: Sometimes::Present(product.ean13.clone()),
            price: Sometimes::Present(product.price.as_ref().map(|price| json!(price))),
            full_price: Sometimes::Present(product.full_price.as_ref().map(|price| json!(price))),
            image_media_id: Sometimes::Present(product.image_media_id),
            doc_media_id: Sometimes::Present(product.doc_media_id),
            video: Sometimes::Present(product.video.clone()),
            quantity: Some(product.quantity),
            quantity_step: Some(product.quantity_step),
            min_quantity: Some(product.min_quantity),
            max_quantity: Sometimes::Present(product.max_quantity),
            sort: Sometimes::Present(product.sort),
            is_active: product.is_active,
            ..Self::default()
        }
    }
}

impl ValidatesRequest for ProductInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The input appends what the spec cannot express: the category exists, and two quantities are required without
    /// an asterisk.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("product").and_then(|id| id.parse().ok());
        let category_exists: Rule = Rule::exists(Category::id).message("form.invalidCategory").into();
        let rules = Product::field_spec()
            .rules(rules, current_id)
            .field("category_id", [category_exists]);
        if !has_quantities() {
            return Ok(rules);
        }

        Ok(rules
            .field("quantity_step", [Rule::required()])
            .field("min_quantity", [Rule::required()]))
    }
}
