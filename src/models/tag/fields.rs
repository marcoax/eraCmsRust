use super::Tag;
use crate::admin_fields::TextField;
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;

pub(super) const SLUG: TextField = TextField { max_length: Some(255) };

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Tag::SECTION, Tag::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE).required_in_each_locale())
        .add(Field::text("slug", SLUG).kind(|| FieldKind::ClearableInput))
}
