# Extending Admin Sections

The [capability matrix](../architecture/admin.html#matrice) lists what every registered section declares and its exceptions; take structure from the ownership table below. The completed work is recorded in specifications [#149](https://github.com/marcoax/eraCmsRust/issues/149) and [#319](https://github.com/marcoax/eraCmsRust/issues/319).

## Before planning, teaching, implementing or reviewing

Start with the [Admin architecture map](../architecture/admin.html). If `docs/architecture-reviews/` exists locally, read the reviews relevant to the issue or capability. Check their findings against the current code, ADRs and issue decisions before relying on them.

1. Trace the operation from section configuration and field spec through rendering, authorization, validation and the database write. For a changed field, follow both the form and the list.
2. Identify the shared behaviour, the declaration that enables it and any genuine exception. Check a second section with the same capability. State which files the second use would touch.
3. If the second use would not stay local, address the missing shared capability first. For a scoped task, report the gap and link the issue covering that gap, if one exists, before expanding scope. In a teach-mode ticket, teach the missing capability rather than implementing it.

For the field constructors, controls and options to declare, use [Admin fields](../admin-fields.md). A new constructor, option or Field Kind needs its row there: `tests/admin/fields_guide.rs` checks it. For form fields, trace the declaration, population, renderer and accepted writes in the current code. [ADR 0004](../adr/0004-model-field-specification.md) records the design, which every section uses.

## Where the code goes

Every model with an Admin Section follows [Model layout](model-layout.md): which file holds the model, fields, input, form, list and factory. Country and Newsletter are the reference models.

## Who owns each decision?

| Decision | Owner |
| --- | --- |
| Which sections exist and which operations they support | Explicit section registry and typed section declaration. Menu visibility affects presentation only. |
| Standard URLs, binding, authorization flow, redirects and notices | Shared admin infrastructure. Action permissions still apply to direct requests. |
| Field identity, conversion, requiredness, constraints and label | One reusable field definition or typed rule per decision. Create, edit and inline writes supply operation and record context. |
| Existence of the record a relation chooses | `.exists(column, message)` on the relation in `fields.rs`; `FieldSpec::rules` adds the rule (`src/field_spec.rs`). A list of choices, as tags, has its own check. |
| Text limits shared by sections | `TEXT` (255 characters) and `RICH_TEXT` (no limit) in `src/admin_fields.rs`. A limit of one field, as Product's EAN13, stays in its section. |
| Layout, column visibility, inline permission, defaults and domain exceptions | Section declaration and model. Showing a field on a form never grants inline access. |
| Preparing values, processing submitted fields, saving records and applicable side effects | Shared form flow with typed model bindings. Keep exceptional behaviour explicit. |
| Whether a record may refer to a media | `src/models/media/attachment.rs`, for every section. The section only declares its columns in `ATTACHED_MEDIA`. |
| Media tab and Gallery Media | `src/config/admin_list.rs` declares `actions.media_tab`; upload, order, publication, deletion, the edit modal and the tab are shared (`src/admin_form/gallery.rs`, `src/http/handlers/admin/gallery_*.rs`, `src/models/media/`). |
| Form in a modal | `ModalForm` in `src/admin_form/mod.rs` is what a handler answers to open one: fields, values and locales. `resources/js/components/admin/form/ModalForm.tsx` draws it over the page, saves it with `PUT` to the same URL and shows its errors; the caller refreshes its own page in `onSaved`. `gallery_media_forms.rs` and `GalleryTab.tsx` use it. |
| Updating one cell | Shared inline flow, using the same conversion and rules for that field. Only update the authorized target. |

Keep compiler-checked model access. Never turn a client-supplied key into unrestricted attribute assignment.

## The second use stays local

A new Field Kind or Column Kind extends shared infrastructure once. Its second use touches only local declarations, typed bindings where necessary, translations and tests. A second use that needs an edit to another section, a named branch in a shared handler or a second definition of a field rule is the signal of a missing shared capability.

What a second use declares, all in the model's own files:

| Capability | Declaration | Example |
| --- | --- | --- |
| Translated title, lookup, search and list | `TRANSLATION = Some(Translated::RECORD)` in `list.rs`, with no `title` or `list_query` | `src/models/faq/list.rs` |
| Thumbnail column | `type Page = Thumbnails` and `thumbnails.cell(self)`; `THUMBNAIL` when `ATTACHED_MEDIA` has several columns | `src/models/faq/list.rs`, `src/models/news/list.rs` |
| Create and update | `impl AdminFormProcessor` in `form.rs` | `src/models/country/form.rs` |
| Submitted values | `field_spec().submitted_*` in `prepare` | `src/models/state/form.rs` |
| Attached Media | `ATTACHED_MEDIA`, `media_uploads(record)` in `fields` | `src/models/social/form.rs` |
| Media tab | `actions: Actions { media_tab: MediaTab { images, documents, categories }, ..Actions::DEFAULT }` in `src/config/admin_list.rs`; nothing in the model or the edit page | `ARTICLES`, `NEWS`, `PROJECTS` |
| Translated text | `const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM)` in `impl AdminFormProcessor` | `src/models/metric/form.rs` |
| Tags | The `tags` relation and `taggable!(Model)` in `mod.rs`; `Tag::options()` in `fields`, `Self::tag_ids(record)` in `extra_values`, `Tag::existing_tags` in `rules`, `save_tags` in `write_dependents`; `tag_titles()` for the cell and `Tag::filter_options()` for a filter. The shared owner is `src/models/tag/taggable.rs` | `src/models/news/`, `src/models/project/` |
| Many-to-many relation | `sync` in `write_dependents` | `src/models/example/form.rs` |
| Own locks or retries | own transaction around `write_new` and `write_changes` | `src/models/example/form.rs` |

The map shows the [merged diff of each second use](../architecture/admin.html#secondo-uso). Update the matrix row when a section gains a capability or an exception.

## Registration and access

[ADR 0002](../adr/0002-admin-section-routing.md) records the decision for [#140](https://github.com/marcoax/eraCmsRust/issues/140). The router registers every entry of `SECTIONS` at startup. The same registry supplies navigation, list actions and shared filter lookups.

### Add a list, then enable its form

1. Implement `AdminSection` and `AdminList` for the model. Choose one unique, explicit `SECTION` key. For example, Article uses `articles` even though its page title is Pages. Keep this key stable across model renames.
2. Declare the columns with `list_columns!` in the model's `list.rs`. In `src/config/admin_list.rs`, declare the model type once on `ListSection`. Derive the key, model metadata, typed handlers and links from it. Point to the model's columns (`columns: Country::COLUMNS`) and filters (`search: Country::FILTERS`, or `&[]` without any), and supply the section roles and only the action overrides needed. Keep menu labels, placement and visibility in `SectionMenu`, and pass it one of the shared `DashboardGroup` constants: the group, not the section, declares its label and whether it starts closed.
3. Add the declaration once to `SECTIONS`, before `EXAMPLES`: the array gives the order of the sidebar and of the dashboard, and Example stays last in both. Check the generated list links and direct requests, including when the menu entry is hidden. No per-model registration belongs in `src/routes/admin.rs`.
4. To add the form later, follow [the form steps](#opting-a-section-into-the-form-flow) and opt in on the same typed declaration. Require `AdminForm` at compile time. Keep list-only sections usable without that trait.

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
| GET and POST `/create/{section}` | Enabled form | `create` for opening and storing |
| GET and PUT `/edit/{section}/{record}` | Enabled form | `edit` for opening and updating. `AdminSection::is_own_record` replaces the section role: Admin User uses it for the Profile |

### Write only what differs from the trait defaults

`AdminSection` and `AdminList` supply these methods. Leave them out unless the section matches the last column.

| Method | Default | Write it when |
| --- | --- | --- |
| `AdminSection::TRANSLATION` | `None` | The title is translated: `Some(Translated::RECORD)`, as `src/models/faq/list.rs`. It supplies `find_with_title`, `title` and `list_query` |
| `AdminSection::find_with_title` | Finds the record by id, with the Primary Locale translation when `TRANSLATION` is declared | `title()` reads something else that must be loaded |
| `AdminSection::title` | The Primary Locale title of `TRANSLATION` | The title is not translated |
| `AdminList::list_query` | `join_translation()` of `TRANSLATION` | The section is not translated, keeps untitled records (Tag) or loads more relations (Article, News) |
| `AdminSection::delete_record` | Deletes the record | Deletion has its own guard or transaction, as Admin User, which checks the actor it receives again once it holds the lock |
| `AdminList::THUMBNAIL` | The only column of `ATTACHED_MEDIA` | The list shows an image and the section has several media: name the image column, as `src/models/news/list.rs` does |
| `AdminList::selected` | The selected records still there | They must be deleted in a given order, as Article |

Without `TRANSLATION`, a missing `title` or `list_query` fails `cargo build`, though not `cargo check`, as a missing `THUMBNAIL` does.

`type Page` is what the cells of a page share, loaded once by its `ListPage::load`:

- `()` when each cell reads its own record.
- `Thumbnails` for the image column: nothing to load by hand, and the cell is `thumbnails.cell(self)`, as in `src/models/widget/list.rs`.
- The section's own type when the cells share more. Implement `ListPage` for it and load its images with `Thumbnails::load(records)`, as `ExamplesPage` does in `src/models/example/list.rs`.

### Query the Primary Locale translation

`translated_fields!` implements `HasTranslations`, which gives every query of the model the three methods of `TranslationBuilder` (`src/models/builder.rs`). They derive the table, key and locale: never write that join in a section.

| Method | Records without a primary translation | Use it for |
| --- | --- | --- |
| `with_translation()` | Fail to load, unless `translation` is an `Option` | Reading titles outside the section's own record, as filter options |
| `join_translation()` | Left out | A `list_query` whose filters or order read the texts: the default with `TRANSLATION` |
| `left_join_translation()` | Kept, provided the model declares `HasOne<Option<..>>` | The same, for a list that must show them, as Tag |

Both joins also load the relation. None filters by publication or by title.

Code that needs only the titles of a translated model, as options, suggestions or labels, uses the shared read, never `with(translation)` or a query of its own. It takes one query with an inner join on the Primary Locale translation, reads only the columns named, leaves out the records without it and orders by title, then `id`. Add filters and `limit` before the call.

```rust
Tag::query().titles().await?;                               // (id, title)
Category::query().titles_with(Category::parent_id).await?; // (id, title, parent_id)
Article::query().titles_with((Article::parent_id, Article::sort)).await?;
```

A list cell showing the title of a related record loads the relation instead, `with(Relation.with(X::translation))`: it reads only the rows of the page.

### Attach media

A media belongs to at most one record across all sections. For Attached Media, replacing it, clearing it or deleting the record only removes the reference: the row and the file stay. Gallery Media are different: the record owns them (`media.owner_section`, `media.owner_id`), deleting the record deletes their rows and files, and no upload field can claim one.

1. List every column that refers to `media` in `AdminSection::ATTACHED_MEDIA`, in `list.rs`, even one the form offers no upload for. The column name is the field key. The other sections then refuse its media.
2. Declare the uploads in `fields.rs`, and pass `media_uploads(record)` to `form_fields_with`: each upload shows the file of its own column. Their spec rules refuse a missing media, a wrong collection, one attached elsewhere, or one over the limits. Pass the record's id to `rules(rules, current_id)`, or a kept media is refused.
3. [`AdminFormProcessor`](#save-through-the-shared-process) claims them: it reads each declared column from the input's key of the same name and calls `claim_media` before it writes the record, which locks the media and checks again, so of two saves at once only one gets it. Declare the key as `Sometimes<Option<u64>>` on the input and pass it as it is to `Prepared`, so a save that omits it leaves the column as stored. A column without an upload needs its key on the input too: without one, every save of the section panics. Only a section that claims less than it submits overrides `media_claims`, as `src/models/example/form.rs` does for a new crop.

A column without an upload field, such as a crop, only keeps the media it already has. `tests/admin/attached_media.rs` shows a whole image-only section, `Poster`.

### Declare the filters

A model declares its filters once, with `list_filters!` in its `list.rs`, as `src/models/example/list.rs` does. The macro generates the typed query input (`ExampleFilters`, named in `type Filters`) and `Example::FILTERS`, in the order the search bar shows them. A section without filters sets `type Filters = NoFilters`.

```rust
list_filters!(
    #[laravel::query]
    Country,
    CountryFilters,
    name: String => Filter::text("column.name", |query, name| query.filter(Country::name.contains(name))),
);
```

Keep the `#[laravel::query]` line: the macro cannot write it itself. Each entry is `key: Type => Filter`, with any `#[validate]` above it. `dates(...)` declares a date range and takes no `#[validate]`. The key is the query string parameter. `Filter` has one constructor per kind, which requires its query operation and its options or lookup, so a missing binding or a wrong type does not compile: `text`, `number`, `active_status`, `relation`, `distinct` and `suggest`.

`dates(from_date, to_date): Date => DateFilter::new(Example::date, DateMode::OpenEnded)` declares both bounds of a date range, on a required or a nullable date column. With both bounds the interval is inclusive, with neither there is no constraint. With one bound, `OpenEnded` is an inclusive lower or upper limit and `SingleDay` matches that day. In the query string, and so in tests, the bounds are written `YYYY-MM-DD`, whatever format the filter's label shows: `?from_date=2026-05-02`.

Chain `.roles(&["su", "admin"])` on a `Filter` to restrict it; date bounds have no roles. `ListSection::search_for` applies it to the field drawn, the query and the suggestion URL: a hidden filter's value in the URL changes nothing. A key no filter declares is ignored. A filter in `SECTIONS` whose model differs from its section's fails to compile.

### Required timestamps

In a new section both timestamps are NOT NULL. Declare `table.timestamp("created_at")` and `table.timestamp("updated_at")`, as the `newsletters` migration does, and plain `Timestamp` model fields. `table.timestamps()` creates nullable columns: one NULL row breaks the list of a model with plain fields.

### Classify the initial records

For every new section, assess two sets of records separately. Either may be empty: say so in the handoff.

| Set | Question | Where it goes |
| --- | --- | --- |
| Essential | Does the site or the admin fail, or lose a feature, without this record? | The Skeleton profile: a seeder in `database/seeders/`, called by `skeleton` |
| Sample | Does it only help someone try the feature? | The Dummy profile: `database/seeders/dummy.rs` |

Include a Setting or Domain Value only when a feature reads it. Sample text follows the configured Website Locales, and each sample file is a small one we may ship, in `database/seeders/media/`, stored once per content with `Media::store_bytes`. Every function marked `#[seeder]` calls `refuse_production` first, because `db:seed` can run it by name: `tests/commands/install.rs` checks them all. Never put a record in a migration.

### Apply shared defaults

Use `ActionAvailability` consistently. `Enabled` still requires the applicable section access. `WithRoles` adds a role check with the existing `su` allowance. `Disabled` is final, even for `su`. Preserve existing section overrides when replacing repeated declarations with defaults.

| Action | Default | Effective rule |
| --- | --- | --- |
| `create` | Enabled | Opening and submitting a new record require an enabled form. |
| `edit` | Enabled | Covers both form edits and inline writes. Inline does not need a form. |
| `delete` | Enabled | Required for single and bulk deletion. |
| `selectable` | Enabled | Can only restrict bulk deletion further. |
| `copy` | Disabled | Also requires `create`. No copy endpoint in #140. |
| `view` | Disabled | Keep unavailable in all sections pending separate work. |
| `impersonate` | Disabled | Admin Users only, `su`. `can_impersonate` decides for the list and the start request; a row shows it only where `AdminList::impersonation_url` answers. |
| `export` | Disabled | No export endpoint in #140. |
| `placeholder_content` | Disabled when absent | Requires explicit configuration, the global feature switch, creation permission and the configured roles. |

For Domain Value, disabling `delete` also removes selection. For Example, restrict `delete` to the current roles once and let `selectable` inherit that restriction. To allow only single deletion, disable `selectable` alone. An existing disabled placeholder for an unimplemented action must never acquire a working URL through a default.

### Verify the behaviour

- Exercise generated URLs and direct HTTP requests. Check the Admin Path, login redirects, section-role denials, typed binding, validation, CSRF and persisted state. With valid authentication, section access and CSRF where required, expect 404 for absent form routes and 403 for disabled actions. Existing role-based page redirects remain distinct.
- Check the POST create paths carefully. Role sets `store_requires_section_role`. Sections with the default policy allow `su` to store outside the section roles. Both policies require the create action. Test the `create` action independently of `edit`.
- Register GET `/list/{section}/suggest/{field}` once. A visible `FilterKind::Suggest` enables lookup without another flag. Test two sections with the same filter key and different results. Reject unknown sections and unknown, hidden or incompatible filters. Preserve section authorization before lookup.
- Exercise Article placeholder generation with and without configuration and permission. Keep the existing shared upload route and explicit Article operation. Preserve `section.key` for [React templates #163](https://github.com/marcoax/eraCmsRust/issues/163).
- Prove locality with a list-only fixture, then enable its form. Show the files changed for this second use. Run the [Admin Sections HTTP tests](../../tests/admin/sections.rs) and the [Domain HTTP tests](../../tests/admin/domains.rs). Cover both DELETE paths for Domain Value and verify that records stay unchanged when a request is refused.

## Opting a section into the form flow

Every section with a form implements `AdminForm` (`src/admin_form/mod.rs`). The module re-exports field definitions from `fields.rs`, upload and crop helpers from `media.rs`, and tree helpers from `parent_tree.rs`. Setting, Country and Role fill their own columns only and declare them in `field_spec`: start from them. Domain adds translated titles; Article and Example add the shared translated text, media and relations.

1. In the model's `input.rs`, derive `Default` and `Serialize` on the input. `Default` is what Create shows, unless `extra_values` says otherwise.
2. Declare each optional column on the input as `Sometimes<Option<T>>` with `#[serde(serialize_with = "serialize_optional")]`: a field the request leaves out keeps its value, an empty one clears it. The corresponding model column keeps `Option<T>`. Keep required inputs plain unless the shared field must report its own validation message.
   - For `RequiredTextField`, follow `RoleInput.name`. Decode into `Option<String>` so missing and blank values reach the shared required rule. Use `RequiredTextField::serialize` to show an empty string on create. In the save, read it in `prepare` with `submitted_text`.
   - For unique text, declare the typed column in the field’s `unique` function. Use `rules_for(current_id)` in the form and bind the same field to the list writer. Test creation, retaining the current value and rejecting another record’s value.
   - For an optional one-line text like `Setting.value`, declare the field once as `TextField` and add it with `.add(Field::text(..))` (`Field::textarea` for a textarea). The form, the rules and the inline writer use that one constant. Decode it as `Sometimes<Option<String>>`, as above. For unique text with its own messages, follow `setting::KEY`: `RequiredTextField` with a `unique` function, decoded as `Option<String>` and read with `submitted_text`. Where the list column is read-only like `Setting.key`, the list writer is omitted.
   - For an optional text that must be unique, follow `CODE` in `src/models/widget/fields.rs`: chain `.unique(..)` on the `TextField`, add it with `Field::unique_text` and bind the same constant to the list writer where the column is editable. An empty value is stored as NULL, which any number of records may share.
   - For text saved in upper case, follow `country::ISO_CODE`. Declare `.uppercase()` once, register it with `.add(Field::transformed_text(..))` and bind the same definition to the authorized writer. Form middleware and inline parsing transform before the uniqueness check.
   - For `DecimalField`, follow `CountryInput.vat`: decode into `Option<Value>`, so that text that is not a number reaches the shared rules and their message, then read the number in `prepare` with `submitted_decimal`. An optional one sets `required: false`, decodes into `Sometimes<Option<Value>>` and is read with `submitted_optional_decimal`; its column sorts with `nulls_lowest_decimal`.
   - For a relation of one record, chain `.exists(Model::id, message)` on its declaration: `FieldSpec` refuses a chosen record that is not stored, so `input.rs` adds no rule for it. For a required one, follow `country_id` in `src/models/state/fields.rs`: decode into `Option<T>`, declare it with `Field::required_relation` and read the ID with `submitted_relation` in `prepare`.
   - For a required date, a `NOT NULL` column, declare `Field::required_date(key, message)`. Decode into `Option<String>`, so that a missing or blank date reaches the rule and its message, and read the date with `submitted_date` in `prepare`. The model column is a plain `Date`, ordered with `direction.of(..)`; show it with `date_text(Some(..))` in the form and `calendar_date(Some(..))` in the list.
   - For a relation whose options depend on the record or the Admin User, follow `role` in `src/models/admin_user/fields.rs`. Declare the key once with `Field::relation` and, where access differs, chain `readable_by` and `writable_by` on that field. `fields` loads the options only when `can_read` allows and passes the Field Kind to `form_fields_with`, with no options otherwise. The shared page omits an unreadable key from `fields` and `values` through `omit_unreadable`, also after a refused save. Before validation the form request drops every declared key the Admin User may not write, so the input must keep the stored value of an omitted key (`Sometimes`). Where omission alone would change stored data, as `role` decoded into a `Vec`, also check `can_write` in the save. Never rely on the layout.
   - For a scalar form like Country or Role, declare fields in display order in the model's `fields.rs` and return them from `AdminSection::field_spec`. Use `form_fields()` for rendering, `rules(rules, current_id)` for validation and `checkbox_default` for creation. Labels default to `field.<camelCaseKey>`. Chain `.label(...)` on a field to override its translation key. Declare the position with `Field::sort()`: its input is 80px wide like the one of the list's `SORT` column. `.class("...")` adds CSS classes to the control itself, `.width("...")` sets the grid width of its cell. Role uses `.row([Field::required_text(...).span(6), ...])` for the names and `.add(Field::integer("level", LEVEL))` outside the row. Each cell includes its label, hint and errors. The default span is 12, as it is on mobile. Uploads use `.add(Field::upload("image_media_id", UploadField::image))` and still need record-specific population.
   - For a form with relations, uploads or crops, follow Example: declare every field in display order in `src/models/example/fields.rs`, with `Field::relation`, `Field::upload` and `Field::image_crop`. In `fields`, build only their Field Kinds for the record and the actor and pass them to `form_fields_with([(key, kind), ...])`, which keeps the declared order, label and requiredness. A populated key that is missing, undeclared or of a fixed kind panics. `Field::date`, `Field::time`, `Field::link`, `Field::colour` and `Field::slug` own their rules, and `Field::required_relation(key, message)` refuses a missing relation: keep no `#[validate]` on the input for a field whose rules the spec owns, so each rule is declared once. A value that cannot be decoded stops the spec rules from running, and the form shows only part of the errors: a required text therefore decodes into `Option<String>`, as `ExampleInput.title`. `Field::control(key, || FieldKind::X)` draws a fixed Field Kind with no rules, such as a value never saved: there `.required()` only draws the asterisk, and the input declares any rule the field needs, as `AdminUserInput` does for `password`. `.kind(...)` redraws a field keeping its rules (Example's copyable title), and `.tip`, `.width` and `.saved_record_only` set the layout.
   - New sections use `.row([...])` with `span` for shared rows and `.add(Field::x(..))` for single fields.
   - On a website with several locales, the form draws all the translated fields together in the locale panels, where the first of them is declared. Declare them next to each other, or the page order differs from the declared one.
   - Article and Example declare `.group(Fields::seo)`. Both get the group in declaration order from `form_fields_with`. Use the same spec for primary input rules. Secondary Locale rules stay in the translated text block.
   - Example declares `.add(Field::date_range(DateRange::new()))` and `.add(Field::coordinates(Coordinates::new()))`. Each control owns two input keys. Use `date_range!("stay")` or `coordinates!("departure")` for prefixes, or override keys individually with `start_key`, `end_key`, `lat_key` and `lng_key`. Match the typed input and record bindings to those keys. In Example omitting both or clearing both clears a saved range. A missing partner fails validation.
3. Implement `From<&Model>` for the input in `input.rs`. It is what Edit shows.
   - Error messages: our own are Label keys, added to the English and Italian admin catalogs. The framework uses `lang/<code>.json` for the [Admin Locale](../installation.md#adding-an-admin-locale). Add each input key to `lang/it.json` in words (`menu_title` is `menu title`; a field of `text_fields` also declares it as `#[validate(label = "menu title")]`, so every Secondary Locale panel uses the same name) with the wording of its Italian form Label. When another section already uses the key with a different Label, give the input field its own English name with `#[validate(label = "social link")]`, as `SocialInput.link`, and translate that. `tests/admin/validation_messages.rs` reports a missing one.
4. In `form.rs`, implement `AdminForm` for `fields` and [`AdminFormProcessor`](#save-through-the-shared-process) for the save, as Country and State do. Its `insert` and `change` use `create!` and `update!`, which keep the columns checked by the compiler. Only a save that also changes the session of the Admin User who saves supplies `update_from_request`, as `src/models/admin_user/form.rs` does.
5. Use `translated_fields!` in the model for translated text. The macro takes some names from the scope of `mod.rs`: import `Rule` and `Validate` from `laravel::validation`, and `BelongsTo` from `laravel::model`, with `Changes` and `Draft` when it declares `rich_text`, as `src/models/hp_slider/mod.rs` does. Declare `slug_and_seo` only when the section uses a slug or SEO texts, and `rich_text` only for the fields to sanitize: each works without the other. To fill a text the user leaves blank, add `generated_when_blank: { permalink: Product::full_slug }` after `slug_and_seo`: any field of `text_fields` can name an `async fn(&Record, locale, slug) -> laravel::Result<Option<String>>`, which runs in the save of each locale written, only while the field is blank. Pass the generated `TRANSLATED_ATTRIBUTES` to `FieldSpec::translated`. The form derives `perLocale` for every matching key. A required field needs a value only in the Primary Locale unless the declaration uses `required_in_each_locale()`, as Tag and Example do. For another optional translated string, add its identifier to `text_fields`, its primary input as `Sometimes<Option<String>>` with `serialize_optional`, and its form control locally. The form middleware drops translated keys the Admin User may not write from every panel. Their values stay unless the whole Secondary Locale translation is removed by clearing the title and all other writable content (#272). Each Secondary Locale has its own panel, posted as `secondary.<locale>.<field>`: loop over `WebsiteLocales::secondary()` and never name a language in the code. Test the panels, including omission and clearing. Keep uploads separate.
   For translations or relations, mark the Secondary Locale input `#[serde(skip_serializing)]`, return those values from `extra_values`, and save them in the same transaction as the record.
6. Test create, reopen, edit, a refused submission, and an optional field both omitted and cleared. With dependent writes, make one fail and check that nothing was saved.

The handlers in `sections.rs` need no change.

### Save through the shared process

`AdminFormProcessor` (`src/admin_form/processor.rs`) is the save every form shares, with typed steps. The section supplies:

| Step | What it does | Where it runs |
| --- | --- | --- |
| `prepare` | Checks and transforms the validated input into `type Prepared`, a struct that derives `Fill` for the model | Once, before the transaction |
| `TEXTS` | `Some(FormTexts::FORM)` on a translated section, which does not compile without it. The texts are validated before `prepare`, and saved after the record | Read once, before `prepare`; written in the transaction |
| `media_claims` | The media to claim, by default what the input submits for each column of `ATTACHED_MEDIA` | Read before `prepare`; claimed in the transaction, before the record |
| `insert`, `change` | `create!(Model { ..values })` and `update!(self { ..values })`: the columns are named once, in the struct | In the transaction |
| `write_dependents` | Relations of the saved record. Left out when there are none | In the same transaction, after the record and its texts |

`prepare` names each key once and takes the rule from the section's `FieldSpec` (`src/field_spec/submitted.rs`):

| Declared as | Read with | Result |
| --- | --- | --- |
| `required_text`, `transformed_text` | `submitted_text` | The text with its transformation, refused with its message when missing |
| `decimal` | `submitted_decimal` | The number, refused with its message when missing or not a number |
| `decimal` with `required: false`, input `Sometimes<Option<Value>>` | `submitted_optional_decimal` | The number, nothing when cleared, the stored one when omitted |
| `required_date` | `submitted_date` | The date, refused with its message when missing |
| `required_relation` | `submitted_relation` | The related id, refused with its message when missing |
| `checkbox` with `writable_by`, input `Sometimes<bool>` | `submitted_checkbox` | The stored flag, or the declared default on a new record, when the actor may not write it or leaves it out |

A checkbox everyone writes stays a plain `bool` on the input, which refuses a missing one: pass it as it is. A required text, decimal, date or relation cannot be protected with `writable_by` yet: its rules still ask a value of an Admin User whose key was dropped.

`create_record` and `update_record` run them in one transaction. An operation that takes a lock or retries overrides those two, calls `prepare_save` first, opens its own transaction and calls `write_new` or `write_changes` inside, loading the record it changes in each attempt: calling the default `create_record` or `update_record` there would nest a transaction. `prepare_save_with` takes a `Prepared` made without an Admin User, as `src/models/article/form.rs` does. Effects outside the database go in `prepare` or after the commit.

`src/models/social/form.rs` adds an image, `src/models/metric/form.rs` translations, `src/models/faq/form.rs` both, `src/models/country/form.rs` is the simple path and `tests/admin/form_processor.rs` shows dependent writes and retries. Relations are synced in `write_dependents`: the section keeps in `Prepared` which ids the save writes and, where an omitted selection differs from an empty one, an `Option`. `src/models/admin_user/form.rs` takes the lock, then checks the actor, with the roles they hold by then, and the target before writing, `src/models/example/form.rs` locks and validates its Articles in a retried transaction, and `src/models/article/form.rs` checks parent and template under the same lock. Every section with a form saves this way: only Admin User, Example and Article open their own transaction.

## Decided behaviour

These hold for every Admin Section that has the behaviour, unless its issue says otherwise. Change one only when an issue or the maintainer decides it.

### Lists

- **Locale**: the list, its title filter and its inline title edit use the Primary Locale, whatever the Admin Locale ([#171](https://github.com/marcoax/eraCmsRust/issues/171)).
- **Sort parameters**: at most three distinct sort columns. An unknown column is ignored, and a missing or unknown direction is ascending ([#234](https://github.com/marcoax/eraCmsRust/issues/234)).
- **Missing values**: they sort below every other value, first ascending and last descending.
- **Inline edits**: only the declared editable columns are written, with the rules of the form and the column's role checks ([#146](https://github.com/marcoax/eraCmsRust/issues/146)). An inline edit cannot empty the position.
- **Single delete**: leads back to the previous page.
- **Bulk delete**: one request, one transaction per record. A record that cannot be deleted counts as not deleted while the others stay deleted, and the notice gives both counts. A selection holding every active superuser is partly deleted: the last one always stays (#234).
- **Failed requests**: an HTTP or network error shows an alert inside the list, with the rows kept. After a failed delete or inline edit the alert has a "Refresh list" action and the edited cell returns to its value. The action and the refresh are one Inertia visit, so the alert claims neither outcome (#234).
- **Page size on mobile**: always behind the Filters button. **Empty list**: `page` stays in the URL. **Record label**: blank when the title is blank ([#313](https://github.com/marcoax/eraCmsRust/issues/313)).

### Forms and saves

- **Slug**: unique per locale. One typed by hand is refused when taken or malformed; a generated one takes the first free suffix.
- **`is_active`**: a direct save must send it.
- **Secondary panel**: a blank one removes the translation; one with other text needs its title when the section has one.
- **Notice**: an update shows one, as a create does.
- **Media**: preserve [ADR 0001](../adr/0001-one-media-record-for-every-upload.md). A second record cannot take media already in use ([#236](https://github.com/marcoax/eraCmsRust/issues/236)).
- **Media files**: replacing or deleting a record's attached media removes no file. Gallery Media is the exception: deleting one, or the record that holds it, deletes its file once the transaction commits ([#375](https://github.com/marcoax/eraCmsRust/issues/375)).
- **APIs**: no JSON create, update, edit or duplicate of a record, and no read-only token API.
- **Cache**: there is no website cache. Whoever introduces one must invalidate it on both form saves and inline edits (#234).

## Evidence for review

When a change affects responsibilities, request flows, architectural decisions or migration status, update the corresponding sections and diagrams in the [Admin architecture map](../architecture/admin.html). Keep proposals separate from verified behaviour and identify the revision covered by any test results.

Use the existing HTTP feature suites for admin sections, forms, lists and the affected models. Take login, authenticated requests and list rows from `tests/common/mod.rs`: a helper stays in its own file only when it differs on purpose. Assert visible values, errors, redirects and reloaded records, including unchanged siblings on failure. Verify authorization through direct requests. Include the second-use diff and explain any new shared capability. Passing tests alone cannot establish that the second use stays local.
