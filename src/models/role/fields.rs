use laravel::prelude::*;
use laravel::validation::Rule;

use super::Role;
use crate::admin_fields::{IntegerField, RequiredTextField, TextField};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};

pub(crate) const NAME: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.nameRequired",
    unique: Some(|current_id| {
        Rule::unique(Role::name)
            .ignore(current_id)
            .message("list.nameTaken")
            .into()
    }),
};

pub(crate) const DISPLAY_NAME: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.displayNameRequired",
    unique: None,
};

pub(crate) const DESCRIPTION: TextField = TextField { max_length: Some(255) };

pub(crate) const LEVEL: IntegerField = IntegerField {
    invalid_message: "list.levelInvalid",
    max: None,
    min: Some(1),
    required: true,
};

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Role::SECTION)
        .row([
            Field::required_text("name", NAME).span(6),
            Field::required_text("display_name", DISPLAY_NAME).span(6),
        ])
        .add(Field::textarea("description", DESCRIPTION))
        .add(Field::integer("level", LEVEL))
}
