use super::News;
use crate::admin_fields::{SORT, TextField};
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

const TEXT: TextField = TextField { max_length: Some(255) };

/// eraCms PHP `News::getFieldSpec()`: fields in the same order and rows. As there, the tags only look required.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(News::SECTION, News::TRANSLATED_ATTRIBUTES)
        .add(Field::date("published_at"))
        .row([
            Field::required_text("title", TITLE).span(6),
            Field::text("subtitle", TEXT).span(6),
        ])
        .add(Field::slug("slug"))
        .add(Field::textarea("description", TextField { max_length: None }).kind(|| FieldKind::RichText))
        .add(Field::relation("tags", true))
        .add(
            Field::text("link", TEXT)
                .kind(|| FieldKind::Link)
                .extra_msg("form.linkOrArticleHelp"),
        )
        .add(Field::upload("image_media_id", UploadField::image).label("field.image"))
        .add(Field::upload("doc_media_id", UploadField::document).label("field.doc"))
        .add(Field::text("video", TEXT))
        .row([
            Field::integer("sort", SORT).span(4),
            Field::checkbox("is_active", false).span(4),
        ])
        .group(Fields::seo)
}
