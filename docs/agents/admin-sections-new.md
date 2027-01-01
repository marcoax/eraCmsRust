# Registering an Admin Section

Part of [Extending Admin Sections](admin-sections.md), which holds the rules for every change.

## Add a list, then enable its form

1. Implement `AdminSection` and `AdminList` for the model. Choose one unique, explicit `SECTION` key. For example, Article uses `articles` even though its page title is Pages. Keep this key stable across model renames.
2. Declare the columns with `list_columns!` in the model's `list.rs`. In `src/config/admin_list.rs`, declare the model type once on `ListSection`. Derive the key, model metadata, typed handlers and links from it. Point to the model's columns (`columns: Country::COLUMNS`) and filters (`search: Country::FILTERS`, or `&[]` without any), and supply the section roles and only the action overrides needed. Keep menu labels, placement and visibility in `SectionMenu`, and pass it one of the shared `DashboardGroup` constants: the group, not the section, declares its label and whether it starts closed.
3. Add the declaration once to `SECTIONS`, before `EXAMPLES`: the array gives the order of the sidebar and of the dashboard, and Example stays last in both. Check the generated list links and direct requests, including when the menu entry is hidden. No per-model registration belongs in `src/routes/admin.rs`.
4. To add the form later, follow [the form steps](admin-sections-forms.md#opting-a-section-into-the-form-flow) and opt in on the same typed declaration. Require `AdminForm` at compile time. Keep list-only sections usable without that trait.

5. Classify the section's initial records, as below.

Newsletter is list-only: see `NEWSLETTERS`, `src/models/newsletter/` (columns in `list.rs`, no input) and `tests/admin/newsletters.rs`. Country shows a decimal field shared by the form and inline edits: `VAT`, drawn with `FormField::decimal`. For a section whose records and choices depend on who is logged in see `ADMIN_USERS`, `src/models/admin_user/`, the two admin translation files and `tests/admin/user_section.rs`. Its first position in Tools is visible to `su` and `admin`. The latter cannot see, open, change or assign superusers. A missing form leaves inline editing available where authorized.

For inline writes, follow [ADR 0003](../adr/0003-admin-inline-edits.md). Declare columns once with `list_columns!` in the model's `list.rs`, as `src/models/country/list.rs` does. Declare `id`, `is_active`, `created_at` and `updated_at` with the shared `id_column!`, `is_active_column!`, `created_at_column!` and `updated_at_column!` of `src/admin_list/columns.rs`, never with `Column::new`; choose which to show and in which order, and close each as any column:

```rust
id_column!(Faq).read_only(),
is_active_column!(Faq).writable(&cell_writer!(Faq, is_active, BooleanField)),
created_at_column!(Faq).read_only(),
updated_at_column!(Faq).read_only(),
```

For inline access use `.read_only()` or `.writable(&cell_writer!(Setting, domain, setting::DOMAIN))`. Reuse the form field definition. A custom `CellWriter` is for domain-specific writes such as `AdminUser::save_active`, not for bypassing validation.

For a model that implements both traits, the entire routing change to enable its form is one line, as exercised with Role in `tests/admin/registry.rs` and `tests/admin/role_section.rs`.

```diff
-    routes: SectionRoutes::list::<Role>(),
+    routes: SectionRoutes::with_form::<Role>(),
```

Set `menu.visible` to false to hide the navigation entry while keeping direct access. Use `Actions::DEFAULT` for standard access and override only local exceptions. A suggestion filter declares its lookup in `Filter::suggest`. The same field key may have a different lookup in another section.

Paths below are relative to the configured Admin Path. Substitute the section key and retain each existing model binding parameter, for example `/list/settings/{setting}`.

| Method and path | Registered for | Additional authorization |
| --- | --- | --- |
| GET `/list/{section}` | Every list | Section list access |
| PATCH `/list/{section}/{record}` | Every list | `edit` and an editable column visible to the Admin User |
| DELETE `/list/{section}/{record}` | Every list | `delete` |
| DELETE `/list/{section}` | Every list | Both `delete` and `selectable` |
| GET `/exportlist/{section}/{format}` | Every list | `export` and declared export columns. An unknown format is a 404 |
| GET and POST `/create/{section}` | Enabled form | `create` for opening and storing |
| GET and PUT `/edit/{section}/{record}` | Enabled form | `edit` for opening and updating. `AdminSection::is_own_record` replaces the section role: Admin User uses it for the Profile |

## Required timestamps

In a new section both timestamps are NOT NULL. Declare `table.timestamp("created_at")` and `table.timestamp("updated_at")`, as the `newsletters` migration does, and plain `Timestamp` model fields. `table.timestamps()` creates nullable columns: one NULL row breaks the list of a model with plain fields.

## Classify the initial records

For every new section, assess two sets of records separately. Either may be empty: say so in the handoff.

| Set | Question | Where it goes |
| --- | --- | --- |
| Essential | Does the site or the admin fail, or lose a feature, without this record? | The Skeleton profile: a seeder in `database/seeders/`, called by `skeleton` |
| Sample | Does it only help someone try the feature? | The Dummy profile: `database/seeders/dummy.rs` |

Include a Setting or Domain Value only when a feature reads it. Sample text follows the configured Website Locales, and each sample file is a small one we may ship, in `database/seeders/media/`, stored once per content with `Media::store_bytes`. Every function marked `#[seeder]` calls `refuse_production` first, because `db:seed` can run it by name: `tests/commands/install.rs` checks them all. Never put a record in a migration.

## Apply shared defaults

Use `ActionAvailability` consistently. `Enabled` still requires the applicable section access. `WithRoles` adds a role check with the existing `su` allowance. `Disabled` is final, even for `su`. Preserve existing section overrides when replacing repeated declarations with defaults.

| Action | Default | Effective rule |
| --- | --- | --- |
| `create` | Enabled | Opening and submitting a new record require an enabled form. |
| `edit` | Enabled | Covers both form edits and inline writes. Inline does not need a form. |
| `delete` | Enabled | Required for single and bulk deletion. |
| `selectable` | Enabled | Can only restrict bulk deletion further. |
| `copy` | Disabled | Also requires `create`, and a `forms.copy` view: without one the button is drawn disabled and a direct request answers 403. |
| `forms` | Pages, no Copy | How the list opens Create, Edit and Copy, each on its own. It grants nothing: the actions above still decide. |
| `view` | Disabled | Keep unavailable in all sections pending separate work. |
| `impersonate` | Disabled | Admin Users only, `su`. `can_impersonate` decides for the list and the start request; a row shows it only where `AdminList::impersonation_url` answers. |
| `export` | Disabled | Also requires `EXPORT_COLUMNS` in the model: `can_export` decides for the list and the download. |
| `placeholder_content` | Disabled when absent | Requires explicit configuration, the global feature switch, creation permission and the configured roles. |

For Domain Value, disabling `delete` also removes selection. For Example, restrict `delete` to the current roles once and let `selectable` inherit that restriction. To allow only single deletion, disable `selectable` alone. An existing disabled placeholder for an unimplemented action must never acquire a working URL through a default.

## Verify the behaviour

- Exercise generated URLs and direct HTTP requests. Check the Admin Path, login redirects, section-role denials, typed binding, validation, CSRF and persisted state. With valid authentication, section access and CSRF where required, expect 404 for absent form routes and 403 for disabled actions. Existing role-based page redirects remain distinct.
- Check the POST create paths carefully. Role sets `store_requires_section_role`. Sections with the default policy allow `su` to store outside the section roles. Both policies require the create action. Test the `create` action independently of `edit`.
- Register GET `/list/{section}/suggest/{field}` once. A visible `FilterKind::Suggest` enables lookup without another flag. Test two sections with the same filter key and different results. Reject unknown sections and unknown, hidden or incompatible filters. Preserve section authorization before lookup.
- Exercise Article placeholder generation with and without configuration and permission. Keep the existing shared upload route and explicit Article operation. Preserve `section.key` for [React templates #163](https://github.com/marcoax/eraCmsRust/issues/163).
- Prove locality with a list-only fixture, then enable its form. Show the files changed for this second use. Run the [Admin Sections HTTP tests](../../tests/admin/sections.rs) and the [Domain HTTP tests](../../tests/admin/domains.rs). Cover both DELETE paths for Domain Value and verify that records stay unchanged when a request is refused.
