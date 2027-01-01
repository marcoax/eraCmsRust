# Admin Section forms and saves

Part of [Extending Admin Sections](admin-sections.md), which holds the rules for every change.

## Attach media

A media belongs to at most one record across all sections. For Attached Media, replacing it, clearing it or deleting the record only removes the reference: the row and the file stay. Gallery Media are different: the record owns them (`media.owner_section`, `media.owner_id`), deleting the record deletes their rows and files, and no upload field can claim one.

1. List every column that refers to `media` in `AdminSection::ATTACHED_MEDIA`, in `list.rs`, even one the form offers no upload for. The column name is the field key. The other sections then refuse its media.
2. Declare the uploads in `fields.rs`, and pass `media_uploads(record)` to `form_fields_with`: each upload shows the file of its own column. Their spec rules refuse a missing media, a wrong collection, one attached elsewhere, or one over the limits. Pass the record's id to `rules(rules, current_id)`, or a kept media is refused.
3. [`AdminFormProcessor`](#save-through-the-shared-process) claims them: it reads each declared column from the input's key of the same name and calls `claim_media` before it writes the record, which locks the media and checks again, so of two saves at once only one gets it. Declare the key as `Sometimes<Option<u64>>` on the input and pass it as it is to `Prepared`, so a save that omits it leaves the column as stored. A column without an upload needs its key on the input too: without one, every save of the section panics. Only a section that claims less than it submits overrides `media_claims`, as `src/models/example/form.rs` does for a new crop.

A column without an upload field, such as a crop, only keeps the media it already has. `tests/admin/attached_media.rs` shows a whole image-only section, `Poster`.

## Opting a section into the form flow

Every section with a form implements `AdminForm` (`src/admin_form/mod.rs`). The module re-exports field definitions from `fields.rs`, upload and crop helpers from `media.rs`, and the parent tree from `parent_tree.rs`. A model that nests under its own kind implements `HasTree` (`src/models/tree.rs`), fills its parent with `FieldKind::tree::<Model>(current_id)` and checks it on save with `reject_invalid_parent`, under the table's write lock. Setting, Country and Role fill their own columns only and declare them in `field_spec`: start from them. Domain adds translated titles; Article and Example add the shared translated text, media and relations.

1. In the model's `input.rs`, derive `Default` and `Serialize` on the input. `Default` is what Create shows, unless `extra_values` says otherwise.
2. Declare the fields in display order in the model's `fields.rs`, return them from `AdminSection::field_spec`, and give each key the input type of [Decode and read each field](#decode-and-read-each-field). [Admin fields](../admin-fields.md) lists the constructors, controls, options, rows and groups.
3. Implement `From<&Model>` for the input in `input.rs`. It is what Edit shows.
4. In `form.rs`, implement `AdminForm` for `fields` and [`AdminFormProcessor`](#save-through-the-shared-process) for the save, as Country and State do. Its `insert` and `change` use `create!` and `update!`, which keep the columns checked by the compiler. Only a save that also changes the session of the Admin User who saves supplies `update_from_request`, as `src/models/admin_user/form.rs` does.
5. Name the fields for the [validation messages](#name-the-fields-in-validation-messages), and add the [translated text](#translated-text) when the section has some.
6. Test create, reopen, edit, a refused submission, and an optional field both omitted and cleared. For unique text, test creation, retaining the current value and rejecting another record's value. With dependent writes, make one fail and check that nothing was saved.

The handlers in `sections.rs` need no change.

### Decode and read each field

`prepare` names each key once and takes the rule from the section's `FieldSpec` (`src/field_spec/submitted.rs`):

| Declared as | Input type | Read in `prepare` with | Follow |
| --- | --- | --- | --- |
| `required_text`, `transformed_text` | `Option<String>`, serialized with `RequiredTextField::serialize` | `submitted_text`: the transformed text | `role::NAME`, `setting::KEY` (unique), `country::ISO_CODE` (upper case) |
| Any optional column, as `text` or `unique_text` | `Sometimes<Option<T>>` with `#[serde(serialize_with = "serialize_optional")]` | Passed as it is: omitted keeps the stored value, empty clears it | `Setting.value`, `CODE` in `src/models/widget/fields.rs` |
| `decimal` | `Option<Value>` | `submitted_decimal` | `CountryInput.vat` |
| `decimal` with `required: false` | `Sometimes<Option<Value>>` | `submitted_optional_decimal`: nothing when cleared, the stored number when omitted | Its column sorts with `nulls_lowest_decimal` |
| `required_date` | `Option<String>` | `submitted_date` | The model column is a plain `Date`, ordered with `direction.of(..)`, shown with `date_text(Some(..))` in the form and `calendar_date(Some(..))` in the list |
| `required_relation` | `Option<T>` | `submitted_relation` | `country_id` in `src/models/state/fields.rs` |
| `checkbox` | `bool`, which refuses a missing one | Passed as it is | |
| `checkbox` with `writable_by` | `Sometimes<bool>` | `submitted_checkbox`: the stored flag, or the declared default on a new record, when the actor may not write it or leaves it out | |

The `submitted_*` readers of a required field refuse a missing value with the field's message. The loose types let a missing or malformed value reach that rule: a value that cannot be decoded stops the spec rules, and the form shows only part of the errors.

- **One declaration per rule**: the form, the rules and the inline writer use the same constant. Keep no `#[validate]` on the input for a field whose rules the spec owns; `Field::control` owns none, so the input declares them, as `AdminUserInput` does for `password`.
- **Unique text**: pass `current_id` to `rules(rules, current_id)`. An empty `unique_text` is stored as NULL, which any number of records may share.
- **Transformed text**: the form middleware and the inline parsing transform before the uniqueness check.
- **Relation of one record**: chain `.exists(Model::id, message)`, so `input.rs` adds no rule for it.
- **Date range, coordinates**: each control owns two input keys: match the input and the record bindings to both. Omitting or clearing both clears a saved range in Example; a missing partner fails validation.

### Populate relations, uploads and crops

Follow Example. In `fields`, build only the Field Kinds that depend on the record or the actor and pass them to `form_fields_with([(key, kind), ...])`, which keeps the declared order, label and requiredness. A populated key that is missing, undeclared or of a fixed kind panics. A form with none, like Country or Role, uses `form_fields()`.

### Fields only some Admin Users see or write

Follow `role` in `src/models/admin_user/fields.rs`: declare the key once and chain `readable_by` and `writable_by`. Never rely on the layout.

- **Reading**: `fields` loads the options only when `can_read` allows, and passes the Field Kind with no options otherwise. The shared page omits an unreadable key from `fields` and `values`, also after a refused save.
- **Writing**: the form request drops every key the Admin User may not write before validation, so the input must keep the stored value of an omitted key (`Sometimes`). Where omission alone would change stored data, as `role` decoded into a `Vec`, also check `can_write` in the save.
- **Limit**: a required text, decimal, date or relation cannot be protected with `writable_by` yet: its rules still ask a value of an Admin User whose key was dropped.

### Name the fields in validation messages

Our own messages are Label keys, added to the English and Italian admin catalogs. The framework uses `lang/<code>.json` for the [Admin Locale](../installation.md#adding-an-admin-locale).

- Add each input key to `lang/it.json` in words (`menu_title` is `menu title`), with the wording of its Italian form Label. `tests/admin/validation_messages.rs` reports a missing one.
- A field of `text_fields` also declares it as `#[validate(label = "menu title")]`, so every Secondary Locale panel uses the same name.
- When another section already uses the key with a different Label, give the input field its own English name with `#[validate(label = "social link")]`, as `SocialInput.link`, and translate that.

### Translated text

Use `translated_fields!` in the model, as `src/models/hp_slider/mod.rs` does, and pass the generated `TRANSLATED_ATTRIBUTES` to `FieldSpec::translated`.

- **Imports**: the macro takes `Rule` and `Validate` from `laravel::validation` and `BelongsTo` from `laravel::model` in the scope of `mod.rs`, with `Changes` and `Draft` when it declares `rich_text`.
- **Optional parts**: declare `slug_and_seo` only when the section uses a slug or SEO texts, and `rich_text` only for the fields to sanitize. Each works without the other.
- **Text generated when blank**: add `generated_when_blank: { permalink: Product::full_slug }` after `slug_and_seo`. Any field of `text_fields` can name an `async fn(&Record, locale, slug) -> laravel::Result<Option<String>>`, which runs in the save of each locale written, only while the field is blank.
- **Another optional string**: add its identifier to `text_fields`, its primary input as an optional column and its form control.
- **Order**: declare the translated fields next to each other. The locale panels draw them together, where the first of them is declared.
- **Requiredness**: a required field needs a value only in the Primary Locale, unless it declares `required_in_each_locale()`, as Tag and Example do. The spec holds the primary rules, `Fields::seo` included; the Secondary Locale rules stay in the translated text block.
- **Secondary Locales**: each has its own panel, posted as `secondary.<locale>.<field>`. Loop over `WebsiteLocales::secondary()` and never name a language in the code. Test the panels, including omission and clearing.
- **Dropped keys**: the form middleware drops the translated keys the Admin User may not write from every panel. Their values stay unless the whole Secondary Locale translation is removed by clearing the title and all other writable content (#272).

Mark the Secondary Locale input, and the input of a relation of several records, `#[serde(skip_serializing)]`, return those values from `extra_values`, and save them in the same transaction as the record. Keep uploads separate.

### Save through the shared process

`AdminFormProcessor` (`src/admin_form/processor.rs`) is the save every form shares, with typed steps. The section supplies:

| Step | What it does | Where it runs |
| --- | --- | --- |
| `prepare` | Checks and transforms the validated input into `type Prepared`, a struct that derives `Fill` for the model | Once, before the transaction |
| `TEXTS` | `Some(FormTexts::FORM)` on a translated section, which does not compile without it. The texts are validated before `prepare`, and saved after the record | Read once, before `prepare`; written in the transaction |
| `media_claims` | The media to claim, by default what the input submits for each column of `ATTACHED_MEDIA` | Read before `prepare`; claimed in the transaction, before the record |
| `insert`, `change` | `create!(Model { ..values })` and `update!(self { ..values })`: the columns are named once, in the struct | In the transaction |
| `write_dependents` | Relations of the saved record. Left out when there are none | In the same transaction, after the record and its texts |

`prepare` reads the input as [Decode and read each field](#decode-and-read-each-field) says.

`create_record` and `update_record` run them in one transaction. An operation that takes a lock or retries overrides those two, calls `prepare_save` first, opens its own transaction and calls `write_new` or `write_changes` inside, loading the record it changes in each attempt: calling the default `create_record` or `update_record` there would nest a transaction. `prepare_save_with` takes a `Prepared` made without an Admin User, as `src/models/article/form.rs` does. Effects outside the database go in `prepare` or after the commit.

`src/models/social/form.rs` adds an image, `src/models/metric/form.rs` translations, `src/models/faq/form.rs` both, `src/models/country/form.rs` is the simple path and `tests/admin/form_processor.rs` shows dependent writes and retries. Relations are synced in `write_dependents`: the section keeps in `Prepared` which ids the save writes and, where an omitted selection differs from an empty one, an `Option`. `src/models/admin_user/form.rs` takes the lock, then checks the actor, with the roles they hold by then, and the target before writing, `src/models/example/form.rs` locks and validates its Articles in a retried transaction, and `src/models/article/form.rs` checks parent and template under the same lock. Every section with a form saves this way: only Admin User, Example and Article open their own transaction.

## Decided behaviour

These hold for every Admin Section that has the behaviour, unless its issue says otherwise. Change one only when an issue or the maintainer decides it.

- **Slug**: unique per locale. One typed by hand is refused when taken or malformed; a generated one takes the first free suffix.
- **`is_active`**: a direct save must send it.
- **Secondary panel**: a blank one removes the translation; one with other text needs its title when the section has one.
- **Notice**: an update shows one, as a create does.
- **Media**: preserve [ADR 0001](../adr/0001-one-media-record-for-every-upload.md). A second record cannot take media already in use ([#236](https://github.com/marcoax/eraCmsRust/issues/236)).
- **Media files**: replacing or deleting a record's attached media removes no file. Gallery Media is the exception: deleting one, or the record that holds it, deletes its file once the transaction commits ([#375](https://github.com/marcoax/eraCmsRust/issues/375)).
- **APIs**: no JSON create, update, edit or duplicate of a record, and no read-only token API. The JSON that the modal of a list exchanges with the form routes is not one: it needs the admin session and a section whose `forms` open a modal ([#59](https://github.com/marcoax/eraCmsRust/issues/59)).
- **Cache**: there is no website cache. Whoever introduces one must invalidate it on both form saves and inline edits (#234).
