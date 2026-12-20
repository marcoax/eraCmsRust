use super::Article;
use crate::admin_fields::TextField;
use crate::admin_form::AdminSection;
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Article::SECTION, Article::TRANSLATED_ATTRIBUTES)
        .add(Field::text("title", TextField { max_length: Some(255) }).required())
        .add_relation("parent_id", false)
        .label("field.parent")
        .add(Field::upload("image_media_id", UploadField::image))
        .add(Field::upload("doc_media_id", UploadField::document))
        .group(Fields::seo)
}
