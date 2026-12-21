use super::State;
use crate::admin_fields::{RequiredRelationField, RequiredTextField};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};
use crate::models::Country;

pub(super) const COUNTRY: RequiredRelationField<Country, u64> = RequiredRelationField {
    name: "country_id",
    column: Country::id,
    invalid_message: "form.invalidCountry",
};

pub(crate) const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(State::SECTION)
        .add(Field::required_relation(COUNTRY.name, COUNTRY.invalid_message).label("field.country"))
        .add(Field::required_text("title", TITLE).label("field.name"))
        .add(Field::checkbox("is_active", true))
}
