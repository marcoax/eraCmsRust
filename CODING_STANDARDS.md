# Coding standards

Judgement rules a reviewer checks on every change. Mechanical rules (formatting, lint) belong to `cargo fmt`, `cargo clippy` and `vp check`, not here. `AGENTS.md` holds the project conventions.

## Standard Admin Section behaviour stays reusable

Follow [Extending Admin Sections](docs/agents/admin-sections.md). Ask what a second section using the same capability would change. Flag resource-specific branches in shared handlers, standard routes repeated per model, edits to unrelated sections and competing definitions of a field rule. Check that the common save flow handles ordinary cases and that each exception has an observable domain reason.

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
