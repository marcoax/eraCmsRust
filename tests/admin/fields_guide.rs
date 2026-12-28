//! Keeps `docs/admin-fields.md` true: its Rust blocks are the code below, and it names every field the code offers.

use app::admin_fields::{DecimalField, IntegerField, RequiredTextField, TextField, TransformedText, UniqueText};
use app::admin_form::{self, FieldKind, RelationOption};
use app::date_range;
use app::field_spec::{Coordinates, DateRange, Field, FieldSpec, Fields};
use app::models::{AdminUser, UploadField};
use laravel::model::model;
use laravel::testing::prelude::*;
use laravel::validation::{DatabaseRules, Rule};

const GUIDE: &str = include_str!("../../docs/admin-fields.md");
const FIELD_SPEC: &str = include_str!("../../src/field_spec.rs");
const UPLOADS: &str = include_str!("../../src/field_spec/upload.rs");
const FIELD_KINDS: &str = include_str!("../../src/admin_form/fields.rs");

#[model]
pub struct Showcase {
    pub id: u64,
    pub code: Option<String>,
    pub iso_code: String,
    pub image_media_id: Option<u64>,
    pub banner_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub image_crop_media_id: Option<u64>,
}

impl Showcase {
    const SECTION: &'static str = "showcases";
    const TRANSLATED_ATTRIBUTES: &'static [&'static str] = &["title", "subtitle", "slug", "summary", "description"];
}

const TEXT: TextField = TextField { max_length: Some(255) };
const LONG_TEXT: TextField = TextField { max_length: None };

const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

const CODE: UniqueText = TEXT.unique(|current_id| {
    Rule::unique(Showcase::code)
        .ignore(current_id)
        .message("list.codeTaken")
        .into()
});

const ISO_CODE: TransformedText = RequiredTextField {
    max_length: Some(3),
    required_message: "list.isoCodeRequired",
    unique: None,
}
.uppercase();

const QUANTITY: IntegerField = IntegerField {
    required: false,
    min: Some(0),
    max: Some(999),
    invalid_message: "form.quantityInvalid",
};

const PRICE: DecimalField = DecimalField {
    required: false,
    precision: 10,
    scale: 2,
    min: Some(0),
    invalid_message: "form.priceInvalid",
};

fn field_spec() -> FieldSpec {
    FieldSpec::translated(Showcase::SECTION, Showcase::TRANSLATED_ATTRIBUTES)
        // Text
        .add(Field::required_text("title", TITLE).required_in_each_locale())
        .add(Field::text("subtitle", TEXT))
        .add(Field::slug("slug"))
        .add(Field::textarea("summary", LONG_TEXT))
        .add(Field::textarea("description", LONG_TEXT).kind(|| FieldKind::RichText))
        .row([
            Field::unique_text("code", CODE).span(6),
            Field::transformed_text("iso_code", ISO_CODE).span(6),
        ])
        .add(Field::link("link"))
        .add(Field::colour("color"))
        .add(Field::text("reference", TEXT).kind(|| FieldKind::CopyableInput))
        .add(Field::text("nickname", TEXT).kind(|| FieldKind::ClearableInput))
        .add(Field::text("contact_email", TEXT).kind(|| FieldKind::Email))
        .add(Field::text("voucher", TEXT).kind(|| FieldKind::CodeGenerator))
        .add(Field::text("teaser", TEXT).kind(|| FieldKind::CountedText {
            recommended_length: 160,
            lines: Some(4),
            hint: "seo.descriptionHint",
        }))
        // Numbers and booleans
        .row([
            Field::integer("quantity", QUANTITY).span(6),
            Field::decimal("price", PRICE).tip("form.priceHint").span(6),
        ])
        .add(Field::sort())
        .add(Field::checkbox("is_active", true))
        .add(Field::checkbox("is_featured", false).kind(|| FieldKind::Switch))
        // Dates and times
        .add(Field::required_date("event_date", "form.dateRequired"))
        .add(Field::date("published_at"))
        .add(Field::time("opens_at"))
        .add(Field::date_range(DateRange::new()))
        .add(Field::date_range(date_range!("booking")))
        // Map
        .add(Field::coordinates(Coordinates::new()))
        // Relations and choices
        .add(Field::required_relation("category_id", "form.categoryRequired"))
        .add(Field::relation("author_id", false))
        .add(Field::relation("parent_id", false))
        .add(Field::relation("tags", false))
        .add(Field::relation("related", false))
        .add(Field::control("layout", layouts))
        // Media
        .add(
            Field::image("image_media_id")
                .formats(&["jpg", "png"])
                .max_size(1024)
                .max_dimension(2000),
        )
        .add(Field::document("doc_media_id").formats(&["pdf"]).max_size(5120))
        .add(Field::upload("banner_media_id", UploadField::image).extra_msg("form.bannerHelp"))
        .add(Field::image_crop("image_crop_media_id"))
        // Controls without rules
        .add(Field::control("password", || FieldKind::Password { min_length: Some(10) }).required())
        .add(Field::control("api_key", || FieldKind::PasswordGenerator))
        .add(Field::control("created_at", || FieldKind::ReadOnly).saved_record_only())
        // Restrict visibility and drop submissions from other Admin Users
        .add(
            Field::text("internal_note", TEXT)
                .readable_by(AdminUser::is_su)
                .writable_by(AdminUser::is_su),
        )
        // seo_title, seo_description and seo_no_index, in the SEO tab
        .group(Fields::seo)
}

