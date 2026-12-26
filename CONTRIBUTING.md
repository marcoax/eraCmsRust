# Contributing to eraCms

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
```

`cargo test` needs a running PostgreSQL server even if your site uses SQLite: some tests create and drop their own databases on it. Set `DATABASE_URL` to an account that can create databases, for example `DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres cargo test`. The Rust CI job uses PostgreSQL too. For the pre-commit hook, run `npx vp hooks enable` once per clone. See the [project conventions](AGENTS.md), [coding standards](CODING_STANDARDS.md) and [glossary](GLOSSARY.md). Keep changes focused and include regression coverage for behavior changes.

Follow the [Code of Conduct](CODE_OF_CONDUCT.md) and report vulnerabilities privately as described in the [security policy](SECURITY.md).
