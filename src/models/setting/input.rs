use laravel::http::Request;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::Setting;
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input(fills = Setting)]
#[derive(Debug, Default, Clone, Serialize)]
pub struct SettingInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub domain: Option<String>,
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub key: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub value: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
}

impl From<&Setting> for SettingInput {
    fn from(setting: &Setting) -> Self {
        Self {
            domain: Some(setting.domain.clone()),
            key: Some(setting.key.clone()),
            value: Sometimes::Present(setting.value.clone()),
            description: Sometimes::Present(setting.description.clone()),
        }
    }
}

impl ValidatesRequest for SettingInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("setting").and_then(|id| id.parse().ok());
        Ok(Setting::field_spec().rules(rules, current_id))
    }
}
