use super::Article;

use crate::admin_form::AdminSection;
use crate::field_spec::FieldSpec;
use crate::models::UploadField;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Article::SECTION)
        .add_relation("parent_id", false)
        .label("field.parent")
        .add("image_media_id", UploadField::image)
        .add("doc_media_id", UploadField::document)
}
