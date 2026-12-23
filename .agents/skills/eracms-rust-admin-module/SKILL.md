---
name: eracms-rust-admin-module
description: Add a new Admin Section to eraCmsRust, for a new entity, an entity ported from eraCms PHP, or an existing model that has no section yet. Field changes to an existing section follow docs/agents/admin-sections.md instead.
---

# New Admin Section

Answer in the language of the request. [Extending Admin Sections](../../../docs/agents/admin-sections.md) is the **guide**: it owns the registration steps, action defaults, access rules, form flow and evidence. Read it in full first; this skill adds the order of work, the plan and the parity check.

`--maintainer-test` adds a manual test by the user at the end of step 5. It is off by default.

## The plan file

One Markdown file outside the checkout carries the work across compactions and sessions. Create it in step 1 and write each finding when it is settled, with its file and line; the steps below say what it holds. Give the user its path with the plan.

After a compaction, reopen the plan file, then only the sources that the current step needs.

**Starting from an approved plan**, when the request names a plan file marked approved: read it, compare its base commit with `HEAD` for the files it names, and go to step 4. Read the guide sections the file lists instead of the whole guide. A change that contradicts the plan returns to step 3; without one, the approval stands.

## 1. Find what exists

Search `SECTIONS` in `src/config/admin_list.rs`, `src/models/`, `database/migrations/`, `database/seeders/`, both `resources/js/i18n/*/admin.json` and, by glossary name, the PHP checkout (`docs/agents/php-parity.md` says where it is).

- The section is already registered: stop here, the guide covers the change.
- eraCms PHP has the entity: this is a **port**. Read [references/php-port.md](references/php-port.md) now; it applies from here to the handoff.
- The model or table exists in Rust: reuse it. Compare its columns with what the section needs and list only the differences.

Done when the schema, model, input, factory, list, form, registration, labels, seed records and tests are each marked *exists* (with path) or *missing*.

## 2. Settle the inputs

Take each answer from the request, then from PHP, then from the defaults below. Ask, one question at a time, only what stays open or contradictory:

- fields with database type, nullability, uniqueness and limits; relations;
- which fields are translated, and the Website Locales involved;
- **roles**: for an entity PHP does not have, always ask, even when one choice looks obvious.

| Input | Default |
| --- | --- |
| Actions | `Actions::DEFAULT`, with only the exceptions overridden |
| Menu | `SectionMenu::new` in `CMS_GROUP`, with `home: true` to show it on the dashboard |
| List | `id` descending, the page sizes the other sections share, `id_column!` and `updated_at_column!` as read-only columns; `is_active` and `created_at`, when listed, use their shared macros too |
| Inline edits | none: each writable column is an explicit choice |
| Timestamps | `created_at` and `updated_at` NOT NULL, as the guide's *Required timestamps* shows, also when PHP allows NULL: approved for every section |
| Booleans | non-nullable, with the default set in the database and shown by Create |

Then check every field, column, filter and action against what the code has: `FieldKind`, `ColumnKind`, `FilterKind`, `Actions`, and the field definitions in `src/admin_fields.rs`. Follow each one to a handler that serves any registered section: a kind can exist and still work for named sections only. Whatever fails this check is an **unsupported option**.

Check the opposite direction too: every column and input field of the section needs a function that uses it, from the request or from PHP. One that is there only because a shared macro, type or sibling section brings it is an **unused field**: leave it out. When the shared code cannot work without it, that is a missing shared capability, listed with the unsupported options, never a departure to approve. A slide, for example, has no page of its own, so it has no slug and no SEO texts.

Use the [field inventory](../../../docs/architecture/admin-fields.md) for the form rows of the plan. Distinguish the declared rule from options or values loaded for a record and an Admin User. Check each direct request independently of the React control. For uploads, check file acceptance and storage separately from saving the media ID, replacing it and deleting the record. Report the first unsupported step.

Done when every input has a value and a source (request, PHP file and line, or default), and every option is supported or listed as unsupported.

## 3. Show the plan

The plan is a preview: the working tree stays exactly as it was (`git status --short` before and after are equal). Show:

1. inputs and defaults, each with its source;
2. columns, filters, order, actions, roles and menu; form fields in order with kind, required and rules;
3. files to create and to change, placed as Model layout requires, marking what is reused. The second use stays local: a shared file outside the registry, `src/models/mod.rs`, labels, seeders, docs and section-count assertions signals a missing shared capability. For each capability, name the declaration from the guide's *The second use stays local* table;
4. initial records, Essential and Sample, as the guide classifies them;
5. unsupported options: each with the functions that depend on it and the open issue that covers it, or a draft issue. The maintainer chooses to wait or to go on without it. When the record cannot be saved without the field, waiting is the only choice;
6. the checks of step 5 that apply.

The plan file holds these six points and what a new session needs to build from them: the base commit, the guide sections to read, and for each capability the declaration to follow, with path and symbol. For a port it also holds the parity table.

Then wait for explicit approval, also when the request says to skip the plan. Record the approval, with its date and the user's answers, in the plan file. A changed plan is shown and approved again.

## 4. Build

Lay out the model as [Model layout](../../../docs/agents/model-layout.md) requires: it is mandatory, also over the generic skills' one-file rule. Create only what step 1 marked missing. Generate the migration with `make:migration`, the one generator the app has, and run `migrate` on the development database only once its schema is complete: a recorded migration is never applied again, so a stub that already ran stays a stub. When that happened, drop the table, delete its row from `migrations` and migrate again. Write the rest by hand from the closest example:

