# Bind inline edits to typed Admin List columns

Accepted for [#146](https://github.com/marcoax/eraCmsRust/issues/146).

A shared enum used to name every editable column. A new field affected unrelated sections, and each save branch had to remember to apply the form rules. A column's appearance alone cannot distinguish text from an integer or decide whether clearing a value is valid.

## Decision

Send one `{ "field": "domain", "value": "site" }` per PATCH, as in PHP. Continue accepting a single `{ "domain": "site" }` from older clients. Reject ambiguous bodies and distinguish a missing value from an explicit null. The field key selects a declared column, never a database attribute supplied by the client.

Declare the columns once with `list_columns!`. A section laid out as [Model layout](../agents/model-layout.md) requires declares them in its own `list.rs` (Country, Newsletter, since #260); the others still do in `src/config/admin_list.rs` until #262. `ListColumns` exposes the metadata for the common registry and `ColumnBinding<S>` for the typed handler. Only a writer grants inline access. The handler also checks the section action, column roles and record authorization before validating or writing. A form field alone does not grant inline access, even if PHP would accept it.

`CellWriter` calls `Field::parse` with the current record ID before it can call the save function. The field definition supplies the form rules and the typed result. `RequiredTextField` yields `String`; `TextField` yields `Option<String>`. A form can omit sort, but an inline sort edit must specify a position. Record-dependent uniqueness uses the same rules as the form and excludes the record being edited.

## Consequences

Use `.read_only()` or `.writable(&cell_writer!(Setting, domain, setting::DOMAIN))`. The latter expands to a compiler-checked update of a single column on the bound record. Special writes such as protecting the last active superuser use a local save function after validation. Adding a standard editable column changes the section declaration and its field definition if needed, not the handler or other models. A list-only section can use the same flow.
