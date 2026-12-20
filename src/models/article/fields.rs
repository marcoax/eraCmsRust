use super::Article;
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Article::SECTION, Article::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE))
        .add_relation("parent_id", false)
        .label("field.parent")
        .add(Field::upload("image_media_id", UploadField::image))
        .add(Field::upload("doc_media_id", UploadField::document))
        .group(Fields::seo)
}
