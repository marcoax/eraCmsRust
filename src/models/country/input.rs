use laravel::prelude::Request;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::{Value, json};

use super::Country;
use crate::admin_fields::RequiredTextField;
use crate::admin_form::AdminSection;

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