fn layouts() -> FieldKind {
    let options = [("wide", "Wide"), ("narrow", "Narrow")].map(|(value, label)| RelationOption {
        value: value.to_owned(),
        label: label.to_owned(),
    });
    FieldKind::TextSelect {
        options: options.to_vec(),
    }
}

async fn populated(
    showcase: Option<&Showcase>,
    options: Vec<RelationOption>,
    tree: FieldKind,
) -> laravel::Result<Vec<(&'static str, FieldKind)>> {
    let spec = field_spec();
    let upload = async |key, media_id| admin_form::media_upload(Showcase::SECTION, key, &spec, media_id).await;
    let image = upload("image_media_id", showcase.and_then(|showcase| showcase.image_media_id)).await?;
    let banner = upload(
        "banner_media_id",
        showcase.and_then(|showcase| showcase.banner_media_id),
    )
    .await?;
    let document = upload("doc_media_id", showcase.and_then(|showcase| showcase.doc_media_id)).await?;
    let crop = admin_form::image_crop(
        "image_crop",
        admin_form::SQUARE_CROPPER,
        showcase.and_then(|showcase| showcase.image_crop_media_id),
    )
    .await?;

    Ok(vec![
        (
            "category_id",
            FieldKind::Select {
                options: options.clone(),
            },
        ),
        (
            "author_id",
            FieldKind::SearchableSelect {
                options: options.clone(),
            },
        ),
        ("parent_id", tree),
        (
            "tags",
            FieldKind::MultipleSelect {
                options: options.clone(),
            },
        ),
        ("related", FieldKind::RelationCheckboxes { options }),
        ("image_media_id", image),
        ("banner_media_id", banner),
        ("doc_media_id", document),
        ("image_crop_media_id", crop),
    ])
}

fn field_api_rows(source: &str) -> Vec<String> {
    let mut rows = Vec::new();
    for item in syn::parse_file(source).expect("parse field definitions").items {
        let syn::Item::Impl(block) = item else { continue };
        let syn::Type::Path(target) = block.self_ty.as_ref() else {
            continue;
        };
        if block.trait_.is_some()
            || !target
                .path
                .get_ident()
                .is_some_and(|name| name == "Field" || name == "ImageUpload" || name == "DocumentUpload")
        {
            continue;
        }

        for item in block.items {
            let syn::ImplItem::Fn(method) = item else { continue };
            if !matches!(method.vis, syn::Visibility::Public(_)) || method.sig.ident == "new" {
                continue;
            }

            let name = &method.sig.ident;
            let prefix = if method.sig.receiver().is_some() {
                "."
            } else {
                "Field::"
            };
            rows.push(format!("`{prefix}{name}("));
        }
    }
    rows
}

fn field_kinds() -> Vec<String> {
    syn::parse_file(FIELD_KINDS)
        .expect("parse form fields")
        .items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Enum(kind) if kind.ident == "FieldKind" => Some(kind.variants),
            _ => None,
        })
        .expect("find FieldKind enum")
        .into_iter()
        .map(|variant| variant.ident.to_string())
        .collect()
}

#[test]
fn field_inventory_includes_const_constructors_and_methods_with_receivers() {
    let source = "
        impl Field {
            pub const fn sample() -> Self { todo!() }
            pub fn with_sample(&mut self) {}
            pub(crate) fn internal() {}
        }
    ";
    assert_eq!(field_api_rows(source), ["`Field::sample(", "`.with_sample("]);
}

#[test]
fn the_guide_shows_the_code_compiled_here() {
    let blocks: Vec<_> = GUIDE
        .split("```rust\n")
        .skip(1)
        .map(|block| block.split_once("```").unwrap().0)
        .collect();
    assert!(!blocks.is_empty());
    for block in blocks {
        assert!(
            include_str!("fields_guide.rs").contains(block),
            "not in tests/admin/fields_guide.rs:\n{block}"
        );
    }
}

#[test]
fn the_guide_names_every_constructor_option_and_field_kind() {
    let mut names: Vec<_> = [FIELD_SPEC, UPLOADS].into_iter().flat_map(field_api_rows).collect();
    names.extend(field_kinds().into_iter().map(|kind| format!("`{kind}`")));
    let row_labels: Vec<_> = GUIDE.lines().filter_map(|line| line.strip_prefix("| ")).collect();
    let missing: Vec<_> = names
        .iter()
        .filter(|name| !row_labels.iter().any(|label| label.starts_with(name.as_str())))
        .collect();
    assert!(missing.is_empty(), "docs/admin-fields.md has no row for {missing:?}");
}

#[laravel::test]
async fn the_example_draws_every_field_kind(_app: Application) -> laravel::Result<()> {
    let options = vec![RelationOption {
        value: 1,
        label: "First".to_owned(),
    }];
    let populated = populated(None, options, admin_form::parent_tree(Vec::new(), None)).await?;
    let fields = field_spec().form_fields_with(populated);
    let form_props = serde_json::to_value(fields)?;
    let fields = form_props.as_array().expect("form fields serialize as an array");
    let missing: Vec<_> = field_kinds()
        .into_iter()
        .filter(|kind| {
            let wire_kind = format!("{}{}", kind[..1].to_ascii_lowercase(), &kind[1..]);
            !fields
                .iter()
                .any(|field| field["kind"].as_str() == Some(wire_kind.as_str()))
        })
        .collect();
    assert!(missing.is_empty(), "the example draws no {missing:?}");
    Ok(())
}
