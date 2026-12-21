use laravel::validation::{DatabaseRules, Rule};

use super::Country;
use crate::admin_fields::{DecimalField, RequiredTextField, TransformedText};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};

pub(crate) const ISO_CODE: TransformedText = RequiredTextField {
    max_length: Some(3),
    required_message: "list.isoCodeRequired",
    unique: Some(|current_id| {
        Rule::unique(Country::iso_code)
            .ignore(current_id)
            .message("list.isoCodeTaken")
            .into()
    }),
}
.uppercase();

pub(crate) const NAME: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.nameRequired",
    unique: None,
};

pub(crate) const VAT: DecimalField = DecimalField {
    required: true,
    precision: 4,
    scale: 1,
    min: Some(0),
    invalid_message: "list.vatInvalid",
};

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Country::SECTION)
        .add(Field::required_text("name", NAME))
        .add(Field::transformed_text("iso_code", ISO_CODE))
        .add(Field::decimal("vat", VAT))
        .add(Field::checkbox("eu", false))
        .add(Field::checkbox("is_active", true))
}
