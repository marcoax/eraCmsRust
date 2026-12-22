---
name: eracms-rust-migrate-model
description: "Migrate an existing eraCmsRust Admin Section to the Model layout under issue #262 (Field constructors, old form rows), or close its box after the merge. New sections use eracms-rust-admin-module."
---

# Migrate an existing Admin Section

Invoke as `/eracms-rust-migrate-model Country` (Codex: `$eracms-rust-migrate-model Country`). Resolve the name against `SECTIONS` in `src/config/admin_list.rs`; ask which one when it matches several. When the PR is already merged, go to step 5. Asked only for a prompt, return a model-specific prompt carrying the current scope and the approval checkpoint, then stop.

The goal is **the box**: the section's line in the "Adoption by section" checklist of [#262](https://github.com/marcoax/eraCmsRust/issues/262), tickable when the section has its [Model layout](../../../docs/agents/model-layout.md), its form declared only with `.add(Field::…)` (no `add_*`, no `start_row`/`in_row`/`stop_row`), and its media ids on the shared path of #236 where it has media. Each PR takes its section as far toward the box as its dependencies allow. One PR per model, unless the approved plan groups several small ones: then one branch, one commit per model and one final full check. Filters stay in #287.

## 1. Establish what remains, read-only

Read these, and widen only when one leaves a question open:

- [Model layout](../../../docs/agents/model-layout.md), and in [Extending Admin Sections](../../../docs/agents/admin-sections.md) everything up to "Registration and access", "Opting a section into the form flow" and "Departures from PHP";
- the adoption matrix: `grep -n 'id="adozione"' docs/architecture/admin.html`, then from that line to the end of its section;
- the box: `gh issue view 262 --json body -q .body`, then its comments and the model's open and merged PRs;
- the rules and the model's row in [PHP parity](../../../docs/agents/php-parity.md);
- one migrated sibling as the pattern: Domain for a translated form, State for a relation, Social for a rule the spec cannot express, Widget for `.row([…])` and read-only fields, Newsletter for a list only.

Compare what they say with `main`, the current branch and the working tree, keeping branch-only work apart from merged work.

Inspect `src/models/<model>/`, its registry entry, callers and tests, and record each of these with its file:

- every row of the Model layout table that the model does not yet satisfy, including a missing `field_spec()` (the form then builds `FormField`s by hand and the input declares its own rules), and code that was already misplaced, such as a `pub(super)` method in `form.rs` that `list.rs` calls too, which belongs in `mod.rs`;
- every `add_*` call and old row;
- media ownership;
- every shared item whose last caller is this model.

Done when each box condition is marked met or open with its evidence. If all are met, show the evidence and stop; if an open PR covers the work, name it and any gap left.

## 2. Plan

Trace the form, inline and direct writes against eraCms PHP: rendering, authorization, normalization, validation, persistence and side effects. List-only sections skip the form. List every PHP rule the Rust form lacks; PHP settles what it should do. A difference no issue or maintainer decision covers goes in the plan as a question.

Present the plan: status per box condition, changes by file with their reason, exceptions, the **second use** (the files outside `src/models/<model>/` the change touches, each with why), shared items to remove, the tests that will prove it, and the PR grouping when there are several models. Keep adoption work apart from optional improvements and behaviour changes.

**Wait for approval of the plan before editing, branching or publishing.** A request for analysis or a prompt ends here.

## 3. Implement

Work on a dedicated branch from updated `main` unless told otherwise. When `git status` shows changes that are not yours, work in a new `git worktree`, so the tests cover only this change: copy `.env` across without printing it and symlink `node_modules`.

**Pin the baseline first.** Before touching `src/`, write the test that asserts the form's whole `fields` JSON, on create and edit, and the messages of its rejected writes; `the_tag_form_draws_the_php_field_spec_and_keeps_its_slug_rule` in `tests/tags.rs` is the pattern. It must be green on the unmodified code. A list-only section pins its columns and cells instead.

Then follow "Moving a model to this layout" in Model layout; it holds the per-file rules, including the cases a model brings with it (creating `field_spec()`, a rule the spec cannot express, checkbox defaults, factory re-exports).

The baseline stays green, unedited, through the migration: that is the proof that every field and rule is **identical**. Edit an expectation only for what the plan named, and report it: a behaviour change, or the row and width keys when an old row becomes `.row([…])`. Remove a shared item only when the plan named it and a search shows no caller left, the React renderer included for old rows.

Cover with tests the create, reopen, update, rejected writes, omitted versus cleared values, inline authorization and unchanged siblings that the section supports. When rows change, compare the form rendered through `running-the-app` with PHP: side by side when the maintainer has given a PHP login, otherwise against the PHP source, saying so in the PR.

Use `cargo test --test <file>` while working. On the final tree run the checks of `.vite-hooks/pre-commit`, then the full suite once, reading counts and failures from its log: `cargo test --no-fail-fast > /tmp/<model>-test.log 2>&1`. CI skips `cargo test` on pull requests, so this run is the only Rust test evidence: put its counts and revision in the PR.

Done when the baseline, the full suite and the checks pass on a named revision and every planned change is either made or reported as skipped with its reason.

## 4. Record and hand off

Update the records:

- **Adoption matrix:** the model's row in the [matrix](../../../docs/architecture/admin.html#adozione) and its "Secondo uso di <Model>" paragraph: the files outside the model, the shared change if any, the exceptions. The matrix is the one record of which sections are done; other docs point to it.
- **File paths:** the model's row in the "Admin Section" table of the same map and in [PHP parity](../../../docs/agents/php-parity.md), which name its files.
- **Exceptions:** take them from the final code, not from memory: every rule in `input.rs` and `form.rs` that does not come from `field_spec()`, `#[validate]` attributes included. The PR and the matrix list the same ones.
- **Differences from PHP:** write "Departure decided in #N" only when that issue, or the maintainer, states the decision. Otherwise record an existing difference, not yet decided.

Report the tested revision, the diff, the second use, exceptions and what keeps the box open. Commit, push and open the PR only when authorized, with the evidence and `Refs #262`.

## 5. After the merge

Ask once for authorization covering all of these, then do them:

1. Confirm the merge and its commit with `gh pr view <N> --json state,mergeCommit`.
2. Fetch the #262 body again and edit only the model's line, naming what is done, the PR and the commit. Tick it when every box condition is met; otherwise leave it open and name what it waits for, as Widget's line does.
3. Fast-forward local `main`.
4. Remove the branch and worktree this migration created, once `git status` there is clean.

Done when the line in #262, the matrix row and `main` agree. #262 itself stays open.
