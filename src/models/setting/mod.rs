use crate::admin_fields::TextField;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidatesRequest};

mod form;
mod list;

const VALUE: TextField = TextField {
    max_length: Some(255),
    required: false,
};

const DESCRIPTION: TextField = TextField {
    max_length: Some(255),
    required: false,
};

const DOMAIN: TextField = TextField {
    max_length: Some(255),
    required: true,
};

#[model]
pub struct Setting {
    pub id: u64,
    pub domain: String,
    pub key: String,
    pub value: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Setting)]
pub struct SettingFactory;

impl SettingFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Setting> {
        create!(Setting {
            domain: fake.word(),
            key: fake.unique().slug(),
            value: fake.word(),
            description: fake.sentence()
        })
    }
}

#[laravel::input(fills = Setting)]
#[derive(Debug, Default, Clone)]
pub struct SettingInput {
    pub domain: String,
    #[validate(required, max_length(255))]
    pub key: String,
    pub value: Option<String>,
    pub description: Option<String>,
}

/// Any Admin User may submit it: the admin routes taking it already require the admin login. The key must be unique
/// apart from the Setting being edited, and the create route has no `setting` parameter to ignore.
impl ValidatesRequest for SettingInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = Rule::unique(Setting::key);
        let unique = match request.route("setting").and_then(|id| id.parse::<u64>().ok()) {
            Some(id) => unique.ignore(id),
            None => unique,
        };

        Ok(rules
            .field("key", [unique])
            .field("value", VALUE.rules())
            .field("description", DESCRIPTION.rules())
            .field("domain", DOMAIN.rules()))
    }
}
