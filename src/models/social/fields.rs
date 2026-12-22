use std::sync::LazyLock;

use laravel::validation::regex::Regex;
use laravel::validation::{Rule, Rules};
use serde_json::{Map, Value};

use super::Social;
use crate::admin_fields::{Field as InlineField, RequiredTextField, SORT, TextRules, text_value};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};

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
    const TEXT: RequiredTextField = RequiredTextField {
        max_length: Some(64),
        required_message: "list.iconRequired",
        unique: None,
    };

    pub fn require(&self, field: &str, value: Option<String>) -> laravel::Result<String> {
        Self::TEXT.require(field, value)
    }

    /// The spec has no pattern for a required text: the input appends these to the rules of `TEXT`.
    pub(super) fn pattern_rules(&self) -> [Rule; 2] {
        [
            Rule::bail(),
            Rule::from(ICON_PATTERN.clone()).message("list.iconInvalid"),
        ]
    }

    fn rules(&self) -> Vec<Rule> {
        Self::TEXT.rules().into_iter().chain(self.pattern_rules()).collect()
    }
}

impl InlineField for IconField {
    type Output = String;

    async fn parse(&self, field: &str, value: Value, _: u64) -> laravel::Result<String> {
        let icon = self.require(field, text_value(field, value)?)?;
        let input = Map::from_iter([(field.to_owned(), Value::from(icon.as_str()))]);
        Rules::new().field(field, self.rules()).validate(&input).await?;
        Ok(icon)
    }
}

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Social::SECTION)
        .add(Field::required_text("title", TITLE))
        .add(Field::required_text("icon", IconField::TEXT).label("field.socialIcon"))
        .add(Field::required_text("link", LINK).label("field.socialLink"))
        .add(Field::image("image_media_id").label("field.image"))
        .add(Field::integer("sort", SORT))
        .add(Field::checkbox("is_active", false))
}
