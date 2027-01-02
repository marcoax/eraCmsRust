<picture>
  <source media="(prefers-color-scheme: dark)" srcset="public/website/images/logo-white.svg">
  <source media="(prefers-color-scheme: light)" srcset="public/website/images/logo.svg">
  <img src="public/website/images/logo.svg" alt="eraCmsRust" width="360">
</picture>

# eraCmsRust

**A multilingual, open-source CMS built with Rust.**<br>
Describe what you need in plain language. A single AI skill builds your admin module.

Powered by [Laravel for Rust](https://laravel.com/rust), Inertia and React.

> ⚠️ **Currently in beta.** Breaking changes may occur before the first stable release.

[Quick start](#quick-start) · [Product tour](docs/product-tour.md) · [Build admin modules with AI](#build-admin-modules-with-ai-without-writing-code) · [Documentation](docs/README.md) · [Roadmap](ROADMAP.md) · [Report an issue](https://github.com/marcoax/eraCmsRust/issues/new/choose)

<a href="docs/product-tour.md#edit-a-page-and-its-translations"><img src="docs/images/pages-editor.webp" alt="Page editor in the admin, with Content, SEO and Media tabs, a switch between English and Italian, and the title, slug and description of the page About eraCmsRust" width="100%"></a>

## What you can do in the admin

- Filter and sort lists, edit values inline and export results to CSV or Excel.
- Publish pages and news in multiple languages using [configurable forms](docs/admin-fields.md).
- Organize galleries and attach documents to pages.
- Manage SEO for each language, including page titles, meta descriptions and search engine visibility.
- Control access by role down to [individual form fields](docs/product-tour.md#users-roles-and-permissions).

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#start-from-the-dashboard"><img src="docs/images/dashboard.webp" alt="Dashboard with a card and an item count for each section, such as Pages, News and Slides" width="100%"></a>
      <br><strong>Start from the Dashboard</strong>
    </td>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#find-and-update-news"><img src="docs/images/news-list.webp" alt="News list with filters by date, title and tag, and an Active switch and a Sort field on each row" width="100%"></a>
      <br><strong>Find and update News</strong>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#add-images-and-documents"><img src="docs/images/pages-media.webp" alt="Media tab of a page with an upload area, two gallery images and a PDF document" width="100%"></a>
      <br><strong>Add images and documents</strong>
    </td>
    <td width="50%" valign="top">
      <a href="docs/product-tour.md#edit-the-seo-fields"><img src="docs/images/pages-seo.webp" alt="SEO tab of a page with a title, a description, their character counters and a switch to hide the page from search engines" width="100%"></a>
      <br><strong>Edit the SEO fields</strong>
    </td>
  </tr>
</table>

**[Explore the CMS](docs/product-tour.md)**

## Build admin modules with AI, without writing code

Use the [**`eracms-rust-admin-module`**](.agents/skills/eracms-rust-admin-module/SKILL.md) skill with your preferred AI coding agent to create an admin section for a new or existing model. Describe what you need in plain language.

```text
/eracms-rust-admin-module Add an Events section with a translated title
and description, a required date, a venue and an image.
Filter by title and date range. Show the newest events first.
```

The agent asks which roles can access Events and shows you a plan. Once you approve it, the agent builds the section using the project's conventions.

- A Rust model and database migration
- A sortable admin list with search and filters
- Create and edit forms with multilingual fields and validation
- Role-based permissions and automated tests

[![Video preview: a request typed in Claude Code lists the fields, list and filters of a new Event section, with the caption "You describe the section in plain words"](docs/images/events-video.webp)](https://www.youtube.com/watch?v=Abw3Ey-X9hI)

[Watch the Events demo on YouTube](https://www.youtube.com/watch?v=Abw3Ey-X9hI) (1:40, silent) · [Read the walkthrough](docs/walkthroughs/add-an-admin-section.md) · [Explore AI skills](docs/skills.md)

### Configure it in code

Each section declares its list, actions and access roles in [`src/config/admin_list.rs`](src/config/admin_list.rs). In this shortened example, Events can be exported and only a superuser can delete them. The columns, the filters and the exported fields are declared in the model.

```rust
pub const EVENTS: ListSection = ListSection {
    columns: Event::COLUMNS,
    search: Event::FILTERS,
    actions: Actions {
        export: ActionAvailability::Enabled,
        delete: ActionAvailability::WithRoles(&["su"]),
        ..Actions::DEFAULT
    },
    roles: &["su", "admin", "user"],
    // routes, menu, default order and page sizes
};
```

See [Admin fields](docs/admin-fields.md) for every form control, with a complete example.

## Quick start

You need:

- Git
- Rust 1.99 or later
- Node.js 22.18+, 24.11+ or 26+
- npm 11.6.2

SQLite needs no separate server. See the [full requirements](docs/installation.md#requirements).

```sh
git clone https://github.com/marcoax/eraCmsRust.git
cd eraCmsRust
npm ci
npm run build
cargo run -- eracms:install
```

Choose **SQLite** and **Dummy** for sample content in English and Italian. Create your administrator account, then start the server.

```sh
cargo run
```

Open the website and sign in to the admin using the addresses printed by the installer.

## Documentation

[Browse all guides](docs/README.md) for installation, configuration, local development and deployment.

## Contributing

Read the [contribution guide](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md). Report vulnerabilities through the [security policy](SECURITY.md).

## License

The eraCmsRust source is under the [MIT License](LICENSE.md). The admin includes CKEditor 5 and its React integration under GPL-2.0-or-later. Redistribute the compiled admin JavaScript that includes CKEditor under GPL terms. See the [third-party notices](THIRD-PARTY-NOTICES.md).
