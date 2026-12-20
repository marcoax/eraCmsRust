pub(crate) use super::translated_text::TITLE;
use crate::admin_fields::{Field, IntegerField, RequiredTextField, SORT, TextField, TextRules, serialize_optional};
use crate::admin_form::AdminSection;
use crate::config::website_locales::WebsiteLocales;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes, Validate, ValidatesRequest};
use serde::Serialize;
use serde_json::Value;

mod form;
mod list;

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

super::translated_text::translated_fields! {
    record: Metric,
    translation: MetricTranslation(metric_id, metric),
    text_input: MetricTextInput,
    #[validate(max_length(255))]
    title: Some(""),
    primary: |record| Some(&*record.translation),
    input: MetricInput,
    text_fields: {},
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

impl MetricInput {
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
        Ok(Metric::field_spec()
            .rules(rules, None)
            .field("value", VALUE.rules())
            .field("unit", UNIT.rules())
            .field("sort", SORT.rules()))
    }
}
