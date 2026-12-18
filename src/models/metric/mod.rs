use crate::admin_fields::{Field, IntegerField, RequiredTextField, SORT, TextField, TextRules, serialize_optional};
use crate::config::website_locales::WebsiteLocales;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;
use serde_json::Value;

use super::translated_text::{self, LocaleText, Texts, drop_blank};

mod form;
mod list;

pub(crate) const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

/// A whole number: the column is an integer, where eraCms PHP accepts any number and MySQL rounds it (#202).
pub(crate) const VALUE: IntegerField = IntegerField {
    required: true,
    min: None,
    max: None,
    invalid_message: "list.metricValueInvalid",
};

/// The column holds ten characters, which eraCms PHP never checks before the database refuses them (#202).
pub(crate) const UNIT: TextField = TextField { max_length: Some(10) };

/// The inline edit of `value`, a column that is never empty.
pub(crate) struct ValueField;

impl Field for ValueField {
    type Output = i32;

    async fn parse(&self, field: &str, value: Value, id: u64) -> laravel::Result<i32> {
        VALUE
            .parse(field, value, id)
            .await?
            .ok_or_else(|| InvalidInput::new().with(field, VALUE.invalid_message).into())
    }
}

#[model]
pub struct Metric {
    pub id: u64,
    pub value: i32,
    pub unit: Option<String>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<MetricTranslation>,
    #[has_one(filter = MetricTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<MetricTranslation>,
}

#[model]
pub struct MetricTranslation {
    pub id: u64,
    pub metric_id: u64,
    pub locale: String,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub metric: BelongsTo<Metric>,
}

#[factory(Metric)]
pub struct MetricFactory;

impl MetricFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Metric> {
        create!(Metric {
            value: fake.number(10..=1000),
            translation: MetricTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
            },
        })
    }
}

/// `Default` is what Create shows: the active checkbox starts unchecked, as eraCms PHP `CheckBoxObject`.
#[laravel::input(fills = Metric)]
#[derive(Default, Serialize)]
pub struct MetricInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[fill(skip)]
    pub value: Option<i32>,
    #[serde(serialize_with = "serialize_optional")]
    pub unit: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[fill(skip)]
    #[serde(skip_serializing)]
    pub secondary: Option<MetricTextInput>,
}

impl From<&Metric> for MetricInput {
    /// The Primary Locale title is read from `translation`, which `find_with_title` loads.
    fn from(metric: &Metric) -> Self {
        Self {
            title: Some(metric.translation.title.clone()),
            value: Some(metric.value),
            unit: Sometimes::Present(metric.unit.clone()),
            sort: Sometimes::Present(metric.sort),
            is_active: metric.is_active,
            secondary: None,
        }
    }
}

#[laravel::input]
#[derive(Debug, Default, Clone)]
pub struct MetricTextInput {
    #[validate(max_length(255))]
    pub title: Option<String>,
}

impl LocaleText for MetricTextInput {
    fn is_blank(&self) -> bool {
        drop_blank(self.title.as_deref()).is_none()
    }

    fn excludes_from_search_engines(&self) -> bool {
        false
    }
}

impl MetricInput {
    fn take_texts<'a>(&mut self, locales: &'a WebsiteLocales) -> laravel::Result<Texts<'a, MetricTextInput>> {
        let primary = MetricTextInput {
            title: Some(TITLE.require("title", self.title.take())?),
        };

        translated_text::texts(primary, self.secondary.take(), locales)
    }

    fn take_value(&mut self) -> laravel::Result<i32> {
        self.value
            .take()
            .ok_or_else(|| InvalidInput::new().with("value", VALUE.invalid_message).into())
    }
}

impl ValidatesRequest for MetricInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules
            .field("title", TITLE.rules())
            .field("value", VALUE.rules())
            .field("unit", UNIT.rules())
            .field("sort", SORT.rules()))
    }
}
