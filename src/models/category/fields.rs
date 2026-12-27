use super::Category;
use crate::admin_fields::RICH_TEXT;
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

/// eraCms PHP `Category::getFieldSpec()`: fields in the same order, the parent labelled "Category" as there.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Category::SECTION, Category::TRANSLATED_ATTRIBUTES)
        .add(
            Field::relation("parent_id", false)
                .label("field.category")
                .exists(Category::id, "form.invalidCategory"),
        )
        .add(Field::required_text("title", TITLE))
        .add(Field::slug("slug"))
        .add(Field::textarea("description", RICH_TEXT).kind(|| FieldKind::RichText))
        .add(Field::upload("image_media_id", UploadField::image).label("field.image"))
        .add(Field::sort())
        .add(Field::checkbox("is_active", false))
        .group(Fields::seo)
}
