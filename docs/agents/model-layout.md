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
| `form.rs` | `impl AdminForm`, `impl AdminFormProcessor` with its `Prepared` struct, and nothing else: `fields()` from `Self::field_spec()`, populating values, relations and previews for a record and an Admin User, and the typed `create!` and `update!` saves in `insert` and `change`. Private helpers of the form stay here. |
| `list.rs` | `impl AdminSection` (section key, page title, `field_spec()` delegating to `super::fields::field_spec()`, id, title, deletion, `ATTACHED_MEDIA`), then the list's page data and filters, declared with `list_filters!`, `impl AdminList` (query, cells, selection) and its helpers, and last the section's columns with `list_columns!` (`id`, `is_active` and the timestamps from their [shared macros](admin-sections.md#add-a-list-then-enable-its-form)), whose writable cells reuse the constants of `fields.rs`. Methods whose [trait default](admin-sections.md#write-only-what-differs-from-the-trait-defaults) fits are left out. |
| `presenter.rs` | What a record looks like when it is shown: ordinary methods that format or combine its values, as PHP `<Model>Presenter`. See [Presenters](#presenters). |
| `builder.rs` | Typed query extensions of the model (PHP `#[UseEloquentBuilder]`), such as `RoleBuilder`. |
| `translation.rs` | Code specific to the translation model, when it outgrows `mod.rs`. The translated attributes stay declared in `mod.rs`. |
| `factory.rs` | The `#[factory]` struct, its `definition` and its states (PHP `#[UseFactory]`, `database/factories/`). `mod.rs` re-exports it only when code outside the model names it, as `newsletter/mod.rs` does with `NewsletterFactory`; `Country::factory()` needs no re-export. |

Keep existing domain modules, such as `article/placeholder_content.rs`.

## Presenters

`src/models/<model>/presenter.rs` holds the methods that format a record for a reader: names put together, dates and prices as text, excerpts, labels, public addresses, link targets, icons. They are plain methods in an `impl` block of the model, called as `product.full_slug(…)`; PHP attributes (`$user->full_name`) become methods too.

- A method reads the record and returns a value. It never saves: PHP `getPermalink()` stores a missing permalink while reading it, here `generated_when_blank` does so in the save.
- Return data, not markup: a colour and not `background-color:…`, a title and not an `HtmlString`. React draws it.
- Labels stay with the page: return a value or a Label key, never a translated sentence.
- The cells of an admin list stay in `list.rs` and the values of a form in `form.rs`; both may call the presenter.
- What decides rather than shows, such as whether a product can be bought, is domain behaviour and stays in `mod.rs`, even where PHP keeps it in the presenter.
- What several models share is a shared function, as PHP `TitlePresenter`, `DatePresenter` and `SharePresenter` are shared traits. Path patterns are in `src/config/website_routes.rs`.
- Port a method with the first feature that uses it, never ahead of it, and update the table below.

The PHP presenters of the models that exist here, under `app/eraCms/Domain/` unless a path is given:

| Model | PHP presenter | Ported | Still in PHP only |
| --- | --- | --- | --- |
| Admin User | `Admin/AdminUserPresenter.php` | `full_name`, `initials` | – |
| Product | `Product/ProductPresenter.php`, `app/eraCms/SeoTools/SeoPermalinkResolver.php` | `full_slug` (`getFullSlug`) | Address: `getPermalink`, `getInfoPermalink`. Labels: `displayLabel`, `label`, `suggestLabel`, `priceRuleBadge`, `quantityTierLabels`. Images: `imageUrl`, `imageThumbUrl`, `getThumbImage`, `catalogCardImages`. Domain behaviour: `isPurchasable`, `quantityLimits`, `limitQuantity` |
| Project | `Project/ProjectPresenter.php`, `SeoPermalinkResolver.php` | `full_slug` (`getFullSlug`) | `getPermalink`, `getThumbImage` |
| Article | `Article/ArticlePresenter.php` | – | Address: `getFullSlug`, `getPermalink`, `getPermalinkById`, `navLink`. Texts: `navTitle` (menu title, else title), `btnTitle`, `altSeoTitle` (SEO title, else menu title). Style: `isFeaturedInMenu`, `navCssClass`, `breadcrumbColor` |
| News | `News/NewsPresenter.php` | – | `getPermalink`, `listUrl`, `getFormattedDate` and `getCardDate` (publication date in the site's format), `getExcerpt` (description cut to a length, with or without tags) |
| Category | `Category/CategoryPresenter.php` | – | `getFullSlug`, `getPermalink`, `nav_title`, `nav_link` |
| Contact | `Contact/ContactPresenter.php` | – | `fullName` (name and surname) |
| Newsletter | `Newsletter/NewsletterPresenter.php` | – | `coupon_url` |
| Social | `Social/SocialPresenter.php` | `link_href` (`mailto:` for an email address), `opens_in_new_tab` | `hasStackedIcon`: `WebsiteFooter.tsx` splits the icon |
| Media | `Media/MediaPresenter.php`, `Media/ImagePresenter.php` | `url` and `variant_url` (`preview`, `previewThumb`), in `media/mod.rs` and `media/variant.rs` because they read the disk | `getFileSize` (readable size), `fileExtension`, `fileTypeIcon`, `category` |
| Example | Uses `ArticlePresenter` | – | As Article |
| Several | `app/eraCms/Tools/`: `TitlePresenter.php` (Article, News, Project, Example), `DatePresenter.php` (News, Example), `SharePresenter.php` (Article, News) | – | `headingTitle` (only `<br>` kept) and `plainTitle` (no tags), `isoDate`, `shareUrl` |

The PHP models still without a counterpart here have presenters too: orders, carts, discounts, price rules, shipping and payment methods, product variants and attributes, addresses, locations, courses. Search `*Presenter.php` in the PHP checkout when one of them is ported.

## What stays central

Shared mechanisms stay in shared code: a model declares data, never a second implementation. Copying a record, when it is implemented, follows PHP `HasModelReplicator`: the model declares what is copied, a shared mechanism copies it. Today the `copy` action is disabled in every section.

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
6. Update the model's row in the [adoption matrix](../architecture/admin.html#adozione) and add its second-use paragraph.

Media ids follow [Attach media](admin-sections.md#attach-media).

### Cases a model brings

- **A rule the spec cannot express** stays next to the spec's rules in `input.rs`, appended to the same field: `Rules::field` adds to the rules a field already has. State appends the `exists` of its Country to `Field::required_relation`. Name the missing capability in the PR.
- **Checkbox defaults** come from the spec: the input's `Default` reads `Model::field_spec().checkbox_default(key)`, as `CountryInput` does, so the default lives only in `fields.rs`.
- **A shared item whose last caller was this model** is removed in the same PR, after a search shows no caller left, as #289 did with `RequiredRelationField::rules`.

## Which sections are done

The [adoption matrix](../architecture/admin.html#adozione) records each section's state and its exceptions, and the checklist of [#262](https://github.com/marcoax/eraCmsRust/issues/262) mirrors it. Country is the reference for a form section and Newsletter for a list-only one.
