<picture>
  <source media="(prefers-color-scheme: dark)" srcset="public/website/images/logo-white.svg">
  <source media="(prefers-color-scheme: light)" srcset="public/website/images/logo.svg">
  <img src="public/website/images/logo.svg" alt="eraCms" width="360">
</picture>

# eraCms

eraCms is a content management system for multilingual websites, built on [Laravel for Rust](https://laravel.com/rust) with Inertia and React. This is the first beta of the Rust edition.

Manage pages, news, FAQs, media and translated SEO fields from the admin. The website includes configurable contact and newsletter forms. The installer offers two profiles: Skeleton, the minimal starting point, and Dummy, which adds connected bilingual sample content.

## Quick start

Install Git, Rust and Cargo 1.99 or later, a [supported Node.js version](docs/installation.md#requirements) and npm 11.6.2. SQLite runs locally without a separate database server.

```sh
git clone https://github.com/marcoax/eraCmsRust.git
cd eraCmsRust
npm ci
npm run build
cargo run -- eracms:install
```

Choose **SQLite** and **Dummy** to try eraCms with sample content and a published homepage. Accept the defaults for newsletter, contact form and Admin Path, then enter the First Administrator's name, email and a password of at least 10 characters with uppercase and lowercase letters, a number and a symbol. When the installer prints `eraCms installed.`, start the server.

```sh
cargo run
```

Open the [website](http://localhost:8000/) and sign in at the [admin login](http://localhost:8000/admin-era/login) with the account you created.

See the [installation manual](docs/installation.md) for all requirements, installer choices, PostgreSQL, development and deployment.

## Roadmap

The Store, content blocks, Docker setup and MySQL support are planned.

## Project documents

- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)

## License

The eraCms source is under the [MIT License](LICENSE.md). The admin includes CKEditor 5 and its React integration under GPL-2.0-or-later. Redistribute the compiled admin JavaScript that includes CKEditor under GPL terms. See the [third-party notices](THIRD-PARTY-NOTICES.md).
