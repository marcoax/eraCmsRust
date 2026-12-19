use super::Example;

use crate::admin_form::AdminSection;
use crate::field_spec::FieldSpec;
use crate::models::UploadField;

pub(super) fn field_spec() -> FieldSpec {
    let section = Example::SECTION;
    FieldSpec::new(section)
        .add("image_media_id", UploadField::image)
        .add("doc_media_id", UploadField::document)
}
