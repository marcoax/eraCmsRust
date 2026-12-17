use crate::admin_fields::{RequiredTextField, TextField, TextRules, serialize_optional};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

mod form;
mod list;

pub(crate) const VALUE: TextField = TextField { max_length: Some(255) };
pub(crate) const DESCRIPTION: TextField = TextField { max_length: Some(255) };
pub(crate) const DOMAIN: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.domainRequired",
    unique: None,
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
#[derive(Debug, Default, Clone, Serialize)]
pub struct SettingInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub domain: Option<String>,
    #[validate(required, max_length(255))]
    pub key: String,
    #[serde(serialize_with = "serialize_optional")]
    pub value: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
}

/// Any Admin User may submit it: the admin routes taking it already require the admin login. The key must be unique
/// apart from the Setting being edited, and the create route has no `setting` parameter to ignore.
impl ValidatesRequest for SettingInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("setting").and_then(|id| id.parse::<u64>().ok());

        Ok(rules
            .field("key", [Rule::unique(Setting::key).ignore(current_id)])
            .field("value", VALUE.rules())
            .field("description", DESCRIPTION.rules())
            .field("domain", DOMAIN.rules()))
    }
}

impl From<&Setting> for SettingInput {
    fn from(setting: &Setting) -> Self {
        Self {
            domain: Some(setting.domain.clone()),
            key: setting.key.clone(),
            value: Sometimes::Present(setting.value.clone()),
            description: Sometimes::Present(setting.description.clone()),
        }
    }
}
