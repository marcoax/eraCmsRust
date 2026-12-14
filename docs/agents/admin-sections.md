# Extending Admin Sections

Article, Example, Domain, Setting and Role show current behaviour; take structure from the ownership table below. The migration toward shared behaviour is incremental: its phases and order live in [specification #149](https://github.com/marcoax/eraCmsRust/issues/149).

## Before planning, teaching, implementing or reviewing

1. Trace the PHP operation from section configuration and field spec through rendering, authorization, validation and the database write, using the Admin create, edit and inline rows of [PHP parity](php-parity.md). For a changed field, follow both the form and the list.
2. Identify the shared behaviour, the declaration that enables it and any genuine exception. Check a second section with the same capability. State which files the second use would touch.
3. If the second use would not stay local, address the missing shared capability first. For a scoped task, report the gap and link the relevant phase of #149 before expanding scope. In a teach-mode ticket, teach the missing capability rather than implementing it.

## Who owns each decision?

| Decision | Owner |
| --- | --- |
| Which sections exist and which operations they support | Explicit section registry and typed section declaration. Menu visibility affects presentation only. |
| Standard URLs, binding, authorization flow, redirects and notices | Shared admin infrastructure. Action permissions still apply to direct requests. |
| Field identity, conversion, requiredness, constraints and label | One reusable field definition or typed rule per decision. Create, edit and inline writes supply operation and record context. |
| Layout, column visibility, inline permission, defaults and domain exceptions | Section declaration and model. Showing a field on a form never grants inline access. |
| Preparing values, processing submitted fields, saving records and applicable side effects | Shared form flow with typed model bindings. Keep exceptional behaviour explicit. |
| Updating one cell | Shared inline flow, using the same conversion and rules for that field. Only update the authorized target. |

Keep compiler-checked model access. Never turn a client-supplied key into unrestricted attribute assignment.

## The second use stays local

A new Field Kind or Column Kind extends shared infrastructure once. Its second use touches only local declarations, typed bindings where necessary, translations and tests. A second use that needs an edit to another section, a named branch in a shared handler or a second definition of a field rule is the signal of a missing shared capability.

## Departures from PHP

- Inline edits: PHP accepts a broader set of writable fields. Preserve the stricter editable-column and role checks in [#146](https://github.com/marcoax/eraCmsRust/issues/146).
- Media: preserve [ADR 0001](../adr/0001-one-media-record-for-every-upload.md). Read PHP for responsibilities, not for its dynamic persistence mechanism.

## Evidence for review

Use the existing HTTP feature suites for admin sections, forms, lists and the affected models. Assert visible values, errors, redirects and reloaded records, including unchanged siblings on failure. Verify authorization through direct requests. Include the second-use diff and explain any new shared capability or deliberate PHP departure. Passing tests alone cannot establish that the second use stays local.
