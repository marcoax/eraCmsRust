# Coding standards

Judgement rules a reviewer checks on every change. Mechanical rules (formatting, lint) belong to `cargo fmt`, `cargo clippy` and `vp check`, not here. `AGENTS.md` holds the project conventions.

## Standard Admin Section behaviour stays reusable

Ask what a second section using the same capability would change, and check it against [The second use stays local](docs/agents/admin-sections.md#the-second-use-stays-local). Each exception to the common save flow needs an observable domain reason.

## A comment states only what the code guarantees

A doc comment or comment may claim a guarantee (an order, a uniqueness, an invariant, a security property) only when the code or a test enforces it; otherwise rewrite it as an intention or drop it.

Why: comments that promised more than the code did were a recurring review finding (#57, #68), and the next reader trusts the comment over the code.

## Code that reads a public URL path covers the hostile paths, with tests

Code that parses, matches or builds a public URL path (slugs, the Admin Path, locale prefixes, page addresses) handles, and has a test for each of:

- reserved paths: the Admin Path, the website locale prefixes, and `RESERVED_PREFIXES` in `src/config/admin_path.rs`;
- percent-encoded input, including encoded `/` and encoded reserved words;
- multi-segment paths and empty segments (`a/b`, `a//b`, trailing `/`);
- control characters, NUL in particular.

Why: in #68 each of these surfaced in a separate review round; covering them up front saves one round per case.

## Admin UI and behaviour match eraCms PHP

Admin look and layout copy eraCms PHP, and PHP decides behaviour in doubt, as `docs/agents/php-parity.md` states. A departure from PHP needs a stated reason in the issue or PR.

Why: parity gaps (Article layout, editor toolbar, unsaved-changes warning) were found only at review, after the work was done.

## Integration tests share one executable

Review new cases in their resource module. For a new module, check its registration and confirm that `cargo test --test integration <area>::<resource>:: -- --list` lists the intended names. Check for extra Cargo targets, duplicate helper declarations and process-wide state that can interfere with parallel tests. When moving tests, compare names and ignored status before and after.

Why: each top-level Rust file under `tests/` adds a link after a shared application change (#424).

## Migrations define the schema only

A migration creates or changes tables, columns, indexes, defaults and foreign key actions. Built-in roles, initial settings and backfills are data and belong in `database/seeders/`, even when a statement would match no rows.

`scripts/check-migrations.mjs` refuses the known forms. In review, follow what the check cannot judge: a helper, a model, a macro or raw SQL through which a migration would reach rows, and any change that widens what the check allows.

Why: a later schema change must never alter a site's records silently, and whoever sets up a site decides when data enters it (#169).
