use super::HpSlider;
use crate::admin_fields::{SORT, TextField};
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;

const LINK: TextField = TextField { max_length: Some(512) };
const BTN_TITLE: TextField = TextField { max_length: Some(255) };

/// eraCms PHP `HpSlider::getFieldSpec()`, without the `icon` it draws and never saves.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(HpSlider::SECTION, HpSlider::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE))
        .add(Field::textarea("description", TextField { max_length: None }).kind(|| FieldKind::RichText))
        .add(
            Field::text("link", LINK)
                .width("col-span-12 md:col-span-4")
                .extra_msg("form.linkOrArticleHelp"),
        )
        .add(Field::text("btn_title", BTN_TITLE).width("col-span-12 md:col-span-4"))
        .add(Field::image("image_media_id").label("field.image"))
        .row([
            Field::integer("sort", SORT).span(4),
            Field::checkbox("is_active", true).span(4),
        ])
}
