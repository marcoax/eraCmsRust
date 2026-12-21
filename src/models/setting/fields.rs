use laravel::validation::{DatabaseRules, Rule};

use super::Setting;
use crate::admin_fields::{RequiredTextField, TextField};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};

pub(crate) const DOMAIN: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.domainRequired",
    unique: None,
};

pub(crate) const KEY: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.keyRequired",
    unique: Some(|current_id| {
        Rule::unique(Setting::key)
            .ignore(current_id)
            .message("list.keyTaken")
            .into()
    }),
};

pub(crate) const VALUE: TextField = TextField { max_length: Some(255) };

pub(crate) const DESCRIPTION: TextField = TextField { max_length: Some(255) };

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Setting::SECTION)
        .add(Field::required_text("domain", DOMAIN))
        .add(Field::required_text("key", KEY))
        .add(Field::text("value", VALUE))
        .add(Field::textarea("description", DESCRIPTION))
}
