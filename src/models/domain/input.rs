use laravel::prelude::Request;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;

use super::{Domain, DomainTextInput};
use crate::admin_fields::RequiredTextField;
use crate::admin_form::AdminSection;

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct DomainInput {
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub domain: Option<String>,
    pub title: String,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub value: Option<String>,
    pub sort: Option<i32>,
    pub is_active: bool,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<std::collections::BTreeMap<String, DomainTextInput>>,
}

impl Default for DomainInput {
    fn default() -> Self {
        Self {
            domain: None,
            title: String::new(),
            value: None,
            sort: None,
            is_active: Domain::field_spec().checkbox_default("is_active"),
            secondary: None,
        }
    }
}

impl From<&Domain> for DomainInput {
    /// The Primary Locale title is read from `translation`, which `find_with_title` loads.
    fn from(domain: &Domain) -> Self {
        Self {
            domain: Some(domain.domain.clone()),
            title: domain.translation.title.clone(),
            value: Some(domain.value.clone()),
            sort: Some(domain.sort),
            is_active: domain.is_active,
            secondary: None,
        }
    }
}

impl ValidatesRequest for DomainInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Domain::field_spec().rules(rules, None))
    }
}
