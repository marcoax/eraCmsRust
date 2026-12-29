# Admin fields

Every field an Admin Section form can have, and how to declare it. A model declares its fields once, in `src/models/<model>/fields.rs`; the form, its validation and its uploads read that declaration.

- [Complete example](#complete-example)
- [Field constructors](#field-constructors)
- [Controls](#controls)
- [Options](#options)
- [Rows and groups](#rows-and-groups)
- [Filling relations and media](#filling-relations-and-media)
- [Coming from eraCms PHP](#coming-from-eracms-php)

To build a whole section, follow [Extending Admin Sections](agents/admin-sections.md) or the [walkthrough](walkthroughs/add-an-admin-section.md). The Examples section of the admin shows most of these fields live: its declaration is [src/models/example/fields.rs](../src/models/example/fields.rs).

## Complete example

This imaginary `Showcase` model uses every constructor and every control. Copy the lines you need. The code is compiled and checked by [tests/admin/fields_guide.rs](../tests/admin/fields_guide.rs), which also has the imports.

```rust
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
```

In a real model the function is `pub(super) fn field_spec()`. The rules it uses are constants in the same file, so an inline edit in the list can reuse them:

```rust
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
```

The first argument is the field key: the name of the input field and, for a saved field, of its column. Labels, messages and hints are Label keys: add new ones to both `resources/js/i18n/en/admin.json` and `resources/js/i18n/it/admin.json`. Without `.label(…)`, the Label key is `field.` followed by the key in camel case, such as `field.eventDate`.

The example builds the form controls. Add the matching input and save logic when you use them in a section.

- For the translated RichText field `description`, declare `rich_text: [description]` in the model's translation declaration. The translation hooks then sanitize the HTML on create and update. Follow the [Example model](../src/models/example/mod.rs), which registers `description_2`.
- For the protected optional field `internal_note`, use `Sometimes<Option<String>>` in the input and keep the stored value when the field is omitted. An explicit empty value from an authorized user clears it. If omission would otherwise change stored data, guard the write with `spec.can_write("internal_note", actor)`. Use this pattern with optional fields. Required text, decimal, date and relation rules still reject a missing value after the request drops the key. See [Opting a section into the form flow](agents/admin-sections.md#opting-a-section-into-the-form-flow) for the typed input and validation rules.

## Field constructors

| Constructor | Default control | Column in the migration | Checked on save |
| --- | --- | --- | --- |
| `Field::required_text(key, RequiredTextField)` | `Input` | `string` | Present, maximum length, unique if declared |
| `Field::text(key, TextField)` | `Input` | `string`, nullable | Maximum length |
| `Field::unique_text(key, UniqueText)` | `Input` | `string`, nullable, unique | Maximum length, no other record has it |
| `Field::transformed_text(key, TransformedText)` | `Input` | `string` | As `required_text`, after the transformation, such as `.uppercase()` |
| `Field::textarea(key, TextField)` | `Textarea` | `text`, nullable | Maximum length, if any |
| `Field::slug(key)` | `ClearableInput` | `string`, nullable | Lowercase letters, digits and hyphens, up to 255 characters |
| `Field::link(key)` | `Link` | `string`, nullable | `http` or `https` address, up to 255 characters |
| `Field::colour(key)` | `Colour` | `string` of length 7, nullable | `#RRGGBB` |
| `Field::integer(key, IntegerField)` | `Integer` | `integer` | Minimum and maximum, required if declared |
| `Field::sort()` | `Integer` | `sort`, `integer` | Zero or more |
| `Field::decimal(key, DecimalField)` | `Decimal` | `decimal` with the same precision and scale | Precision, scale and minimum, required if declared |
| `Field::checkbox(key, default)` | `Checkbox` | `boolean` | No rule of its own; `default` is the value on Create |
| `Field::date(key)` | `Date` | `date`, nullable | Real date, `DD-MM-YYYY` |
| `Field::required_date(key, message)` | `Date` | `date` | Present, real date |
| `Field::time(key)` | `Time` | `time`, nullable | `HH:mm`, 24-hour clock |
| `Field::date_range(DateRange)` | `DateRange` | Two `date` columns, nullable | Both dates or neither, end not before start |
| `Field::coordinates(Coordinates)` | `Coordinates` | Two `decimal(10, 7)` columns, nullable | Both values or neither, valid latitude and longitude |
| `Field::relation(key, required)` | Chosen in `form.rs` | `foreign_id`, nullable, or a pivot table | Nothing: `required` only draws the asterisk |
| `Field::required_relation(key, message)` | Chosen in `form.rs` | `foreign_id` | Present |
| `.exists(column, message)`, on a relation of one record | Unchanged | Unchanged | Also: the chosen record is stored |
| `Field::image(key)` | `ImageUpload` | `foreign_id` to `media`, nullable, unique | Existing image within the limits, not attached elsewhere |
| `Field::document(key)` | `DocumentUpload` | `foreign_id` to `media`, nullable, unique | Existing document within the limits, not attached elsewhere |
| `Field::upload(key, UploadField::image)` | `ImageUpload`, or `DocumentUpload` with `UploadField::document` | As `image` and `document` | As `image` and `document`, with the default limits |
| `Field::image_crop(key)` | `ImageCrop` | `foreign_id` to `media`, nullable, unique | Nothing: validate the new crop with `ValidCrop` in `input.rs` |
| `Field::control(key, kind)` | The one given | Any, or none | Nothing: declare the rules in `input.rs` |

`DateRange::new()` uses the keys `date_start` and `date_end`, and `Coordinates::new()` uses `lat` and `lng`. For other keys use `date_range!("booking")`, which gives `booking_date_start` and `booking_date_end`, `coordinates!("departure")`, or `.start_key(…)`, `.end_key(…)`, `.lat_key(…)` and `.lng_key(…)`.

How `input.rs` decodes each value is in [Opting a section into the form flow](agents/admin-sections.md#opting-a-section-into-the-form-flow).

## Controls

A control is a `FieldKind`: what the user sees. The constructor picks one; `.kind(|| FieldKind::X)` draws another and keeps the rules of the constructor.

| `FieldKind` | What it shows | How to get it |
| --- | --- | --- |
| `Input` | One line of text | The text constructors |
| `Textarea` | Several lines of text | `Field::textarea` |
| `RichText` | CKEditor | `.kind(…)` on a `textarea`. Configure HTML sanitization in the model's save path, as shown above for translated fields |
| `CountedText` | Text with a counter and a recommended length, which warns without refusing | `.kind(…)`, or the SEO group |
| `Email` | Email input | `.kind(…)`; add the email format rule in `input.rs` |
| `CopyableInput` | Text with a copy button | `.kind(…)` |
| `ClearableInput` | Text with a clear button | `Field::slug`, or `.kind(…)` |
| `CodeGenerator` | Text with a button that generates a code | `.kind(…)` or `Field::control` |
| `Link` | Link input | `Field::link`; `.kind(…)` on a `text` that also accepts something other than an `http` address |
| `Colour` | Colour picker | `Field::colour` |
| `Password` | Password that can be shown while typing | `Field::control` |
| `PasswordGenerator` | Password with a button that generates it | `Field::control` |
| `ReadOnly` | A value that cannot be edited | `Field::control` |
| `Integer` | Whole number | `Field::integer`, `Field::sort` |
| `Decimal` | Number with decimal places | `Field::decimal` |
| `Checkbox` | Checkbox | `Field::checkbox` |
| `Switch` | On/off switch | `.kind(…)` on a `checkbox` |
| `Date` | Date picker | `Field::date`, `Field::required_date` |
| `DateRange` | Start and end date | `Field::date_range` |
| `Time` | Time picker | `Field::time` |
| `Coordinates` | Google map with address search and a marker | `Field::coordinates` |
| `Select` | Select of records | Filled in `form.rs` |
| `SearchableSelect` | Select with a search | Filled in `form.rs` |
| `MultipleSelect` | Select of several records | Filled in `form.rs` |
| `RelationCheckboxes` | One checkbox per record | Filled in `form.rs` |
| `ParentTree` | Select of the records in their tree | Filled in `form.rs` with `admin_form::parent_tree` |
| `TextSelect` | Select whose values are text, not ids | `Field::control` for a fixed list, otherwise filled in `form.rs` |
| `ImageUpload` | Image upload with a preview | Filled in `form.rs` |
| `DocumentUpload` | Document upload | Filled in `form.rs` |
| `ImageCrop` | Image cropped in the browser | Filled in `form.rs` |

## Options

| Option | Effect |
| --- | --- |
| `.required()` | Refuses an empty value; for a translated field, only in the Primary Locale. On `Field::control` it only draws the asterisk |
| `.required_in_each_locale()` | Requires a translated field in every website language |
| `.kind(\|\| FieldKind::X)` | Draws another control and keeps the rules |
| `.label(key)` | Another Label |
| `.tip(key)` | Help text behind the icon beside the label |
| `.extra_msg(key)` | Help text shown under the label, in parentheses |
| `.span(n)` | Columns out of 12 inside a `.row([…])` |
| `.width(classes)` | Grid width of the control |
| `.class(classes)` | CSS classes on the control itself |
| `.saved_record_only()` | Hides the field on Create |
| `.readable_by(check)` | Only these Admin Users receive the field and its value |
| `.writable_by(check)` | Drops the field from unauthorized form requests before validation. Preserve the stored value on omission and check `can_write` where needed, as shown above |
| `.formats(list)` | `image` and `document` only: accepted extensions |
| `.max_size(kilobytes)` | `image` and `document` only: maximum file size |
| `.max_dimension(pixels)` | `image` only: longest side |

Without options an image can be `jpeg`, `jpg`, `png`, `gif` or `webp`, up to 2048 KB and 3000 pixels per side; a document can be `pdf`, `zip` or `doc`, up to 2048 KB. `Field::image` and `Field::document` take only `.label(…)` and the last three options. Use `Field::upload` when an upload needs another option or a place in a row.

A field is translated when its key is in the `TRANSLATED_ATTRIBUTES` passed to `FieldSpec::translated`. A model without translations uses `FieldSpec::new(SECTION)`.

## Rows and groups

- `.add(field)` puts a field on its own row.
- `.row([a.span(6), b.span(6)])` puts fields side by side on wide screens.
- `.group(Fields::seo)` adds `seo_title`, `seo_description` and `seo_no_index` in the SEO tab. A group is a function from `FieldSpec` to `FieldSpec`, so a model can write its own, as [Product](../src/models/product/fields.rs) does with its quantities.

## Filling relations and media

Relations, uploads and crops depend on the record, so `form.rs` builds their controls and passes them to `field_spec().form_fields_with(…)`. Pass exactly one for each: a missing or undeclared key panics.

```rust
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
```

`options` holds one `RelationOption { value, label }` per record that can be chosen, and `tree` comes from `admin_form::parent_tree(nodes, record_id)`. Use `admin_form::media_uploads(record)` to build all upload controls together, as in [Article](../src/models/article/form.rs). Populate the crop separately with `admin_form::image_crop`, as in [Example](../src/models/example/form.rs).

Register every column that refers to media in `AdminSection::ATTACHED_MEDIA` in `list.rs`, including the column that stores the crop. The form processor claims what the input submits for each of those columns, so name the input key after the column. These steps let the shared save check for attachments across sections and claim the media before writing the record. They apply whether you populate the controls with `media_uploads(record)` or build them individually. See [Attach media](agents/admin-sections.md#attach-media) for the full save contract.

## Coming from eraCms PHP

| PHP form object | Rust |
| --- | --- |
| `InputObject` | `Field::text`, `Field::required_text` |
| `TextAreaObject` | `Field::textarea` |
| `WysiwygObject` | `Field::textarea` with `RichText` |
| `EmailObject` | `Field::text` or `Field::required_text` with `Email` |
| `LinkObject` | `Field::link`, or `Field::text` with `Link` |
| `ColorPickerObject` | `Field::colour` |
| `NumberObject` | `Field::integer`, `Field::decimal` |
| `SortObject` | `Field::sort` |
| `CheckBoxObject` | `Field::checkbox` |
| `DatePickerObject` | `Field::date`, `Field::required_date` |
| `DateRangeObject` | `Field::date_range` |
| `TimePickerObject` | `Field::time` |
| `GeoMap` | `Field::coordinates` |
| `SelectObject`, `RelationObject` | `Field::relation`, `Field::required_relation`, or `Field::control` with `TextSelect` |
| `MediaUploadObject` | `Field::image` |
| `MediaDocUploadObject` | `Field::document` |
| `ImageCropperObject` | `Field::image_crop` |
| `CodeGeneratorObject` | `CodeGenerator` |
| `PasswordObject`, `PasswordGeneratorObjectObject` | `Field::control` with `Password` or `PasswordGenerator` |
| `ReadOnlyObject` | `Field::control` with `ReadOnly` |

`HiddenObject`, `JsonTextAreaObject` and `FileManagerObject` have no control of the same name. The PHP type name alone does not describe a field: `GeoMap` uses the generic `COMPONENT`, and images and documents share `MEDIA`. Read the form object and its options too. [ADR 0004](adr/0004-model-field-specification.md) records the design.
