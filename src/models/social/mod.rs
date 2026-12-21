use std::sync::LazyLock;

use crate::admin_fields::{Field, RequiredTextField, SORT, TextRules, serialize_optional, text_value};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::Request;
use laravel::time::Timestamp;
use laravel::validation::regex::Regex;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;
use serde_json::{Map, Value};

mod builder;
mod form;
mod list;

pub(crate) const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

pub(crate) const LINK: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.linkRequired",
    unique: None,
};

/// An icon name, or two comma separated for a stacked icon, as eraCms PHP `Social::ICON_PATTERN`: the public widget
/// draws it as an icon class.
static ICON_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-z0-9]+(?:[-_][a-z0-9]+)*(?:,[a-z0-9]+(?:[-_][a-z0-9]+)*)?$").expect("the icon pattern compiles")
});

pub(crate) struct IconField;

pub(crate) const ICON: IconField = IconField;

impl IconField {
    pub fn require(&self, field: &str, value: Option<String>) -> laravel::Result<String> {
        value.ok_or_else(|| InvalidInput::new().with(field, "list.iconRequired").into())
    }
}

impl TextRules for IconField {
    const REQUIRED: bool = true;

    fn max_length(&self) -> Option<usize> {
        Some(64)
    }

    fn required_message(&self) -> Option<&'static str> {
        Some("list.iconRequired")
    }

    fn rules(&self) -> Vec<Rule> {
        vec![
            Rule::bail(),
            Rule::required().message("list.iconRequired"),
            Rule::max_length(64),
            Rule::from(ICON_PATTERN.clone()).message("list.iconInvalid"),
        ]
    }
}

impl Field for IconField {
    type Output = String;

    async fn parse(&self, field: &str, value: Value, _: u64) -> laravel::Result<String> {
        let icon = self.require(field, text_value(field, value)?)?;
        let input = Map::from_iter([(field.to_owned(), Value::from(icon.as_str()))]);
        Rules::new().field(field, self.rules()).validate(&input).await?;
        Ok(icon)
    }
}

#[model]
pub struct Social {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub image_media_id: Option<u64>,
    pub link: Option<String>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// `Default` is what Create shows: the active checkbox starts unchecked, as eraCms PHP `CheckBoxObject`.
#[laravel::input(fills = Social)]
#[derive(Default, Serialize)]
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

impl ValidatesRequest for SocialInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules
            .field("title", TITLE.rules())
            .field("icon", ICON.rules())
            .field("link", LINK.rules())
            .field("sort", SORT.rules()))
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

#[factory(Social)]
pub struct SocialFactory;

impl SocialFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Social> {
        create!(Social {
            title: fake.word(),
            icon: Some("facebook".to_owned()),
            link: Some("https://example.test/social".to_owned())
        })
    }
}
