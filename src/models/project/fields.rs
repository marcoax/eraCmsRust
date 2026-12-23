use super::Project;
use crate::admin_fields::{SORT, TextField};
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

const TEXT: TextField = TextField { max_length: Some(255) };
const RICH_TEXT: TextField = TextField { max_length: None };

/// eraCms PHP `Project::getFieldSpec()`: fields in the same order and rows. As there, the tags only look required.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Project::SECTION, Project::TRANSLATED_ATTRIBUTES)
        .add(Field::relation("tags", true))
        .add(Field::relation("category_id", false).label("field.category"))
        .add(Field::required_text("title", TITLE))
        .add(Field::slug("slug"))
        .add(Field::text("subtitle", TEXT))
        .add(Field::textarea("abstract", RICH_TEXT).kind(|| FieldKind::RichText))
        .add(Field::textarea("description", RICH_TEXT).kind(|| FieldKind::RichText))
        .add(Field::upload("image_media_id", UploadField::image).label("field.image"))
        .add(Field::text("permalink", TEXT))
        .add(Field::upload("doc_media_id", UploadField::document).label("field.doc"))
        .add(Field::text("video", TEXT))
        .add(Field::integer("sort", SORT))
        .add(Field::checkbox("is_active", false))
        .group(Fields::seo)
}
