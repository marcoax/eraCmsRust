use laravel::validation::{DatabaseRules, Rule};

use super::Widget;
use crate::admin_fields::{SORT, TextField, UniqueText};
use crate::admin_form::{AdminSection, FieldKind};
use crate::field_spec::{Field, FieldSpec};
use crate::models::translated_text::TITLE;

const TEXT: TextField = TextField { max_length: Some(255) };
const CODE: UniqueText = TEXT.unique(|current_id| {
    Rule::unique(Widget::code)
        .ignore(current_id)
        .message("list.codeTaken")
        .into()
});

/// eraCms PHP `Widget::getFieldSpec()`.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Widget::SECTION, Widget::TRANSLATED_ATTRIBUTES)
        .add(Field::unique_text("code", CODE).width("col-span-12 md:col-span-4"))
        .row([Field::date("date_start").span(6), Field::date("date_end").span(6)])
        .add(Field::required_text("title", TITLE))
        .add(Field::text("subtitle", TEXT))
        .add(Field::text("btn_title", TEXT))
        .add(Field::textarea("description", TextField { max_length: None }).kind(|| FieldKind::RichText))
        .add(Field::text("icon", TEXT))
        .add(Field::image("image_media_id").label("field.image"))
        .add(Field::text("link", TEXT).extra_msg("form.linkOrArticleHelp"))
        .add(Field::checkbox("is_one_time", false))
        .add(Field::checkbox("is_active", true))
        .add(Field::integer("sort", SORT))
}
