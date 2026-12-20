use laravel::validation::{DatabaseRules, Rule};

use super::Setting;
use crate::admin_fields::{RequiredTextField, TextField};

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
