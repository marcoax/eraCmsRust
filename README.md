<picture>
  <source media="(prefers-color-scheme: dark)" srcset="public/website/images/logo-white.svg">
  <source media="(prefers-color-scheme: light)" srcset="public/website/images/logo.svg">
  <img src="public/website/images/logo.svg" alt="eraCmsRust" width="360">
</picture>

# eraCmsRust

**An open-source multilingual CMS written in Rust and designed for AI-assisted development.** This is a beta release.

Write pages and news, translate them, attach images and documents, and edit how each language appears in search results, all from one admin. The website includes configurable contact and newsletter forms.

eraCmsRust is a port of eraCms, a CMS that the same author has developed over the years. It is built on [Laravel for Rust](https://laravel.com/rust) with Inertia and React.

[Product tour](docs/product-tour.md) · [Installation](docs/installation.md) · [Documentation](#documentation) · [AI skills](docs/skills.md)

<a href="docs/product-tour.md#edit-a-page-and-its-translations"><img src="docs/images/pages-editor.webp" alt="Page editor in the admin, with Content, SEO and Media tabs, a switch between English and Italian, and the title, slug and description of the page About eraCmsRust" width="100%"></a>

## What you can do

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#start-from-the-dashboard"><img src="docs/images/dashboard.webp" alt="Dashboard with a card and an item count for each section, such as Pages, News and Slides" width="100%"></a>
      <br><strong>Start from the Dashboard.</strong> Open a section from its card. Where you see a <strong>+</strong>, you can add an item directly.
    </td>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#find-and-update-news"><img src="docs/images/news-list.webp" alt="News list with filters by date, title and tag, and an Active switch and a Sort field on each row" width="100%"></a>
      <br><strong>Find and update News.</strong> Filter by date, title or tag, then edit <strong>Active</strong> or <strong>Sort</strong> directly in the list.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#add-images-and-documents"><img src="docs/images/pages-media.webp" alt="Media tab of a page with an upload area, two gallery images and a PDF document" width="100%"></a>
      <br><strong>Add images and documents.</strong> Drop files on a page, then sort, publish or edit them.
    </td>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#edit-the-seo-fields"><img src="docs/images/pages-seo.webp" alt="SEO tab of a page with a title, a description, their character counters and a switch to hide the page from search engines" width="100%"></a>
      <br><strong>Edit the SEO fields.</strong> Set the search title and description of each language.
    </td>
  </tr>
</table>

**[Explore the CMS](docs/product-tour.md)**

## Extend eraCmsRust with AI

Need a section that the CMS does not have? Describe it in plain language to a coding assistant such as Claude Code. The repository includes a skill, a set of instructions that tells the assistant how eraCmsRust sections are built.

[![Video preview: a request typed in Claude Code lists the fields, list and filters of a new Event section, with the caption "You describe the section in plain words"](docs/images/events-video.webp)](https://www.youtube.com/watch?v=Abw3Ey-X9hI)

**[Watch the Events example on YouTube](https://www.youtube.com/watch?v=Abw3Ey-X9hI)** (1:40, no audio, edited: the waiting times are cut).

1. **You describe the section**: its fields, its list and its filters.
2. **The assistant asks** about what is missing, such as who can use the section.
3. **You approve the plan** before it writes any code.
4. **It builds the section**: the model, the database migration, the list, the form and the tests.
5. **You review the result** before you commit it.

Events is an example and is not included in eraCmsRust. The skill works in your coding assistant, on your copy of the code, not inside the admin. The time it takes depends on the section and on the assistant.

Read the [full walkthrough of the Events run](docs/walkthroughs/add-an-admin-section.md).

### Add a language

Another skill translates the admin, the website or both into a new language. For French in both, type this in Claude Code:

```text
/eracms-rust-adding-a-language fr both
```

The assistant proposes the translated website addresses, such as the one of the contact page, and waits for your confirmation. Then it translates the menus, labels and messages, runs the tests and lists the terms that a speaker of the language should review. The content you write in the admin is not translated: you add it in the tab of the new language.

See [Adding a language](docs/skills.md#adding-a-language) for the options and limits, and [Available skills](docs/skills.md) for the other tasks.

## Quick start

Install Git, Rust and Cargo 1.99 or later, a [supported Node.js version](docs/installation.md#requirements) and npm 11.6.2. SQLite runs locally without a separate database server.

```sh
git clone https://github.com/marcoax/eraCmsRust.git
cd eraCmsRust
npm ci
npm run build
cargo run -- eracms:install
```

The installer offers two profiles: **Skeleton**, the minimal starting point, and **Dummy**, which adds connected sample content in English and Italian.

Keep both languages, then choose **SQLite** and **Dummy** to try eraCmsRust with sample content and a published Home Article. Accept the defaults for newsletter, contact form and Admin Path, then enter the First Administrator's name, email and a password of at least 10 characters with uppercase and lowercase letters, a number and a symbol. When the installer prints `eraCmsRust installed.`, start the server.

```sh
cargo run
```

To work on the code, start it with `laravel dev` instead: it rebuilds and reloads as you edit. See [Local development](docs/installation.md#local-development).

When the server prints `Server running at`, open these addresses on your computer and sign in to the admin with the account you created:

- Website: `http://localhost:8000/`
- Admin: `http://localhost:8000/admin-era/login`

If you chose another Admin Path or server port, use the addresses printed by the installer.

See the [installation manual](docs/installation.md) for all requirements, installer choices, PostgreSQL, development and deployment.

## Documentation

**Use the CMS**

- [Product tour](docs/product-tour.md): the everyday tasks in the admin, with screenshots.

**Install and run a site**

- [Installation manual](docs/installation.md): requirements, installer choices, configuration and deployment.

**Develop and extend**

- [Local development](docs/installation.md#local-development): the development server and the test accounts.
- [Admin fields](docs/admin-fields.md): every field type for the admin forms, with a complete example to copy.
- [Add an Admin Section](docs/walkthroughs/add-an-admin-section.md): a real run, from the request to the finished section.
- [Available skills](docs/skills.md): the tasks a coding assistant can do for you.

## Roadmap

These features are planned and not available yet:

- The Store
- Content blocks
- Docker setup
- MySQL support
- AI assistance in the admin for SEO titles and descriptions, translations and text improvements

## Project documents

- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)

## License

The eraCmsRust source is under the [MIT License](LICENSE.md). The admin includes CKEditor 5 and its React integration under GPL-2.0-or-later. Redistribute the compiled admin JavaScript that includes CKEditor under GPL terms. See the [third-party notices](THIRD-PARTY-NOTICES.md).
