use serde_json::Value;

use super::Metric;
use crate::admin_fields::{Field as InlineField, IntegerField, SORT, TextField};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;
use laravel::validation::InvalidInput;

/// A whole number: the column is an integer, where eraCms PHP accepts any number and MySQL rounds it (#202).
pub(crate) const VALUE: IntegerField = IntegerField {
    required: true,
    min: None,
    max: None,
    invalid_message: "list.metricValueInvalid",
};

/// The column holds ten characters, which eraCms PHP never checks before the database refuses them (#202).
pub(crate) const UNIT: TextField = TextField { max_length: Some(10) };

/// The width eraCms PHP `NumberObject` gives `value` on the page.
const VALUE_WIDTH: &str = "col-span-12 md:col-span-2";

/// The inline edit of `value`, a column that is never empty.
pub(crate) struct ValueField;

impl InlineField for ValueField {
    type Output = i32;

    async fn parse(&self, field: &str, value: Value, id: u64) -> laravel::Result<i32> {
        VALUE
            .parse(field, value, id)
            .await?
            .ok_or_else(|| InvalidInput::new().with(field, VALUE.invalid_message).into())
    }
}

/// eraCms PHP `Metric::getFieldSpec()`. It opens as a page until the modal of #59.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Metric::SECTION, Metric::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE))
        .add(Field::integer("value", VALUE).width(VALUE_WIDTH))
        .add(Field::text("unit", UNIT))
        .add(Field::integer("sort", SORT))
        .add(Field::checkbox("is_active", false))
}
