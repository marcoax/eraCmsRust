use laravel::prelude::DatabaseRules;
use laravel::validation::{Rule, Rules};
use serde_json::{Map, Value};

use super::AdminUser;
use crate::admin_fields::{self, RequiredTextField};
use crate::admin_form::{AdminSection, FieldKind, RelationOption};
use crate::admin_locales::admin_locales;
use crate::config::password_policy::PasswordPolicy;
use crate::field_spec::{Field, FieldSpec};

pub(super) const FIRST_NAME: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.firstNameRequired",
    unique: None,
};
pub(super) const LAST_NAME: RequiredTextField = RequiredTextField {
    required_message: "list.lastNameRequired",
    ..FIRST_NAME
};

const EMAIL: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.emailInvalid",
    unique: Some(|current_id| {
        Rule::unique(AdminUser::email)
            .ignore(current_id)
            .message("list.emailTaken")
            .into()
    }),
};

pub(super) fn email_format() -> Rule {
    Rule::email().message("list.emailInvalid")
}

pub(super) fn locale_rules() -> [Rule; 2] {
    [
        Rule::required().message("form.invalidLocale"),
        Rule::one_of(admin_locales().iter().map(|locale| locale.code.as_str())).message("form.invalidLocale"),
    ]
}

/// The email of an inline edit: normalized before the rules the form uses.
pub(super) struct Email;

impl admin_fields::Field for Email {
    type Output = String;

    async fn parse(&self, field: &str, value: Value, id: u64) -> laravel::Result<String> {
        let email = AdminUser::normalize_email(&admin_fields::text_value(field, value)?.unwrap_or_default());
        let input = Map::from_iter([(field.to_owned(), email.clone().into())]);
        Rules::new()
            .field(field, [email_format()])
            .field(field, EMAIL.rules_for(Some(id)))
            .validate(&input)
            .await?;
        Ok(email)
    }
}

/// Only an Admin User who may assign roles reads and writes `role`. A password is required on Create alone, so the form
/// and the input decide it.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(AdminUser::SECTION)
        .row([
            Field::required_text("first_name", FIRST_NAME)
                .label("column.firstName")
                .span(6),
            Field::required_text("last_name", LAST_NAME)
                .label("column.lastName")
                .span(6),
        ])
        .add(
            Field::relation("role", true)
                .readable_by(AdminUser::can_assign_roles)
                .writable_by(AdminUser::can_assign_roles),
        )
        .add(
            Field::required_text("email", EMAIL)
                .kind(|| FieldKind::Email)
                .label("column.email"),
        )
        .add(Field::control("locale", locale_kind).label("form.locale").required())
        .add(Field::control("password", || FieldKind::Password {
            min_length: Some(laravel::config().section::<PasswordPolicy>().required_length()),
        }))
        .add(Field::control("password_confirmation", || FieldKind::Password {
            min_length: None,
        }))
        .add(Field::checkbox("is_active", false))
}

fn locale_kind() -> FieldKind {
    FieldKind::TextSelect {
        options: admin_locales()
            .iter()
            .map(|locale| RelationOption {
                value: locale.code.clone(),
                label: locale.name.clone(),
            })
            .collect(),
    }
}
