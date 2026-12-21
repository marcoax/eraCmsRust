use super::Domain;
use crate::admin_fields::{RequiredTextField, SORT};
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;

pub(crate) const DOMAIN: RequiredTextField = RequiredTextField {
    max_length: Some(100),
    required_message: "list.domainRequired",
    unique: None,
};

pub(crate) const VALUE: RequiredTextField = RequiredTextField {
    max_length: None,
    required_message: "list.valueRequired",
    unique: None,
};

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Domain::SECTION, Domain::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("domain", DOMAIN))
        .add(Field::required_text("title", TITLE))
        .add(Field::required_text("value", VALUE))
        .add(Field::integer("sort", SORT))
        .add(Field::checkbox("is_active", false))
}
