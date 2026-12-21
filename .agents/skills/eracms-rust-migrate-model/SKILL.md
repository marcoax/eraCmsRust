---
name: eracms-rust-migrate-model
description: Plan and, after approval, migrate one existing eraCmsRust Admin Section under issue 262. Use for model layout, FieldSpec adoption and legacy form paths. For new sections use eracms-rust-admin-module.
---

# Migrate one existing Admin Section

Invoke as `$eracms-rust-migrate-model Country`. Respond in the user's language. Resolve the model or section key against `SECTIONS` in `src/config/admin_list.rs`. Ask for a single target if ambiguous. If asked only for a prompt, return a model-specific prompt with the current scope and approval checkpoint, then stop.

## Establish what remains, read-only

1. Read `AGENTS.md`, [Extending Admin Sections](../../../docs/agents/admin-sections.md), the [adoption matrix](../../../docs/architecture/admin.html#adozione) and relevant local architecture reviews. Check [Model layout](../../../docs/agents/model-layout.md), [ADR 0004](../../../docs/adr/0004-model-field-specification.md), [field decisions](../../../docs/architecture/admin-fields.md) and `CODING_STANDARDS.md`.
2. Read [#262](https://github.com/marcoax/eraCmsRust/issues/262), its comments and the model's open and merged PRs. Compare the checklist and matrix with the current branch, working tree and main. Report conflicting or unavailable evidence. Distinguish work present only on a branch from work merged into main. If already complete, show the evidence and stop. If a PR covers the work, identify it and any remaining gap before proposing changes.
3. Inspect the model, registry, callers and tests. Check layout, remaining `add_*` wrappers, old row composition and media ownership separately. Follow the ticket's current scope. Track filters under #287 and media ID lifecycle under #236. Defer only dependent changes. A completed layout alone may leave the section open.

## Review and propose

- Trace applicable form, inline and direct writes using [PHP parity](../../../docs/agents/php-parity.md). Compare rendering, authorization, normalization, validation, persistence and side effects. Preserve approved departures. For list-only sections skip form work.
- Apply `codebase-design` when available. Describe what callers must know (Interface), what the model hides (Depth), and which decisions are repeated. Distinguish a repeated rule from two typed bindings using one rule. Check Locality against a real second section and list the files a second use would change. Flag missing shared capabilities separately.
- Present a concise plan with current status, evidence by file, proposed changes and reasons, exceptions, affected files and targeted tests. Separate required adoption work from optional improvements and behavior changes.

**Wait for approval of the plan before editing, branching or publishing.** A request for analysis or a prompt ends here. Honor any explicit scope and permissions already given.

## Implement the approved scope

- Recheck branch, working tree and upstream progress. Use a dedicated branch from updated main unless directed otherwise. Preserve unrelated work. Keep one model per PR.
- Follow the migration steps in Model layout. Preserve registry entries, public imports, typed writes, permissions, visible behavior, labels and factory values. Use `.add(Field::…)` for applicable legacy builders. Keep shared paths until the last caller is gone. Check all callers before any approved cleanup, including the React renderer for legacy rows.
- Update the model's row and second-use evidence in the architecture map. Record remaining dependencies explicitly. Keep the issue checklist and matrix as the progress records.
- Run relevant project checks and behavior tests. Cover applicable create, reopen, update, rejected writes, omitted versus cleared values, inline authorization and unchanged siblings. Verify rendered layout against PHP when rows change. Report skipped checks and reasons.
- Report the tested revision, diff, second-use files, exceptions and remaining work. Commit, push or open a PR only when authorized. Include that evidence and `Refs #262` in the PR. Leave the umbrella issue open. Merge and tracker edits require their own authorization.
