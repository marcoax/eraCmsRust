# Declare admin fields once on the model

Accepted on 19 December 2026 and adopted by every Admin Section with [#262](https://github.com/marcoax/eraCmsRust/issues/262). The [extension guide](../agents/admin-sections.md) describes the current implementation.

## Context

This section describes the code before the decision.

PHP builds a keyed field specification before rendering. In Rust, asking Article for its form fields loads its parent tree. An upload needs one field's limits and destination. Today Article and Example repeat the association between key and upload configuration, and the shared handler selects them by name. A third registered section can display the right limits and still receive a 404.

Country already shares a decimal rule across form and inline edits. Its ISO code still declares uppercase conversion twice. Newsletter shows why a list must work without implementing a form.

## Decision

The model owns one synchronous, ordered, keyed field specification. A typed builder composes field definitions and reusable groups. Building the specification performs no population queries. Field kinds supply defaults. The model declares local overrides, typed bindings and translatable attributes. Reject ambiguous keys, including keys contributed by groups and composite fields.

- The form selects and arranges fields. Populate values, relations and previews only for the relevant record and actor. Restrict the data sent to the browser independently of layout.
- The list selects columns, sorting, filters and writers. Reuse compatible field definitions. Computed and read-only columns remain possible. Keep explicit authorization for each write.
- The authorized upload endpoint resolves the declared field through the section registry. Type, limits and destination come from the server. An upload alone grants no right to attach a media ID.
- Query builders preserve the caller's filters. Share typed operations such as active status where two models have the same semantics. Keep publication policy and domain-specific conditions local.

## Decisions

The twenty-one decisions agreed for the specification, by subject. [Admin fields](../admin-fields.md) lists the constructors and options that exist today.

**Declaration**

1. The model declares its fields once in `field_spec()`, a synchronous function independent of the record, `AdminForm` and `AdminList`. Population keeps the context of the record and the Admin User.
2. A fluent builder, `FieldSpec::new(…).add(…)`, keeps the fields in order and finds them by key.
3. The field name gives the translation key: `menu_title` becomes `field.menuTitle`. The model may set another label.
4. Each field type has default validation that can be customized. Create, edit and authorized inline edits reuse the applicable rules. Domain exceptions stay explicit.
5. Relation definitions are reusable and load their options only at population.
6. Reusable groups, such as SEO, bring fields with their own rules and layout.
7. A composite field coordinates several keys, with rules across them. It has default names, prefixes for several instances and custom names per key. Each rule uses the actual keys.

**Translations**

8. The model declares its translated attributes once, as PHP `$translatedAttributes`. The specification derives the per-locale fields from that list. Being translated grants no permission and does not decide where a value is required.
9. For a translated attribute, `required()` applies to the Primary Locale and `required_in_each_locale()` to every website language. The form and the server follow the same choice.

**Values and access**

10. A field type may define an initial value and the local declaration may replace it on Create. On Edit the stored value wins, even when it is `false`, `0`, blank or null.
11. The declaration sets visibility on Create and Edit and may restrict it by Admin User. Without read permission the server omits the field and its value from the response. The server checks every write on its own: visibility never grants one.
12. `.row([…])` groups fields and `.span(n)` assigns desktop columns to the whole cell, including label, help and errors. Without a span, and on mobile, a cell takes the full width.

**Uploads**

13. The field type sets the collection and the section key sets the default folder. Only the server decides the destination.
14. Each upload field may set its formats, its maximum size in KiB and, for images only, its longest side. Omitted values come from the type. The form and the server read the same limits.
15. A field may raise or lower the global limits. Infrastructure limits remain independent and prevail.

**Rules and transformations**

16. A field may add typed, reusable rules to those of its type, applied on every save where the context allows it.
17. A transformation is declared once on the field and runs before validation on Create, Edit and authorized inline edits. The transformed value is the one saved.

**Shared use and files**

18. Form, list and upload read the same `FieldSpec`. A column tied to a field inherits its default label and compatible display. The list decides columns, order, filters, sorting and which cells are writable.
19. Declarations live in the model's directory, with a readable `mod.rs` and the factory in `factory.rs`. The section registry stays central.
20. `input.rs` holds the input structs, their conversions and the request validation, which calls the rules of `fields.rs`.
21. `builder.rs` extends the query builder with composable domain operations, only when the model needs them.

[Model layout](../agents/model-layout.md) makes decisions 19 to 21 mandatory and prevails on them.

The builder has no per-field folder (13), generic custom rule (16), or default for types other than checkboxes (10). Uppercase is the only standard transformation (17). A rule that the specification cannot express stays in `input.rs`. Add a missing option with the first section that needs it.

## Alternatives considered

- Rebuilding the form for each lookup couples validation to queries and to a record that may not exist yet.
- A separate media map or a registration flag repeats a decision already made by declaring a field. Combining flags for translations, SEO and media multiplies registration paths.
- A global enumeration of model keys or dynamic column assignment makes unrelated sections change together or loses compiler checks. Keep the vocabulary of field kinds shared and the keys local.

## Compatibility and adoption

[ADR 0001](0001-one-media-record-for-every-upload.md) still governs storage. [ADR 0002](0002-admin-section-routing.md) still governs registration and route exposure. [ADR 0003](0003-admin-inline-edits.md) still governs typed writers, omission and null. This decision changes **where** migrated sections declare columns, from the central configuration to their own list module. The central registry keeps references to them. Until migration follow the existing location.

Move the factory convention in AGENTS.md and the skill references together with the first migrated model. Do not require empty files or rewrite every section before proving one capability. Existing callers, routes and persisted values are regression boundaries. The approved change to Example's translated title is a separate behaviour change.

The adoption test is the diff for a second use. A supported field requires local declarations, necessary typed bindings, translations and tests. A new named branch in a shared handler fails that test. See [Admin fields](../admin-fields.md) for the available fields.
