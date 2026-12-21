use laravel::http::Request;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::Role;
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input(fills = Role)]
#[derive(Debug, Default, Clone, Serialize)]
pub struct RoleInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub name: Option<String>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub display_name: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    pub level: Option<i32>,
}

impl ValidatesRequest for RoleInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("role").and_then(|id| id.parse().ok());
        Ok(Role::field_spec().rules(rules, current_id))
    }
}

impl From<&Role> for RoleInput {
    fn from(role: &Role) -> Self {
        Self {
            name: Some(role.name.clone()),
            display_name: role.display_name.clone(),
            level: role.level,
            description: Sometimes::Present(role.description.clone()),
        }
    }
}
