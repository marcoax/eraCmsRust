# Admin Section HTTP baseline

> Historical snapshot before #149. The differences and pending checks below describe that revision. For current field rules and inline dispatch, see the [extension guide](admin-sections.md) and [ADR 0003](../adr/0003-admin-inline-edits.md).

[Issue #150](https://github.com/marcoax/eraCmsRust/issues/150) covers the behaviour before the [#149 migration](https://github.com/marcoax/eraCmsRust/issues/149). Run the suites below with `cargo test`. File names are relative to `tests/`. Reopening means a new authenticated GET of the edit page and inspection of the Inertia props consumed by `Admin/Edit`.

| Admin Section | Existing HTTP coverage | Added or strengthened in #150 |
| --- | --- | --- |
| Setting · `admin_settings.rs` | Create, edit with own key, reject duplicate key or missing domain, clear inline values, deny an editor | Check empty defaults. Clear populated value and description together, reload both as null. Check the key and sibling fields after each inline change. |
| Role · `admin_role_section.rs` | Create and edit, keep own name, reject another name and nonnumeric level in both editors | Reopen a created Role. Check each inline change independently, reject inline description even for su, check count and unchanged name and level after denied writes. |
| Domain Value · `admin_domains.rs` | Bilingual creation, explicit secondary title removal, required value in both editors, denied admin writes | Check defaults, omit secondary title and sort on update, then edit value inline and reopen. Check title, domain, sort and Published state across cell changes. |
| Article · `admin_article_form.rs`, `admin_articles.rs`, `admin_article_image.rs`, `admin_article_media.rs` | Defaults, saved translations, slug, validation, guest and CSRF rejection, menu and publication toggles, sort limits, attachment replacement and removal | Change title with both media IDs submitted, then sort inline and reopen with both IDs intact. Deny direct store, update and sort requests from an Admin User without roles in `admin_roles.rs`. |
| Example · `admin_examples.rs`, `admin_lists.rs`, `admin_roles.rs` | Localized text, omission and clearing, relations, invalid dates and coordinates, uploads, editable sort, read-only switches and denied admin access | Check exact form redirect destinations. Reopen after sorting with title, Article relation and both media IDs intact. Submit a valid relation in denied form requests. |

`admin_sections.rs` exercises Article and Example with list query parameters on creation, save and return to edit, plus a rejected translation. `tests/admin_form.rs` checks field layout and tree construction separately.

## PHP comparison

Source review against eraCmsPhp at `5cf1af5`. The PHP list configuration and each model's `getFieldSpec()` define the columns and form fields. Section and action middleware guard the requests. In Rust, see `src/config/admin_list.rs` and `require_section_role`.

- **Create and edit.** PHP's `AdminPagesController` passes a new or loaded model through `AdminSectionViewModel::edit` to Blade and `AdminForm`. Rust's `sections::form_page` uses each model's `AdminForm::fields` and the shared `admin_form::form_values`.
- **Store and update.** PHP's `AdminFormRequest` builds field rules. `AdminFormFieldsProcessor` casts fields, assigns slugs, tracks authors, processes media, saves the model, relations and translations in a transaction, then clears applicable caches. Rust validates typed inputs and delegates to `create_record` or `update_record`. Both flows return to edit with the list query. The tests cover observable saves, without claiming parity for every PHP side effect.
- **Inline.** PHP's `AdminListFieldRequest` shares `BuildsFieldSpecRules` with the form and accepts field-spec attributes as well as editable columns. `AjaxController::update` writes the selected attribute or translation and returns JSON. Rust's `list_changes::update` checks a role-visible editable column, calls `AdminList::change` and redirects back. This narrower permission is intentional under [#146](https://github.com/marcoax/eraCmsRust/issues/146).

## Differences and open checks

- PHP marks Setting value required in its field metadata. Rust allows clearing it in both editors under #149. PHP's Domain field uses a plain input while Rust requires a domain name. A PHP display flag alone does not establish server validation.
- [ADR 0001](../adr/0001-one-media-record-for-every-upload.md) replaces file names with media IDs. Preservation on form update assumes the IDs are resubmitted. Omitting them can remove attachments. Rust also sanitizes rich text on the server.
- Field rules remain separate. For example, Role level uses an integer on the form and a digits-only check inline. Reconcile constraints in #149 phase 3. Phase 4 still needs an injected dependent-write failure for ordinary form saves. Validation rejection alone cannot prove rollback.
- The current inline handler selects the first recognized change in handler order when multiple valid fields arrive. An unrecognized field alone falls through to a sort error. Phase 5 (#146) should reject ambiguous and unknown inputs explicitly. The baseline does not enshrine that dispatch order.
