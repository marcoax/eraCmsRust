use super::Example;
use crate::admin_fields::{SORT, TextField};
use crate::admin_form::{AdminSection, FieldKind, RelationOption};
use crate::config::password_policy::PasswordPolicy;
use crate::field_spec::{Coordinates, DateRange, Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

/// The order and Field Kinds of eraCms PHP `Example::getFieldSpec()`.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Example::SECTION, Example::TRANSLATED_ATTRIBUTES)
        .add(Field::relation("article_id", false).label("field.articleRelation"))
        .add(Field::relation("article_2_id", true).label("field.searchableArticleRelation"))
        .add(Field::relation("article_3_id", false).label("field.articleRelationTree"))
        .add(Field::relation("multiple_articles", false).label("field.articleRelationMultiple"))
        .add(Field::control("language", languages).label("form.locale"))
        .add(
            Field::required_text("title", TITLE)
                .required_in_each_locale()
                .kind(|| FieldKind::CopyableInput),
        )
        .add(Field::date("date").label("field.datePicker").tip("field.datePickerTip"))
        .add(Field::date_range(DateRange::new()))
        .add(Field::time("time").label("field.timePicker").tip("field.timePickerTip"))
        .add(Field::control("slug", || FieldKind::ClearableInput))
        .add(Field::control("code", || FieldKind::CodeGenerator))
        .add(Field::control("password", || FieldKind::PasswordGenerator).required())
        .add(Field::control("email", || FieldKind::Email).label("column.email"))
        .add(Field::control("typed_password", typed_password))
        .add(Field::textarea("description", TextField { max_length: None }))
        .add(Field::control("description_2", || FieldKind::RichText).label("field.description2"))
        .add(Field::upload("image_media_id", UploadField::image).label("field.image"))
        .add(Field::image_crop("image_crop_media_id").label("field.imageCrop"))
        .add(Field::upload("doc_media_id", UploadField::document).label("field.doc"))
        .add(Field::control("link", || FieldKind::Link).label("field.extUrl"))
        .add(Field::control("color", || FieldKind::Colour))
        .add(Field::coordinates(Coordinates::new()))
        .add(Field::integer("sort", SORT))
        .add(Field::control("file_name", || FieldKind::ReadOnly))
        .add(Field::relation("example_articles", false).label("field.articleRelationCheckboxes"))
        .add(Field::checkbox("is_active", true).width("col-span-12 md:col-span-2 justify-end"))
        .group(Fields::seo)
        .add(
            Field::control("created_at", || FieldKind::ReadOnly)
                .label("column.createdAt")
                .saved_record_only(),
        )
        .add(
            Field::control("updated_at", || FieldKind::ReadOnly)
                .label("column.updatedAt")
                .saved_record_only(),
        )
}

fn languages() -> FieldKind {
    let options = [("en", "English"), ("it", "Italiano")].map(|(value, label)| RelationOption {
        value: value.to_owned(),
        label: label.to_owned(),
    });
    FieldKind::TextSelect {
        options: options.to_vec(),
    }
}

fn typed_password() -> FieldKind {
    FieldKind::Password {
        min_length: Some(laravel::config().section::<PasswordPolicy>().required_length()),
    }
}
