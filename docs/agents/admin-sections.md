# Extending Admin Sections

The [capability matrix](../architecture/admin.html#matrice) lists what every registered section declares and its exceptions; take structure from the ownership table below. The completed work is recorded in specifications [#149](https://github.com/marcoax/eraCmsRust/issues/149) and [#319](https://github.com/marcoax/eraCmsRust/issues/319).

## Read the part the change touches

| The change touches | Read |
| --- | --- |
| A new section, its registration, access, actions, defaults or initial records | [Registering an Admin Section](admin-sections-new.md) |
| A list: query, columns, filters, sorting, inline edits, deletion | [Admin Section lists](admin-sections-lists.md) |
| A form or a save: fields, input, media, translations, relations | [Admin Section forms and saves](admin-sections-forms.md) |

A new section needs all three. The lists and forms parts each end with the *Decided behaviour* of every section.

## Before planning, teaching, implementing or reviewing

Start with the part of the [Admin architecture map](../architecture/admin.html) the change touches. If `docs/architecture-reviews/` exists locally, read the reviews relevant to the issue or capability. Check their findings against the current code, ADRs and issue decisions before relying on them.

The map is about 75 KB of HTML. Print one part as text, by its id:

```sh
awk -v id=matrice '/<(section|h3)[^>]* id="/{p=index($0,"id=\""id"\"")} p' docs/architecture/admin.html | sed 's/<[^>]*>//g' | grep '[^[:space:]]'
```

| Question | id |
| --- | --- |
| Request flow, registry and shared owners | `architettura` |
| Inline edits, form flow | `inline`, `form` |
| What each section declares | `matrice` |
| Decisions taken, intended differences, open decisions | `decisioni`, `differenze`, `aperte` |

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
| Form in a modal | `actions.forms` in `src/config/admin_list.rs` declares how the list opens Create, Edit and Copy: as a page (the default) or in a modal. The routes, handlers and save are those of the page (`src/http/handlers/admin/sections.rs`): a request for JSON gets `ModalForm` (`src/admin_form/mod.rs`) when it opens the form and the notice when it saves, while a direct visit gets the page. `resources/js/components/admin/form/ModalForm.tsx` draws it over the page, saves it and shows its errors; the caller refreshes its own page in `onSaved`. `List.tsx` uses it, `gallery_media_forms.rs` with `GalleryTab.tsx` for a Gallery Media, and `AdminUserMenu.tsx` for the Profile, which follows `forms.edit` of `ADMIN_USERS` and reloads only the props that show the record. |
| Values a Copy starts from | `src/admin_form/copy.rs`: the values of the source that the new record form shows and the Admin User may write, never a media. `ListSection::can_copy` decides for the list and the direct request. The model only declares `NOT_COPIED` and `COPIED_RELATIONS`. |
| Updating one cell | Shared inline flow, using the same conversion and rules for that field. Only update the authorized target. |

Keep compiler-checked model access. Never turn a client-supplied key into unrestricted attribute assignment.

## The second use stays local

A new Field Kind or Column Kind extends shared infrastructure once. Its second use touches only local declarations, typed bindings where necessary, translations and tests. A second use that needs an edit to another section, a named branch in a shared handler or a second definition of a field rule is the signal of a missing shared capability.

What a second use declares, all in the model's own files:

| Capability | Declaration | Example |
| --- | --- | --- |
| Translated title, lookup, search and list | `TRANSLATION = Some(Translated::RECORD)` in `list.rs`, with no `title` or `list_query` | `src/models/faq/list.rs` |
| Thumbnail column | `type Page = Thumbnails` and `thumbnails.cell(self)`; `THUMBNAIL` when `ATTACHED_MEDIA` has several columns | `src/models/faq/list.rs`, `src/models/news/list.rs` |
| Download of the list | `EXPORT_COLUMNS` in `impl AdminList` and `export: ActionAvailability::Enabled` in `src/config/admin_list.rs`. The shared owner is `src/admin_list/export/`, where a new file format is a module, its entry in `EXPORT_FORMATS` and its label | `src/models/news/list.rs` |
| Forms in a modal | `actions: Actions { forms: FormViews::MODALS, ..Actions::DEFAULT }` in `src/config/admin_list.rs`, or a `FormViews` with the view of each action | `DOMAINS`, `SETTINGS`, `ADMIN_USERS` (no Copy) |
| Copy | `copy: ActionAvailability::Enabled` with a `forms.copy` view. In `impl AdminForm`, `NOT_COPIED` lists the fields to leave as on a new record, such as a unique key, and `COPIED_RELATIONS` the relations of several records to take along | `src/models/setting/form.rs` |
| Create and update | `impl AdminFormProcessor` in `form.rs` | `src/models/country/form.rs` |
| Submitted values | `field_spec().submitted_*` in `prepare` | `src/models/state/form.rs` |
| Attached Media | `ATTACHED_MEDIA`, `media_uploads(record)` in `fields` | `src/models/social/form.rs` |
| Media tab | `actions: Actions { media_tab: MediaTab { images, documents, categories }, ..Actions::DEFAULT }` in `src/config/admin_list.rs`; nothing in the model or the edit page | `ARTICLES`, `NEWS`, `PROJECTS` |
| Translated text | `const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM)` in `impl AdminFormProcessor` | `src/models/metric/form.rs` |
| Tags | The `tags` relation and `taggable!(Model)` in `mod.rs`; `Tag::options()` in `fields`, `Self::tag_ids(record)` in `extra_values`, `Tag::existing_tags` in `rules`, `save_tags` in `write_dependents`; `tag_titles()` for the cell and `Tag::filter_options()` for a filter. The shared owner is `src/models/tag/taggable.rs` | `src/models/news/`, `src/models/project/` |
| Many-to-many relation | `sync` in `write_dependents` | `src/models/example/form.rs` |
| Own locks or retries | own transaction around `write_new` and `write_changes` | `src/models/example/form.rs` |

Update the matrix row when a section gains a capability or an exception.

## Registration and access

[ADR 0002](../adr/0002-admin-section-routing.md) records the decision for [#140](https://github.com/marcoax/eraCmsRust/issues/140). The router registers every entry of `SECTIONS` at startup. The same registry supplies navigation, list actions and shared filter lookups.

## Evidence for review

When a change affects responsibilities, request flows or architectural decisions, update the corresponding sections and diagrams in the [Admin architecture map](../architecture/admin.html). Keep proposals separate from verified behaviour. The map holds no status or history: that stays in the issues.

Use the existing HTTP feature suites for admin sections, forms, lists and the affected models. Take login, authenticated requests and list rows from `tests/common/mod.rs`: a helper stays in its own file only when it differs on purpose. Assert visible values, errors, redirects and reloaded records, including unchanged siblings on failure. Verify authorization through direct requests. Include the second-use diff and explain any new shared capability. Passing tests alone cannot establish that the second use stays local.
