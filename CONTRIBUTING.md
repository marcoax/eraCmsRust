# Contributing to eraCmsRust

Fork the repository and follow the [installation manual](docs/installation.md) in your clone. Use a disposable database for testing.

Run the checks that cover your changes before opening a pull request against `main`.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run check
npm run types:check
npm test
npm run build
node scripts/check-migrations.mjs
node scripts/check-lockfile-bundles.mjs
node .agents/skills/eracms-rust-adding-a-language/scripts/missing-translations.mjs it both
```

`cargo test` needs a running PostgreSQL server even if your site uses SQLite: some tests create and drop their own databases on it. Set `DATABASE_URL` to an account that can create databases, for example `DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres cargo test`. The Rust CI job uses PostgreSQL too. The last command fails when the interface catalogs or the messages of the installed framework have no Italian translation: a new English text needs its Italian one in the same pull request. For the pre-commit hook, run `npx vp hooks enable` once per clone. See the [project conventions](AGENTS.md), [coding standards](CODING_STANDARDS.md) and [glossary](GLOSSARY.md). Keep changes focused and include regression coverage for behavior changes.

Follow the [Code of Conduct](CODE_OF_CONDUCT.md) and report vulnerabilities privately as described in the [security policy](SECURITY.md).

## Rust integration tests

Use the PostgreSQL setup above. Each former `cargo test --test <file>` selection now uses a module path under the single `integration` target. The module keeps the former name without its `admin_` prefix, and `ls tests/*/<module>.rs` shows its area: `admin_login` is now `auth::login::` and `countries` is `admin::countries::`. These names changed, or exist in more than one area:

| Former target | Filter |
| --- | --- |
| `admin_articles` | `admin::articles::` |
| `articles` | `models::articles::` |
| `article_page` | `public::articles::` |
| `admin_domains` | `admin::domains::` |
| `domains` | `models::domains::` |
| `news` | `admin::news::` |
| `news_pages` | `public::news::` |
| `admin_users` | `models::admin_users::` |
| `create_admin` | `commands::create_admin_user::` |

```sh
cargo test --test integration
cargo test --test integration admin::
cargo test --test integration auth::login::
cargo test --test integration admin::articles::
cargo test --test integration public::articles::
cargo test --test integration auth::login::a_guest_opening_the_dashboard_is_sent_to_the_admin_login -- --exact
```

Filters match substrings. Keep both trailing colons and append `-- --list` to check the selected names. To add coverage, extend the resource file or register a new resource in the area's `mod.rs`. Only `tests/integration.rs` declares `mod common;`.

## Documentation

The documentation site is built from the guides in `docs/`. Keep them plain Markdown that reads well on GitHub. To see the site, run `npm ci` and `npm run dev` in `docs/`, then open `http://127.0.0.1:5199/eraCmsRust/`. A new page appears on the site's home and sidebar once it is listed in `docs/.vitepress/pages.ts`. A pull request that changes `docs/` builds the site and checks its internal links and anchors. Screenshots follow the [recipe](docs/agents/screenshots.md).

The site describes the latest release: it is built from the `docs-live` branch, which moves to a new release tag only when no higher version has been published. For an urgent text fix between releases, merge it into `main` with a normal pull request, then cherry-pick its commit onto `docs-live` and push: the push publishes the site. Copy only text that is true for the release online. If the cherry-pick conflicts because the page has changed, make the fix by hand on `docs-live`. The next release replaces the branch with its tag.

## Adding an Admin Section

Read [Extending Admin Sections](docs/agents/admin-sections.md) first: it owns the rules, by hand or with an agent.

With Claude Code, run `/eracms-rust-admin-module <entity>` to add a new section. It checks what already exists and proposes a plan for your approval before writing code. The [walkthrough](docs/walkthroughs/add-an-admin-section.md) follows a real run from the request to the finished section. To change the fields of an existing section, follow the guide instead. [Admin fields](docs/admin-fields.md) lists every field type.
