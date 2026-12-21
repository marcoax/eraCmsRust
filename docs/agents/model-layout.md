# Model layout

Mandatory for every model with an Admin Section. Decided in [#260](https://github.com/marcoax/eraCmsRust/issues/260), from decisions 19–21 of the [field specification](../architecture/admin-fields.md) and [ADR 0004](../adr/0004-model-field-specification.md). This document overrides the generic Laravel for Rust skills, which keep a model's factory in the model file.

A model without an Admin Section may stay in one file, `src/models/<model>.rs`, with its factory, until it needs a second file. From then on it follows this layout.

## One place for each thing

The model lives in `src/models/<model>/`. Each file exists only when it has content: never create an empty one. When the content exists, it goes in the file below and nowhere else.

| File | Holds, in this order |
| --- | --- |
| `mod.rs` | Imports; `mod` declarations in alphabetical order; re-exports (`pub use` of what callers outside the model import, `pub(crate) use fields::{…}` of the field constants other files use); then what an eraCms PHP model class holds: the `#[model]` struct (its typed fields are PHP `$fillable` and casts), relations, default eager loads (PHP `$with`), the translated attributes (`translated_fields!`, PHP `$translatedAttributes`), slug configuration, what a copy takes and leaves out (PHP `$cloneable_relations` and `$clone_exempt_attributes`, such as Article's `slug`), constants, model hooks, domain behaviour and domain errors. No input, factory, field spec, columns or Admin trait implementation. |
| `fields.rs` | Field constants (rules, transformations, messages), then `pub(super) fn field_spec() -> FieldSpec`, which composes them. PHP `getFieldSpec()` and `addValidation()`. The only place where a field's rule is declared. |
| `input.rs` | The request input struct, its `Default` when not derived, constructors for code outside a request (`ExampleInput::titled`), `From<&Model>` (the values the form shows), input checks that need the database (`ExampleInput::validate_articles`) and `impl ValidatesRequest`, whose `rules()` calls `Model::field_spec().rules(…)`. Rules come from `fields.rs`, never declared again. The one exception is the per-locale text input (`ArticleTextInput`), which `translated_fields!` in `mod.rs` generates with the translation model. |
| `form.rs` | `impl AdminForm` and nothing else: `fields()` from `Self::field_spec()`, populating values, relations and previews for a record and an Admin User, and the typed `create!` and `update!` saves in `create_record` and `update_record`. Private helpers of the form stay here. |
| `list.rs` | `impl AdminSection` (section key, page title, `field_spec()` delegating to `super::fields::field_spec()`, id, title, deletion, attached media), then the list's page data and `#[laravel::query]` filters struct, `impl AdminList` (query, filters, cells, selection) and its helpers, and last the section's columns with `list_columns!`, whose writable cells reuse the constants of `fields.rs`. |
| `builder.rs` | Typed query extensions of the model (PHP `#[UseEloquentBuilder]`), such as `RoleBuilder`. |
| `translation.rs` | Code specific to the translation model, when it outgrows `mod.rs`. The translated attributes stay declared in `mod.rs`. |
| `factory.rs` | The `#[factory]` struct, its `definition` and its states (PHP `#[UseFactory]`, `database/factories/`). `mod.rs` re-exports it with `pub use factory::<Model>Factory`. |

Keep existing domain modules, such as `article/placeholder_content.rs`.

## What stays central

Shared mechanisms stay in shared code: a model declares data, never a second implementation. Copying a record, when it is implemented, follows PHP `HasModelReplicator`: the model declares what is copied, a shared mechanism copies it. Today the `copy` action is disabled in every section.

`src/config/admin_list.rs` keeps the `SECTIONS` registry and each section's `ListSection`: routes, menu, search fields, actions, order, page sizes and roles. It points to the columns the model declares (`columns: Country::COLUMNS`).

## Keep `mod.rs` readable

Opening `mod.rs` shows what the model is. Never reduce it to a list of `mod` and `pub use`. Moving code out never changes a public import: re-export what callers already use, as `newsletter/mod.rs` does with `NewsletterFactory`.

## Moving a model to this layout

Every model follows the same steps, one model per PR, with no change in behaviour, labels or factory values:

1. Move its `list_columns!` from `src/config/admin_list.rs` to the end of `list.rs`, and drop the imports the registry no longer uses.
2. Move `impl AdminSection` to `list.rs` and `field_spec()` to `fields.rs`, creating `fields.rs` when the model has none.
3. Move the input, its `From<&Model>` and `ValidatesRequest` to `input.rs`, and the factory to `factory.rs`.
4. Re-export from `mod.rs` every symbol callers imported before, and nothing more.
5. Update the model's row in the [adoption table](../architecture/admin.html#adozione) with the second-use diff.

Filters, the old form paths (`start_row`, `FieldSpec::add_*`) and media ids move in their own issues.

## Reference models and migration

Country (`src/models/country/`), Newsletter (`src/models/newsletter/`, list only, no input), Example, Role and State follow this layout. Example still saves through `Example::save_form` in `mod.rs` rather than `form.rs`, until its media ids move to the shared path in [#236](https://github.com/marcoax/eraCmsRust/issues/236). The other sections move to it in [#262](https://github.com/marcoax/eraCmsRust/issues/262).
