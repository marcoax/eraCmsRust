# Declare admin fields once on the model

Accepted design, 19 December 2026. Implementation pending. The [21 decisions and field inventory](../architecture/admin-fields.md) define the target. The [extension guide](../agents/admin-sections.md) describes the current implementation.

## Context

PHP builds a keyed field specification before rendering. In Rust, asking Article for its form fields loads its parent tree. An upload needs one field's limits and destination. Today Article and Example repeat the association between key and upload configuration, and the shared handler selects them by name. A third registered section can display the right limits and still receive a 404.

Country already shares a decimal rule across form and inline edits. Its ISO code still declares uppercase conversion twice. Newsletter shows why a list must work without implementing a form.

## Decision

The model owns one synchronous, ordered, keyed field specification. A typed builder composes field definitions and reusable groups. Building the specification performs no population queries. Field kinds supply defaults. The model declares local overrides, typed bindings and translatable attributes. Reject ambiguous keys, including keys contributed by groups and composite fields.

- The form selects and arranges fields. Populate values, relations and previews only for the relevant record and actor. Restrict the data sent to the browser independently of layout.
- The list selects columns, sorting, filters and writers. Reuse compatible field definitions. Computed and read-only columns remain possible. Keep explicit authorization for each write.
- The authorized upload endpoint resolves the declared field through the section registry. Type, limits and destination come from the server. An upload alone grants no right to attach a media ID.
- Query builders preserve the caller's filters. Share typed operations such as active status where two models have the same semantics. Keep publication policy and domain-specific conditions local.

## Alternatives considered

- Rebuilding the form for each lookup couples validation to queries and to a record that may not exist yet.
- A separate media map or a registration flag repeats a decision already made by declaring a field. Combining flags for translations, SEO and media multiplies registration paths.
- A global enumeration of model keys or dynamic column assignment makes unrelated sections change together or loses compiler checks. Keep the vocabulary of field kinds shared and the keys local.

## Compatibility and adoption

[ADR 0001](0001-one-media-record-for-every-upload.md) still governs storage. [ADR 0002](0002-admin-section-routing.md) still governs registration and route exposure. [ADR 0003](0003-admin-inline-edits.md) still governs typed writers, omission and null. This decision changes **where** migrated sections declare columns, from the central configuration to their own list module. The central registry keeps references to them. Until migration follow the existing location.

Move the factory convention in AGENTS.md and the skill references together with the first migrated model. Do not require empty files or rewrite every section before proving one capability. Existing callers, routes and persisted values are regression boundaries. The approved change to Example's translated title is a separate behaviour change.

The adoption test is the diff for a second use. A supported field requires local declarations, necessary typed bindings, translations and tests. A new named branch in a shared handler fails that test. See the [draft work breakdown](../architecture/admin-fields-plan.md) for coverage and dependencies.
