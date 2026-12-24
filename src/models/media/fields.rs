use super::Media;
use crate::admin_fields::TextField;
use crate::admin_form::FieldKind;
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;

impl Media {
    /// The metadata of a Gallery Media, as eraCms PHP `Media::getFieldSpec()`.
    pub fn field_spec() -> FieldSpec {
        FieldSpec::translated("media", Self::TRANSLATED_ATTRIBUTES)
            .add(Field::control("file_name", || FieldKind::ReadOnly))
            .add(Field::relation("media_category_id", false).label("field.mediaCategory"))
            .add(Field::relation("lang", false).label("form.locale"))
            .add(Field::required_text("title", TITLE))
            .add(Field::text("alt", TextField { max_length: Some(255) }))
            .add(Field::textarea("description", TextField { max_length: None }))
            .add(Field::sort())
            .add(Field::checkbox("is_active", true))
    }
}
