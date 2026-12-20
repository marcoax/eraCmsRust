use crate::admin_fields::RequiredTextField;
use crate::admin_form::AdminSection;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::Request;
use laravel::time::Timestamp;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::{Value, json};
mod fields;
mod form;
mod list;

pub(crate) use fields::{ISO_CODE, NAME, VAT};

#[model]
pub struct Country {
    pub id: u64,
    pub name: String,
    pub iso_code: String,
    #[default]
    pub eu: bool,
    pub vat: Decimal,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[laravel::input(fills = Country)]
#[derive(Debug, Clone, Serialize)]
pub struct CountryInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub name: Option<String>,
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub iso_code: Option<String>,
    #[fill(skip)]
    pub vat: Option<Value>,
    pub eu: bool,
    pub is_active: bool,
}

impl Default for CountryInput {
    fn default() -> Self {
        let spec = Country::field_spec();
        Self {
            name: None,
            iso_code: None,
            vat: None,
            eu: spec.checkbox_default("eu"),
            is_active: spec.checkbox_default("is_active"),
        }
    }
}

impl ValidatesRequest for CountryInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("country").and_then(|id| id.parse().ok());
        Ok(Country::field_spec().rules(rules, current_id))
    }
}

impl From<&Country> for CountryInput {
    fn from(country: &Country) -> Self {
        Self {
            name: Some(country.name.clone()),
            iso_code: Some(country.iso_code.clone()),
            vat: Some(json!(country.vat)),
            eu: country.eu,
            is_active: country.is_active,
        }
    }
}

#[factory(Country)]
pub struct CountryFactory;

impl CountryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Country> {
        create!(Country {
            name: fake.word(),
            iso_code: fake.unique().alphanumeric(3),
            vat: fake.decimal(0..=25, 1),
            eu: false,
            is_active: true,
        })
    }
}
