use super::State;
use crate::admin_fields::RequiredTextField;
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};
use crate::models::Country;

pub(crate) const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(State::SECTION)
        .add(
            Field::required_relation("country_id", "form.invalidCountry")
                .label("field.country")
                .exists(Country::id, "form.invalidCountry"),
        )
        .add(Field::required_text("title", TITLE).label("field.name"))
        .add(Field::checkbox("is_active", true))
}
