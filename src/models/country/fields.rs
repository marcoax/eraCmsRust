use laravel::validation::{DatabaseRules, Rule};

use super::Country;
use crate::admin_fields::{DecimalField, RequiredTextField, TransformedText};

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