| Need | Follow |
| --- | --- |
| Base: text, decimal, unique, booleans, inline edits, filters | `src/models/country/` (columns in `list.rs`, input in `input.rs`, factory in `factory.rs`), `COUNTRIES` in `src/config/admin_list.rs`, `tests/countries.rs` |
| List only, no form | `src/models/newsletter/`, `NEWSLETTERS` in `src/config/admin_list.rs`, `tests/newsletters.rs` |
| Optional one-line text, unique key with its own messages | `src/models/setting/`, `SETTINGS` in `src/config/admin_list.rs`, `tests/admin_settings.rs` |
| Translated text (`TRANSLATION`, `translated_fields!`), sort | `src/models/domain/`; `src/models/tag/` when the Secondary title is required; `src/models/hp_slider/` for rich text without slug and SEO |
| One image in the form | `src/models/social/`; `src/models/faq/` with translated text and a thumbnail column |
| Two media, translated text, many-to-many relation | `src/models/news/`; build the upload controls with `media_uploads`, as `src/models/faq/` does, not column by column as News does |
| Tree, crop, own locks | `src/models/article/`, `src/models/example/`: exceptions, only when the plan needs them |

Use `database-and-models`, `validation-and-input` and `testing-laravel-rust-apps` for framework APIs. Each rule has one definition, used by the form and the inline writer. Every label and validation message key goes in both the Italian and the English `admin.json`.

Registering the section changes the navigation that `tests/admin_lists.rs` and `tests/admin_roles.rs` assert (`sections`, `sectionCounts`, the submenus): update them in the same change.

When a shared capability turns out to be missing here, stop and return to the plan with it. Extending shared code or working around it locally is a separate ticket, opened only when authorized.

Done when every item of the approved plan exists in the diff and the diff holds nothing else.

## 5. Verify

A list-only section skips the create, store, edit and update checks; a disabled action is checked as refused.

- **Roles**: anonymous, an allowed role and a refused role, on the list, create, store, edit, update, inline edit, and both deletions.
- **Values**: create, reopen, edit, refused submission with the record unchanged, optional field omitted and cleared, inline edit of each writable column leaving the others unchanged.
- **Routes**: `route:list` shows the standard routes, and `src/routes/admin.rs` is unchanged.
- **Schema**: one `create("<table>"` across `database/migrations/`, and the migrations run on an empty database.
- **Unused fields**: read the migration, the `translated_fields!` declaration and the input field by field, and name the list column, form field, filter, relation or save effect that uses each. Remove whatever has none.
- **Labels**: every `section.`, `column.`, `field.` and `list.` key the section uses is in both catalogs.
- **Browser review**, required for every section: with `running-the-app`, on a disposable database, drive the running app in the browser as the allowed role. Open the section from its menu, then the list, each sort, each inline edit, create, reopen, edit, a refused submission, single and bulk delete; open it as a refused role too. For a list-only section, the form routes answer 404. Record each action with what the page showed.
  - Start the server with `APP_URL=http://127.0.0.1:8010` and open that address in place of `localhost:8010`: cookies ignore the port, so on `localhost` the maintainer's app on port 8000 and this one overwrite each other's session.
  - Check the order of nullable columns on a disposable PostgreSQL database: `createdb -h 127.0.0.1 -U postgres eracms_review`, then `DATABASE_URL=postgres://postgres@127.0.0.1/eracms_review` on every command, and `dropdb -h 127.0.0.1 -U postgres eracms_review` at the end. Without the host and user the commands fail.
- **Duplication**: take every function, rule, query expression and React block the diff adds, and search the other sections for the same behaviour, `src/models/*/`, `src/config/admin_list.rs` and `resources/js/` included. Code that differs only in names, columns or labels is one shared behaviour written twice. List each case with the path of every copy, the shared owner it belongs to (the guide's ownership table) and the open issue that covers it, or a draft issue. Ask the user whether to unify it now or in that issue. An empty result is reported too, with what was searched.
- The checks of `.vite-hooks/pre-commit`, then the whole test suite. When the linker crashes or rustc reports an incremental compilation error, run the same command again with `CARGO_INCREMENTAL=0`.

Update the documents the guide and `docs/agents/php-parity.md` ask for, and add the section's row to the [capability matrix](../../../docs/architecture/admin.html#matrice). Done when every check has a result. For a port, run its separate review now.

**Maintainer test**, only with `--maintainer-test` or when the request asks for it in words. Leave the app running on the disposable database and ask the user to try the section: give the list and form URLs, a login of an allowed role and of a refused one, and the actions to try. Wait for the answer; a failure goes back to step 4. Stop the server afterwards.

## 6. Hand off

Status is `ready_for_review` when everything above passes, the browser review included; `needs_work` when a check fails or a port has an open row, `blocked` when a prerequisite is missing. A browser review, a port's separate review or a requested maintainer test that could not run makes the status `needs_work`, with that check reported as pending.

Report the browser review action by action, the files changed, what a second section with the same capabilities would touch, approved departures, unsupported options, duplications and test results. Say whether the new migration ran on the development database: until it does, the dashboard fails there. Put these lines in the PR description and in the issue update, with one `review` line per review and `unknown` for a value you cannot read:

```text
Implementation skill: eracms-rust-admin-module
Agent: implement | <harness> | <model ID> | effort <level>
Agent: review | <harness> | <model ID> | effort <level>
```

Commit, push, comment and open a PR or issue only when the caller authorized it. Without that, return the text to publish.
