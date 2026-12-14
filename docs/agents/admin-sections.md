# Extending Admin Sections

This decision applies to new work immediately. The migration is incremental. Existing implementations in Article, Example, Domain, Setting and Role demonstrate current behaviour. Copying their per-model plumbing would reproduce the problem.

## Before planning, teaching, implementing or reviewing

1. Read [PHP parity](php-parity.md), the [glossary](../../GLOSSARY.md) and the relevant [ADRs](../adr/). Trace the PHP operation from section configuration and field spec through rendering, authorization, validation and the database write. For a changed field, follow both the form and the list.
2. Identify the shared behaviour, the declaration that enables it and any genuine exception. Check a second section with the same capability. State which files the next use would touch.
3. If an ordinary field would require another section to change, a named branch in a shared handler or a second validation rule, address the missing shared capability first. For a scoped task, report the gap and link the relevant phase before expanding scope. Keep existing teaching tickets in teach mode.

## Who owns each decision?

| Decision | Owner |
| --- | --- |
| Which sections exist and which operations they support | Explicit section registry and typed section declaration. Menu visibility affects presentation only. |
| Standard URLs, binding, authorization flow, redirects and notices | Shared admin infrastructure. Action permissions still apply to direct requests. |
| Field identity, conversion, requiredness, constraints and label | One reusable field definition or typed rule per decision. Create, edit and inline writes supply operation and record context. |
| Layout, column visibility, inline permission, defaults and domain exceptions | Section declaration and model. Showing a field on a form never grants inline access. |
| Preparing values, processing submitted fields, saving records and applicable side effects | Shared form flow with typed model bindings. Keep exceptional behaviour explicit. |
| Updating one cell | Shared inline flow, using the same conversion and rules for that field. Only update the authorized target. |

A new Field Kind or Column Kind can extend shared infrastructure once. Its second use should need only local declarations, typed bindings where necessary, translations and tests. A new Field Kind also belongs in Example. Keep compiler-checked model access. Never turn a client-supplied key into unrestricted attribute assignment.

## PHP reference paths

Paths below are relative to the PHP checkout described in [PHP parity](php-parity.md).

- Open create and edit through `app/eraCms/Admin/Controllers/AdminPagesController.php` and follow `AdminSectionViewModel::edit` and the model's `getFieldSpec()`.
- Follow store and update through `Admin/Requests/AdminFormRequest.php` and `Admin/AdminFormFieldsProcessor.php` under `app/eraCms/`. Inspect the processors for conversion, slugs, authorship, media, relations, translations and cache invalidation when applicable.
- Follow inline edits through `Admin/Requests/AdminListFieldRequest.php` and `Admin/Controllers/AjaxController.php` under the same root. Both requests use `BuildsFieldSpecRules`. PHP accepts a broader set of writable fields. Preserve the stricter editable-column and role checks in [#146](https://github.com/marcoax/eraCmsRust/issues/146).
- Preserve [ADR 0001](../adr/0001-one-media-record-for-every-upload.md) for media. Inspect PHP to understand responsibilities without copying its dynamic persistence mechanism.

## Migration order and exit criteria

Track delivery in [specification #149](https://github.com/marcoax/eraCmsRust/issues/149).

1. **Capture behaviour ([#150](https://github.com/marcoax/eraCmsRust/issues/150)).** Extend existing HTTP coverage where missing. Record the current URLs, edit values, validation errors, redirects and persisted changes for a simple record, a translated record and a record with media. Keep each following phase independently verifiable.
2. **Register routes once.** Follow [#140](https://github.com/marcoax/eraCmsRust/issues/140) and include its routing ADR with that work. A section with or without a form needs no route-file edit. Check disabled actions, shared suggestions and hidden menu entries. This teach session can start alongside #150.
3. **Share field rules ([#151](https://github.com/marcoax/eraCmsRust/issues/151)).** After #150, work with the maintainer. Start with Setting and Role. Prove required, nullable, numeric and unique rules, including keeping the current Role name. Use Domain Value to prove that identical keys can have different constraints. Separate omitted, cleared and invalid values. Form and inline paths must consume the same rule before retiring duplicates.
4. **Centralize opening and saving forms.** Use the shared create/edit page to derive defaults and persisted values from declared fields. Route store and update through common processing. After #151, establish this flow with the maintainer on Setting and Role in [#152](https://github.com/marcoax/eraCmsRust/issues/152). Then migrate Domain, Article and Example in [#153](https://github.com/marcoax/eraCmsRust/issues/153). Preserve omitted fields, translated titles, media references and model-specific defaults. Keep dependent database writes atomic and run applicable cache invalidation after success. Verify that a failed write leaves no partial record or translations.
5. **Centralize inline writes.** After #151, work with the maintainer on [#146](https://github.com/marcoax/eraCmsRust/issues/146). This can run in parallel with #152. Preserve the existing client payload unless the ticket's ADR explicitly changes it. Resolve exactly one eligible column, validate only that value and persist only the intended change. Reject ambiguous, unknown, read-only and inaccessible fields without mutation. Retire global column variants and unrelated model rejection branches.
6. **Prove extension cost.** After #153 and #146, use [#154](https://github.com/marcoax/eraCmsRust/issues/154) to add an editable `iso_code` to an isolated Country prototype. Compare the incremental change separately from the initial setup. Keep production Country work in [#143](https://github.com/marcoax/eraCmsRust/issues/143). Inspect the diff for changes to shared handlers, routes, unrelated models and duplicated rules. Review repeated cell projection, selection, filter and empty page implementations against a second use. Keep domain differences explicit. Update the worked example before using it as a teaching template.
7. **Deliver the Rust module skill.** After #154 and #140, follow [#155](https://github.com/marcoax/eraCmsRust/issues/155) to create `eracms-rust-admin-module` using the workflow below.

## Planned workflow for a new Admin Section

Read the PHP skill at `../eraCmsPhp/.agents/skills/eracms-admin-module/SKILL.md` from the repository root. It covers making an entity manageable in the admin. Existing sections gaining a field follow the extension rules above.

1. Read this guide and inspect existing schema and models. Resolve missing fields, types, relations, translated fields and authorized roles. Never infer access from a sibling section.
2. Preview the menu, actions, defaults, columns, fields, affected files and verification plan without writing. Flag unsupported capabilities and wait for approval of the plan.
3. Use verified Rust tooling. Add only missing migrations, model and factory, section declarations, typed bindings, Italian and English labels and feature tests. The PHP planner and Artisan generator belong to PHP. A Rust generator requires a separate decision.
4. Verify discovery via the project skill directory and its Claude symlink. Exercise both a new entity and an existing model gaining its first section. Check the preview leaves the tree unchanged, existing schema is preserved and the resulting diff meets the extension criteria.

## Evidence for review

Use the existing HTTP feature suites for admin sections, forms, lists and the affected models. Assert visible values, errors, redirects and reloaded records, including unchanged siblings on failure. Verify authorization through direct requests. Include the extension diff and explain any new shared capability or deliberate PHP departure. Passing tests alone cannot establish that the next use stays local.
