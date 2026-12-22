use super::Article;
use crate::admin_fields::{SORT, TextField};
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

const TEXT: TextField = TextField { max_length: Some(255) };
const RICH_TEXT: TextField = TextField { max_length: None };

/// eraCms PHP `Article::getFieldSpec()`: fields in the same order and rows.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Article::SECTION, Article::TRANSLATED_ATTRIBUTES)
        .add(Field::relation("parent_id", false).label("field.parent"))
        .add(Field::colour("color"))
        .add(Field::relation("template_id", false).label("field.template"))
        .add(Field::text("menu_title", TEXT))
        .add(Field::required_text("title", TITLE))
        .row([Field::text("subtitle", TEXT).span(6), Field::slug("slug").span(6)])
        .add(Field::textarea("description", RICH_TEXT).kind(|| FieldKind::RichText))
        .add(
            Field::textarea("abstract", RICH_TEXT)
                .kind(|| FieldKind::RichText)
                .label("field.additional"),
        )
        .add(
            Field::text("link", TEXT)
                .kind(|| FieldKind::Link)
                .label("field.extUrl")
                .extra_msg("form.linkOrArticleHelp"),
        )
        .add(Field::upload("image_media_id", UploadField::image).label("field.image"))
        .add(Field::upload("doc_media_id", UploadField::document).label("field.doc"))
        .add(Field::text("video", TEXT))
        .row([
            Field::checkbox("top_menu", true).span(4),
            Field::checkbox("footer_menu", false).span(4),
            Field::checkbox("ignore_slug_translation", false).span(4),
        ])
        .row([
            Field::integer("sort", SORT).span(4),
            Field::checkbox("is_active", false).span(4),
        ])
        .group(Fields::seo)
}
