//! What a save stores for a submitted value, by the field's declaration: the section's `prepare` names each key once
//! and repeats no rule. An undeclared key, or one declared as another kind, panics.

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::Value;

use super::{Definition, FieldSpec};
use crate::models::AdminUser;
use crate::models::date_fields::parse_date;

impl FieldSpec {
    /// A required text with its declared transformation, refused with its message when missing.
    pub fn submitted_text(&self, key: &str, value: Option<String>) -> laravel::Result<String> {
        match self.find_field(key) {
            Some(Definition::RequiredText(text, transform)) => {
                let value = text.require(key, value)?;
                Ok(transform.map_or_else(|| value.clone(), |transform| transform(&value)))
            }
            _ => self.not_declared("required text", key),
        }
    }

    pub fn submitted_decimal(&self, key: &str, value: Option<Value>) -> laravel::Result<Decimal> {
        match self.decimal(key) {
            Some(decimal) => decimal.require(key, value),
            None => self.not_declared("decimal", key),
        }
    }

    /// The number of an optional decimal: omitted stays omitted, empty clears it.
    pub fn submitted_optional_decimal(
        &self,
        key: &str,
        value: Sometimes<Option<Value>>,
    ) -> laravel::Result<Sometimes<Option<Decimal>>> {
        let Some(decimal) = self.decimal(key) else {
            self.not_declared("decimal", key)
        };
        Ok(match value {
            Sometimes::Missing => Sometimes::Missing,
            Sometimes::Present(None) => Sometimes::Present(None),
            Sometimes::Present(value) => Sometimes::Present(Some(decimal.require(key, value)?)),
        })
    }

    /// The related id, refused with the message of its `required_relation` when missing.
    pub fn submitted_relation<T>(&self, key: &str, value: Option<T>) -> laravel::Result<T> {
        match self.find_field(key) {
            Some(Definition::Relation {
                missing_message: Some(message),
                ..
            }) => value.ok_or_else(|| InvalidInput::new().with(key, *message).into()),
            _ => self.not_declared("required relation", key),
        }
    }

    /// The date of a `required_date`, refused with its message when missing.
    pub fn submitted_date(&self, key: &str, value: Option<&str>) -> laravel::Result<Date> {
        match self.find_field(key) {
            Some(Definition::Date {
                missing_message: Some(message),
            }) => parse_date(value)?.ok_or_else(|| InvalidInput::new().with(key, *message).into()),
            _ => self.not_declared("required date", key),
        }
    }

    /// The flag of a checkbox some Admin Users may not write, whose input is `Sometimes` as the form request drops their
    /// key. One who may not write it, or leaves it out, keeps the `stored` flag, or starts from the declared default.
    pub fn submitted_checkbox(
        &self,
        key: &str,
        actor: &AdminUser,
        submitted: Sometimes<bool>,
        stored: Option<bool>,
    ) -> bool {
        let kept = stored.unwrap_or_else(|| self.checkbox_default(key));
        match submitted {
            Sometimes::Present(value) if self.can_write(key, actor) => value,
            _ => kept,
        }
    }

    fn not_declared(&self, kind: &str, key: &str) -> ! {
        panic!("missing {kind} {key} in {}", self.section)
    }
}
