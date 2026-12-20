use super::Example;
use crate::admin_fields::TextField;
use crate::admin_form::AdminSection;
use crate::field_spec::{Coordinates, DateRange, Field, FieldSpec, Fields};
use crate::models::UploadField;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Example::SECTION, Example::TRANSLATED_ATTRIBUTES)
        .add(Field::text("title", TextField { max_length: Some(255) }).required())
        .add_date_range(DateRange::new())
        .add(Field::upload("image_media_id", UploadField::image))
        .add(Field::upload("doc_media_id", UploadField::document))
        .add_coordinates(Coordinates::new())
        .group(Fields::seo)
}
