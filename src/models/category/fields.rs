use super::Category;
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;

/// The title of eraCms PHP `Category::getFieldSpec()`: its other fields are #206.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Category::SECTION, Category::TRANSLATED_ATTRIBUTES).add(Field::required_text("title", TITLE))
}
