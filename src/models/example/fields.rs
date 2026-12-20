use super::Example;
use crate::admin_form::AdminSection;
use crate::field_spec::{Coordinates, DateRange, Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Example::SECTION, Example::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE).required_in_each_locale())
        .add_date_range(DateRange::new())
        .add(Field::upload("image_media_id", UploadField::image))
        .add(Field::upload("doc_media_id", UploadField::document))
        .add_coordinates(Coordinates::new())
        .group(Fields::seo)
}
