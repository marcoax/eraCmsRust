---
name: eracms-rust-migrate-model
description: Migrate one existing eraCmsRust Admin Section under issue #262 (Model layout, Field constructors, old form rows), planning first and editing after approval. New sections use eracms-rust-admin-module.
---

# Migrate one existing Admin Section

Invoke as `/eracms-rust-migrate-model Country` (Codex: `$eracms-rust-migrate-model Country`). Resolve the name against `SECTIONS` in `src/config/admin_list.rs`; ask for one target when it matches several. Asked only for a prompt, return a model-specific prompt carrying the current scope and the approval checkpoint, then stop.

The goal is **the box**: the section's line in the "Adoption by section" checklist of [#262](https://github.com/marcoax/eraCmsRust/issues/262), tickable when the section has its [Model layout](../../../docs/agents/model-layout.md), its form declared only with `.add(Field::…)` (no `add_*`, no `start_row`/`in_row`/`stop_row`), and its media ids on the shared path of #236 where it has media. One PR per model takes the section as far toward the box as its dependencies allow. Filters stay in #287.

## 1. Establish what remains, read-only

Read [Model layout](../../../docs/agents/model-layout.md), [Extending Admin Sections](../../../docs/agents/admin-sections.md), the [adoption matrix](../../../docs/architecture/admin.html#adozione) and `CODING_STANDARDS.md`. Read #262, its comments and the model's open and merged PRs, then compare them with `main`, the current branch and the working tree, keeping branch-only work apart from merged work.

Inspect `src/models/<model>/`, its registry entry, callers and tests, and record each of these with its file:

- every row of the Model layout table that the model does not yet satisfy, including a missing `field_spec()` (the form then builds `FormField`s by hand and the input declares its own rules);
- every `add_*` call and old row;
- media ownership;
- every shared item whose last caller is this model.

Done when each box condition is marked met or open with its evidence. If all are met, show the evidence and stop; if an open PR covers the work, name it and any gap left.

## 2. Plan

Trace the form, inline and direct writes against eraCms PHP following [PHP parity](../../../docs/agents/php-parity.md): rendering, authorization, normalization, validation, persistence and side effects. List-only sections skip the form. Use `codebase-design` to name what callers must know and which rule each typed binding reuses.

Present the plan: status per box condition, changes by file with their reason, exceptions, the **second use** (the files outside `src/models/<model>/` the change touches, each with why), shared items to remove, and the tests that will prove it. Keep adoption work apart from optional improvements and behaviour changes.

**Wait for approval of the plan before editing, branching or publishing.** A request for analysis or a prompt ends here.

## 3. Implement

Work on a dedicated branch from updated `main` unless told otherwise. Follow "Moving a model to this layout" in Model layout; it holds the per-file rules, including the cases a model brings with it (creating `field_spec()`, a rule the spec cannot express, checkbox defaults, factory re-exports).

When the form or the input starts reading `field_spec()`, prove it **identical**: compare every `FormField` (key, label, kind, `required`, width, row, tip) and every rule with its message against the code it replaces. Remove a shared item only when the plan named it and a search shows no caller left, the React renderer included for old rows.

Cover with tests the create, reopen, update, rejected writes, omitted versus cleared values, inline authorization and unchanged siblings that the section supports. When rows change, compare the rendered form with PHP using `running-the-app`. Run the checks of `.vite-hooks/pre-commit` and the full `cargo test`.

Done when the tests and checks pass on a named revision and every planned change is either made or reported as skipped with its reason.

## 4. Record and hand off

Update the model's row in the [adoption matrix](../../../docs/architecture/admin.html#adozione) and add its "Secondo uso di <Model>" paragraph: the files outside the model, the shared change if any, the exceptions. The matrix is the one record of which sections are done; other docs point to it.

Report the tested revision, the diff, the second use, exceptions and what keeps the box open. Commit, push and open the PR only when authorized, with the evidence and `Refs #262`. Tick the box only after the merge and with authorization; leave #262 open.
