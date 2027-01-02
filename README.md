<picture>
  <source media="(prefers-color-scheme: dark)" srcset="public/website/images/logo-white.svg">
  <source media="(prefers-color-scheme: light)" srcset="public/website/images/logo.svg">
  <img src="public/website/images/logo.svg" alt="eraCms" width="360">
</picture>

# eraCms

eraCms is a content management system for multilingual websites, built on [Laravel for Rust](https://laravel.com/rust) with Inertia and React. This is the first beta.

Manage pages, news, FAQs, media and translated SEO fields from the admin. The website includes configurable contact and newsletter forms. The installer offers two profiles: Skeleton, the minimal starting point, and Dummy, which adds connected bilingual sample content.

## Documentation

- **[Installation manual](docs/installation.md)**: requirements, installer choices, local development and deployment.
- **[Admin fields](docs/admin-fields.md)**: every field type for the admin forms, with a complete example to copy.
- **[Add an Admin Section](docs/walkthroughs/add-an-admin-section.md)**: a real run, from the request to the finished section. There is also a [video of the run](https://www.youtube.com/watch?v=Abw3Ey-X9hI) (1:40, no audio).
- **[Available skills](docs/skills.md)**: the tasks a coding agent can do for you, such as adding an Admin Section or a language.

## Quick start

Install Git, Rust and Cargo 1.99 or later, a [supported Node.js version](docs/installation.md#requirements) and npm 11.6.2. SQLite runs locally without a separate database server.

```sh
git clone https://github.com/marcoax/eraCmsRust.git
cd eraCmsRust
npm ci
npm run build
cargo run -- eracms:install
```

Keep both languages, then choose **SQLite** and **Dummy** to try eraCms with sample content and a published homepage. Accept the defaults for newsletter, contact form and Admin Path, then enter the First Administrator's name, email and a password of at least 10 characters with uppercase and lowercase letters, a number and a symbol. When the installer prints `eraCmsRust installed.`, start the server.

```sh
cargo run
```

To work on the code, start it with `laravel dev` instead: it rebuilds and reloads as you edit. See [Local development](docs/installation.md#local-development).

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
