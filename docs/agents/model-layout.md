# Model layout

Mandatory for every model with an Admin Section. Decided in [#260](https://github.com/marcoax/eraCmsRust/issues/260), from decisions 19–21 of [ADR 0004](../adr/0004-model-field-specification.md#decisions). This document overrides the generic Laravel for Rust skills, which keep a model's factory in the model file.

A model without an Admin Section may stay in one file, `src/models/<model>.rs`, with its factory, until it needs a second file. From then on it follows this layout.

AdminUser already follows the layout of [#473](https://github.com/marcoax/eraCmsRust/issues/473), which splits hooks and domain behaviour into files of their own; every other model follows this document until [#474](https://github.com/marcoax/eraCmsRust/issues/474) updates it.

## One place for each thing

The model lives in `src/models/<model>/`. Each file exists only when it has content: never create an empty one. When the content exists, it goes in the file below and nowhere else.

| File | Holds, in this order |
| --- | --- |
| `mod.rs` | Imports; `mod` declarations in alphabetical order; re-exports (`pub use` of what callers outside the model import, `pub(crate) use fields::{…}` of the field constants other files use); then what the model is: the `#[model]` struct, relations, default eager loads, the translated attributes (`translated_fields!`), slug configuration, what a copy takes and leaves out (such as Article's `slug`), constants, model hooks, domain behaviour and domain errors. No input, factory, field spec, columns or Admin trait implementation. |
| `fields.rs` | Field constants (rules, transformations, messages), then `pub(super) fn field_spec() -> FieldSpec`, which composes them. The only place where a field's rule is declared. |
| `input.rs` | The request input struct, its `Default` when not derived, constructors for code outside a request (`ExampleInput::titled`), `From<&Model>` (the values the form shows), input checks that need the database (`ExampleInput::validate_articles`) and `impl ValidatesRequest`, whose `rules()` calls `Model::field_spec().rules(…)`. Rules come from `fields.rs`, never declared again. The one exception is the per-locale text input (`ArticleTextInput`), which `translated_fields!` in `mod.rs` generates with the translation model. |
| `form.rs` | `impl AdminForm`, `impl AdminFormProcessor` with its `Prepared` struct, and nothing else: `fields()` from `Self::field_spec()`, populating values, relations and previews for a record and an Admin User, and the typed `create!` and `update!` saves in `insert` and `change`. Private helpers of the form stay here. |
| `list.rs` | `impl AdminSection` (section key, page title, `field_spec()` delegating to `super::fields::field_spec()`, id, title, deletion, `ATTACHED_MEDIA`), then the list's page data and filters, declared with `list_filters!`, `impl AdminList` (query, cells, selection, export columns) and its helpers, and last the section's columns with `list_columns!` (`id`, `is_active` and the timestamps from their [shared macros](admin-sections-new.md#add-a-list-then-enable-its-form)), whose writable cells reuse the constants of `fields.rs`. Methods whose [trait default](admin-sections-lists.md#write-only-what-differs-from-the-trait-defaults) fits are left out. |
| `presenter.rs` | What a record looks like when it is shown: ordinary methods that format or combine its values. See [Presenters](#presenters). |
| `builder.rs` | Typed query extensions of the model, such as `RoleBuilder`. |
| `translation.rs` | Code specific to the translation model, when it outgrows `mod.rs`. The translated attributes stay declared in `mod.rs`. |
| `factory.rs` | The `#[factory]` struct, its `definition` and its states. `mod.rs` re-exports it only when code outside the model names it, as `newsletter/mod.rs` does with `NewsletterFactory`; `Country::factory()` needs no re-export. |

Keep existing domain modules, such as `article/placeholder_content.rs`.

## Presenters

`src/models/<model>/presenter.rs` holds the methods that format a record for a reader: names put together, dates and prices as text, excerpts, labels, public addresses, link targets, icons. They are plain methods in an `impl` block of the model, called as `product.full_slug(…)`.

- A method reads the record and returns a value. It never saves: a missing permalink is written by the save, with `generated_when_blank`, not by the method that reads it.
- Return data, not markup: a colour and not `background-color:…`, a title and not HTML. React draws it.
- Labels stay with the page: return a value or a Label key, never a translated sentence.
- The cells of an admin list stay in `list.rs` and the values of a form in `form.rs`; both may call the presenter.
- What decides rather than shows, such as whether a product can be bought, is domain behaviour and stays in `mod.rs`.
- What several models share is a shared function. Path patterns are in `src/config/website_routes.rs`.
- Add a method with the first feature that uses it, never ahead of it.

## What stays central

Shared mechanisms stay in shared code: a model declares data, never a second implementation. Copying a record works the same way: the model declares in `form.rs` what a Copy leaves out and which relations it takes along, and `src/admin_form/copy.rs` copies it.

`src/config/admin_list.rs` keeps the `SECTIONS` registry and each section's `ListSection`: routes, menu, search fields, actions, order, page sizes and roles. It points to the columns and filters the model declares (`columns: Country::COLUMNS`, `search: Country::FILTERS`).

## Keep `mod.rs` readable

Opening `mod.rs` shows what the model is. Never reduce it to a list of `mod` and `pub use`. Moving code out never changes a public import: re-export what callers already use, as `newsletter/mod.rs` does with `NewsletterFactory`.

## Moving a model to this layout

Every model follows the same steps, one model per PR, with no change in behaviour, labels or factory values:

1. Move its `list_columns!` from `src/config/admin_list.rs` to the end of `list.rs`, and drop the imports the registry no longer uses.
2. Move `impl AdminSection` to `list.rs` and `field_spec()` to `fields.rs`. A model without `field_spec()`, whose form builds `FormField`s by hand and whose input declares its own rules, gets one in `fields.rs`; `form.rs` and `input.rs` then read it, with `form_fields_with` for fields populated at request time, such as a relation's options.
3. Declare every field with `.add(Field::…)` or `.row([…])`.
4. Move the input, its `From<&Model>` and `ValidatesRequest` to `input.rs`, and the factory to `factory.rs`.
5. Re-export from `mod.rs` every symbol callers imported before, and nothing more.
6. Update the model's row in the [capability matrix](../architecture/admin.html#matrice).

Media ids follow [Attach media](admin-sections-forms.md#attach-media).

### Cases a model brings

- **A rule the spec cannot express** stays next to the spec's rules in `input.rs`, appended to the same field: `Rules::field` adds to the rules a field already has. Product requires two quantities that show no asterisk. Name the missing capability in the PR.
- **Checkbox defaults** come from the spec: the input's `Default` reads `Model::field_spec().checkbox_default(key)`, as `CountryInput` does, so the default lives only in `fields.rs`.
- **A shared item whose last caller was this model** is removed in the same PR, after a search shows no caller left, as #289 did with `RequiredRelationField::rules`.

## Reference models

Every section declares its fields once ([ADR 0004](../adr/0004-model-field-specification.md)). Country is the reference for a form section and Newsletter for a list-only one.
