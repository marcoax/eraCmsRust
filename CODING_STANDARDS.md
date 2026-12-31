# Coding standards

Judgement rules a reviewer checks on every change. Mechanical rules (formatting, lint) belong to `cargo fmt`, `cargo clippy` and `vp check`, not here. `AGENTS.md` holds the project conventions.

## Standard Admin Section behaviour stays reusable

Ask what a second section using the same capability would change, and check it against [The second use stays local](docs/agents/admin-sections.md#the-second-use-stays-local). Each exception to the common save flow needs an observable domain reason.

## Interchangeable variants share one data source

When a capability has several interchangeable variants (the file formats of an export, payment methods, shipping types), keep three parts apart:

- **One source of data.** The input is prepared once, in a neutral type that names no variant. Variants never query or reshape it on their own.
- **One implementation per variant**, in its own module, behind a common trait. A rule that belongs to one variant lives in its implementation.
- **One registry.** Accepted keys, routes, menus and options derive from the list of implementations.

A new variant costs its module, its registry entry and its labels. A `match` on the variant in a handler, or a second preparation of the same data, is the signal that a part is in the wrong place. Introduce the trait when at least two variants exist or are part of the agreed scope, not for a single one.

Why: a variant added later must not put the existing ones at risk (#54).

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

## Comments stand on their own

Code comments, test names and documents state the behaviour or its reason. They never cite another code base or a file that is not in this repo.

Why: a contributor has only this repo to read.

## Integration tests share one executable

Review new cases in their resource module. For a new module, check its registration and confirm that `cargo test --test integration <area>::<resource>:: -- --list` lists the intended names. Check for extra Cargo targets, duplicate helper declarations and process-wide state that can interfere with parallel tests. When moving tests, compare names and ignored status before and after.

Why: each top-level Rust file under `tests/` adds a link after a shared application change (#424).

## Migrations define the schema only

A migration creates or changes tables, columns, indexes, defaults and foreign key actions. Built-in roles, initial settings and backfills are data and belong in `database/seeders/`, even when a statement would match no rows.

`scripts/check-migrations.mjs` refuses the known forms. In review, follow what the check cannot judge: a helper, a model, a macro or raw SQL through which a migration would reach rows, and any change that widens what the check allows.

Why: a later schema change must never alter a site's records silently, and whoever sets up a site decides when data enters it (#169).
