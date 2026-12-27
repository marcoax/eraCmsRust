use super::Faq;
use crate::admin_fields::RICH_TEXT;
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::translated_text::TITLE;

/// eraCms PHP `Faq::getFieldSpec()`.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Faq::SECTION, Faq::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE))
        .add(
            Field::textarea("description", RICH_TEXT)
                .kind(|| FieldKind::RichText)
                .required(),
        )
        .add(Field::image("image_media_id").label("field.image"))
        .add(Field::sort())
        .add(Field::checkbox("is_active", true))
        .group(Fields::seo)
}
