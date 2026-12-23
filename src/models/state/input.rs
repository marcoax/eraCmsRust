use laravel::prelude::Request;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use serde::Serialize;

use super::{COUNTRY, State};
use crate::admin_fields::RequiredTextField;
use crate::admin_form::AdminSection;

#[laravel::input]
#[derive(Serialize)]
pub struct StateInput {
    pub country_id: Option<u64>,
    #[validate(label = "name")]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    pub is_active: bool,
}

impl Default for StateInput {
    fn default() -> Self {
        Self {
            country_id: None,
            title: None,
            is_active: State::field_spec().checkbox_default("is_active"),
        }
    }
}

impl ValidatesRequest for StateInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let country_exists: Rule = Rule::exists(COUNTRY.column).message(COUNTRY.invalid_message).into();
        Ok(State::field_spec()
            .rules(rules, None)
            .field(COUNTRY.name, [country_exists]))
    }
}

impl From<&State> for StateInput {
    fn from(state: &State) -> Self {
        Self {
            country_id: Some(state.country_id),
            title: Some(state.title.clone()),
            is_active: state.is_active,
        }
    }
}
