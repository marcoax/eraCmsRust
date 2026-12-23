use laravel::validation::{DatabaseRules, Rule};

use super::Product;
use crate::admin_fields::{DecimalField, IntegerField, SORT, TextField, UniqueText};
use crate::admin_form::{AdminSection, FieldKind};
use crate::config::capabilities::Capabilities;
use crate::field_spec::{Field, FieldSpec, Fields};
use crate::models::UploadField;
use crate::models::translated_text::TITLE;

const TEXT: TextField = TextField { max_length: Some(255) };
const RICH_TEXT: TextField = TextField { max_length: None };

pub(super) const CODE: UniqueText = TEXT.unique(|current_id| {
    Rule::unique(Product::code)
        .ignore(current_id)
        .message("list.codeTaken")
        .into()
});

const EAN13: UniqueText = TextField { max_length: Some(13) }.unique(|current_id| {
    Rule::unique(Product::ean13)
        .ignore(current_id)
        .message("list.ean13Taken")
        .into()
});

const PRICE: DecimalField = DecimalField {
    required: false,
    precision: 10,
    scale: 2,
    min: Some(0),
    invalid_message: "form.priceInvalid",
};

const fn quantity(required: bool) -> IntegerField {
    IntegerField {
        required,
        min: Some(0),
        max: None,
        invalid_message: "form.quantityInvalid",
    }
}

/// Whether the form has the quantities, as the Store switch says.
pub(super) fn has_quantities() -> bool {
    laravel::config().section::<Capabilities>().store
}

/// eraCms PHP `Product::getFieldSpec()`: fields in the same order and rows.
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Product::SECTION, Product::TRANSLATED_ATTRIBUTES)
        .add(Field::checkbox("on_sale", false))
        .add(Field::required_relation("category_id", "form.categoryRequired").label("field.category"))
        .row([
            Field::unique_text("code", CODE).label("field.sku").span(6),
            Field::unique_text("ean13", EAN13).span(6),
        ])
        .row([
            Field::decimal("price", PRICE).span(6),
            Field::decimal("full_price", PRICE).tip("form.fullPriceHint").span(6),
        ])
        .add(Field::required_text("title", TITLE))
        .add(Field::slug("slug"))
        .add(Field::text("permalink", TEXT))
        .add(Field::text("subtitle", TEXT))
        .add(Field::textarea("description", RICH_TEXT).kind(|| FieldKind::RichText))
        .add(Field::upload("image_media_id", UploadField::image).label("field.image"))
        .add(Field::upload("doc_media_id", UploadField::document).label("field.doc"))
        .add(Field::text("video", TEXT))
        .group(quantities)
        .row([
            Field::integer("sort", SORT).span(6),
            Field::checkbox("is_active", false).span(6),
        ])
        .group(Fields::seo)
}

/// The step and the minimum are required without an asterisk, as in eraCms PHP: `ProductInput` appends their rule.
fn quantities(spec: FieldSpec) -> FieldSpec {
    if !has_quantities() {
        return spec;
    }

    spec.row([
        Field::integer("quantity", quantity(true)).span(6),
        Field::integer("quantity_step", quantity(false))
            .extra_msg("form.quantityStepHint")
            .span(6),
    ])
    .row([
        Field::integer("min_quantity", quantity(false))
            .extra_msg("form.minQuantityHint")
            .span(6),
        Field::integer("max_quantity", quantity(false))
            .extra_msg("form.maxQuantityHint")
            .span(6),
    ])
}
