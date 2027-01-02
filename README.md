<picture>
  <source media="(prefers-color-scheme: dark)" srcset="public/website/images/logo-white.svg">
  <source media="(prefers-color-scheme: light)" srcset="public/website/images/logo.svg">
  <img src="public/website/images/logo.svg" alt="eraCmsRust" width="360">
</picture>

# eraCmsRust

**An open-source multilingual CMS for AI-assisted development.**

Built with [Laravel for Rust](https://laravel.com/rust), Inertia and React. Currently in beta.

[Quick start](#quick-start) · [Documentation](docs/README.md) · [Product tour](docs/product-tour.md) · [Roadmap](ROADMAP.md)

<a href="docs/product-tour.md#edit-a-page-and-its-translations"><img src="docs/images/pages-editor.webp" alt="Page editor in the admin, with Content, SEO and Media tabs, a switch between English and Italian, and the title, slug and description of the page About eraCmsRust" width="100%"></a>

## What you can do

- Publish pages and news in multiple languages.
- Organize galleries and attach documents to pages.
- Edit search titles and descriptions for each language.
- Configure contact and newsletter forms.
- Control access by role down to [individual form fields](docs/product-tour.md#users-roles-and-permissions).
- Use AI skills to add Admin Sections and translate the interface.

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

## Extend eraCmsRust with AI

Describe an Admin Section in plain language. Your coding assistant proposes a plan and, once you approve it, builds the model, migration, list, form and tests.

[![Video preview: a request typed in Claude Code lists the fields, list and filters of a new Event section, with the caption "You describe the section in plain words"](docs/images/events-video.webp)](https://www.youtube.com/watch?v=Abw3Ey-X9hI)

[Watch the Events demo on YouTube](https://www.youtube.com/watch?v=Abw3Ey-X9hI) (1:40, silent) · [Read the walkthrough](docs/walkthroughs/add-an-admin-section.md) · [Explore AI skills](docs/skills.md)

## Quick start

Check the [requirements](docs/installation.md#requirements), then run the installer.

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
