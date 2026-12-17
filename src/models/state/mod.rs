use crate::admin_fields::{RequiredTextField, TextRules};
use crate::models::Country;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::Request;
use laravel::time::Timestamp;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use serde::Serialize;

mod form;
mod list;

pub(crate) const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

#[model]
pub struct State {
    pub id: u64,
    pub country_id: u64,
    pub title: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub country: BelongsTo<Country>,
}

#[laravel::input]
#[derive(Serialize)]
pub struct StateInput {
    pub country_id: Option<u64>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    pub is_active: bool,
}

impl Default for StateInput {
    fn default() -> Self {
        Self {
            country_id: None,
            title: None,
            is_active: true,
        }
    }
}

impl ValidatesRequest for StateInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules
            .field(
                "country_id",
                (
                    Rule::required().message("form.invalidCountry"),
                    Rule::exists(Country::id).message("form.invalidCountry"),
                ),
            )
            .field("title", TITLE.rules()))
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

#[factory(State)]
pub struct StateFactory;

impl StateFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<State> {
        create!(State {
            country: Country::factory(),
            title: fake.word()
        })
    }
}
