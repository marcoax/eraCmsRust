use super::Article;

use crate::admin_form::AdminSection;
use crate::field_spec::FieldSpec;
use crate::models::UploadField;

const IMAGE_UPLOAD: UploadField = UploadField::image(Article::SECTION);
pub(super) const DOC_UPLOAD: UploadField = UploadField::document(Article::SECTION);

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new()
        .add("image_media_id", IMAGE_UPLOAD)
        .add("doc_media_id", DOC_UPLOAD)
}
