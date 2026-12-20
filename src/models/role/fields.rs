use laravel::prelude::*;
use laravel::validation::Rule;

use super::Role;
use crate::admin_fields::{IntegerField, RequiredTextField, TextField};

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
