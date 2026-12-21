use laravel::prelude::Request;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{ICON, Social};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input(fills = Social)]
#[derive(Serialize)]
pub struct SocialInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub icon: Option<String>,
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub link: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
}

/// What Create shows.
impl Default for SocialInput {
    fn default() -> Self {
        Self {
            title: None,
            icon: None,
            link: None,
            sort: Sometimes::default(),
            is_active: Social::field_spec().checkbox_default("is_active"),
        }
    }
}

impl From<&Social> for SocialInput {
    fn from(social: &Social) -> Self {
        Self {
            title: Some(social.title.clone()),
            icon: social.icon.clone(),
            link: social.link.clone(),
            sort: Sometimes::Present(social.sort),
            is_active: social.is_active,
        }
    }
}

impl ValidatesRequest for SocialInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Social::field_spec()
            .rules(rules, None)
            .field("icon", ICON.pattern_rules()))
    }
}
