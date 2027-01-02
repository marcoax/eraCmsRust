# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Commands

- Run Rust tests with `cargo test` or just integration tests with `cargo test --test integration`. Filter by area (`admin::`) or resource (`auth::login::`) after `integration`. See [test selection](CONTRIBUTING.md#rust-integration-tests) for prerequisites and exact names.
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Test frontend: `npm test` (Vitest via `vp test`, files `resources/js/**/*.test.{ts,tsx}` and `scripts/**/*.test.mjs`)
- Install the pre-commit hook once per clone: `npx vp hooks enable` (runs `.vite-hooks/pre-commit`: Rust integration target, format and clippy, `vp check`, the lockfile check `scripts/check-lockfile-bundles.mjs` and the migration check `scripts/check-migrations.mjs`)
- Run the app and log in to the admin: see the `running-the-app` skill

## Conventions

- Keep `tests/integration.rs` as the only integration target. Extend the existing resource module first. Register a new responsibility in `tests/<area>/mod.rs` and a new area in `tests/integration.rs`. Import shared helpers from `crate::common`. This placement rule applies to the framework testing skill's examples too.
- Before any work on an Admin Section, admin route, form, list, field or save operation, read [Extending Admin Sections](docs/agents/admin-sections.md): the second use of a capability must stay local. Its table says which part to read for a list, a form or a new section.
- Read narrowly: search with `grep -n` first, then read only the lines you need. Read a whole file only when the change needs all of it, one file per command, and cap long command output with `head` or `tail`.
- For admin work, consult the part of the [Admin architecture map](docs/architecture/admin.html) the change touches, by id as [Extending Admin Sections](docs/agents/admin-sections.md) shows, and check `docs/architecture-reviews/` for relevant local reviews when available.
- Take the behaviour of a change from the request, the sibling sections and the current code.
- `CODING_STANDARDS.md` holds the judgement rules reviews check.
- The guides in `docs/` are also the documentation site. Before adding or redoing a screenshot, or changing a screen one of them shows, read [Screenshots](docs/agents/screenshots.md).
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version. `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints their directory. When the guides do not answer, search the framework's code in the directories `source-path.sh`, beside it, prints: `grep -rn 'fn set_locale' $(.agents/skills/writing-laravel-rust-apps/scripts/source-path.sh)`. It also takes the name of any other crate. Both follow `Cargo.lock`, while the Cargo registry keeps old versions too.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, lay out every model with an Admin Section as [Model layout](docs/agents/model-layout.md) requires (it overrides the generic skills' rule of one file per model), and group small sets of events or listeners together rather than splitting every type into its own file.
- Migrations define the schema only, through `schema()`. Built-in roles, initial settings and backfills are data: they go in `database/seeders/`. `scripts/check-migrations.mjs` enforces it.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Project skills live in `.agents/skills/`, each linked into `.claude/skills/` so Claude Code loads its description and it can be invoked by name. That description is the skill's only pointer: add a new skill the same way (folder plus link), and keep skills out of this file so none is announced twice.
