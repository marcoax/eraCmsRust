# Model layout

Mandatory for every model with an Admin Section. Decided in [#260](https://github.com/marcoax/eraCmsRust/issues/260), from decisions 19–21 of the [field specification](../architecture/admin-fields.md) and [ADR 0004](../adr/0004-model-field-specification.md). This document overrides the generic Laravel for Rust skills, which keep a model's factory in the model file.

A model without an Admin Section may stay in one file, `src/models/<model>.rs`, with its factory, until it needs a second file. From then on it follows this layout.

## One place for each thing

The model lives in `src/models/<model>/`. Each file exists only when it has content: never create an empty one. When the content exists, it goes in the file below and nowhere else.

| File | Holds |
| --- | --- |
| `mod.rs` | What an eraCms PHP model class holds: the `#[model]` struct (its typed fields are PHP `$fillable` and casts), relations, default eager loads (PHP `$with`), the translated attributes (`translated_fields!`, PHP `$translatedAttributes`), slug configuration, what a copy takes and leaves out (PHP `$cloneable_relations` and `$clone_exempt_attributes`, such as Article's `slug`), model hooks, domain behaviour and domain errors. Module declarations and public re-exports come first, after the imports. |
| `fields.rs` | Field constants (rules, transformations, messages) and the `field_spec()` that composes them. PHP `getFieldSpec()` and `addValidation()`. |
| `input.rs` | The request input structs, their `Default`, `From<&Model>` and `ValidatesRequest`. Rules come from `fields.rs`, never declared again. The one exception is the per-locale text input (`ArticleTextInput`), which `translated_fields!` in `mod.rs` generates with the translation model. |
| `form.rs` | `impl AdminForm`: populating values, relations and previews for a record and an Admin User, and the typed `create!` and `update!` saves. |
| `list.rs` | `impl AdminSection`, `impl AdminList` (query, filters, cells) and the section's columns with `list_columns!`. |
| `builder.rs` | Typed query extensions of the model (PHP `#[UseEloquentBuilder]`), such as `RoleBuilder`. |
| `translation.rs` | Code specific to the translation model, when it outgrows `mod.rs`. The translated attributes stay declared in `mod.rs`. |
| `factory.rs` | The factory and its states (PHP `#[UseFactory]`, `database/factories/`). |

Keep existing domain modules, such as `article/placeholder_content.rs`.

## What stays central

Shared mechanisms stay in shared code: a model declares data, never a second implementation. Copying a record, when it is implemented, follows PHP `HasModelReplicator`: the model declares what is copied, a shared mechanism copies it. Today the `copy` action is disabled in every section.

`src/config/admin_list.rs` keeps the `SECTIONS` registry and each section's `ListSection`: routes, menu, search fields, actions, order, page sizes and roles. It points to the columns the model declares (`columns: Country::COLUMNS`).

## Keep `mod.rs` readable

Opening `mod.rs` shows what the model is. Never reduce it to a list of `mod` and `pub use`. Moving code out never changes a public import: re-export what callers already use, as `newsletter/mod.rs` does with `NewsletterFactory`.

## Reference models and migration

Country (`src/models/country/`) and Newsletter (`src/models/newsletter/`, list only, no input) follow this layout. The other sections move to it in [#262](https://github.com/marcoax/eraCmsRust/issues/262), one model per PR, with no change in behaviour.
