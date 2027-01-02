# Changelog

## Unreleased

### Changed

- Nested Articles now use the full translated path of their parents. Old flat URLs have no redirects. Slugs need only be unique among siblings in the same locale. Home is protected and the editor warns about missing addresses. Existing sites must [migrate and backfill Article parents](docs/upgrades.md#upgrade-existing-article-paths) before serving requests.
- The admin, the newsletter texts, the installer, the Dummy sample content and the default application name now say eraCmsRust instead of eraCms. The logo is unchanged. Existing sites keep their content and their `APP_NAME`.

### Added

- The documentation site builds from the existing guides. Pull requests check internal links and heading anchors. Publishing the highest release, including a prerelease, updates the site.
- The pre-commit hook and CI now check that Cargo discovers exactly one integration test target, `tests/integration.rs`.
- The admin lists of Pages, News, Products and Examples can be downloaded. The Export button, until now disabled, opens a menu with CSV and Excel (`.xlsx`). The file holds every record that matches the filters of the list, in the order shown and across all its pages, and is named after the section and the day, such as `news-2026-12-31.xlsx`. The CSV opens in Excel with its accents intact, and a text that starts like a formula is never run.
- Settings and Domains are created, edited and copied in a dialog over their list, which then shows the saved record with the same filters, order and page. Opened in a new tab, the same links still show the full page. A copy starts from the values and translations of its source and saves a new record; for a Setting, the key starts empty. If the list cannot be refreshed after a save, the admin says so and offers to refresh it again, without saving twice.
- Admin Users are created and edited in a dialog over their list, and Profile, in the menu at the top right, opens the same dialog over any admin page. The page beneath keeps its unsaved edits, also after the Profile is saved. Opened in a new tab, the links still show the full page.
- A section chooses how each form opens with `forms` in `src/config/admin_list.rs`, and its model declares what a copy leaves out. See [Extending Admin Sections](docs/agents/admin-sections.md#the-second-use-stays-local).
- A section offers the download by declaring `EXPORT_COLUMNS` in its model and enabling the `export` action. See [Extending Admin Sections](docs/agents/admin-sections.md#the-second-use-stays-local).
- The `eracms-rust-adding-a-language` skill lets a coding agent translate the admin, the website or both into a new language, or complete one that is partly translated. See [Available skills](docs/skills.md), a new page that lists the skills of the repository.

### Fixed

- Pages and News with a missing or blank title in a language are left out of the website and its language links in that language. Editors can still open incomplete translations.
- The canonical address of a website page keeps only `page` from the query string. Tracking parameters no longer make a second address of a paginated News list.
- The Italian messages of the framework that were still in English, such as the ones about too many login attempts, are translated.

## 0.2.0-beta.1

### Breaking changes

- `WEBSITE_LOCALES` is removed, and the application does not start while it is set. The website languages are now the ones marked active in `resources/languages.json`: English and Italian to start with. Before restarting, remove `WEBSITE_LOCALES` and keep `WEBSITE_PRIMARY_LOCALE`. A website in one language must also set `ERACMS_LANG_ENABLED=false`, or its addresses gain a language prefix.

### Added

- The website works in any number of languages from `resources/languages.json`, each with its own addresses and an entry in the language selector. What is not translated is shown in English.
- Admin forms show a tab for every Website Locale.
- A language is added to the admin with its translation files and a rebuild, with no code change.

## 0.1.0-beta.1

- First public beta of eraCms for Laravel for Rust.
- Guided installation with the website in English, Italian or both, SQLite or PostgreSQL, a choice of Skeleton or Dummy content, and creation of the First Administrator.
- Multilingual website with a homepage, content pages, news, contact form, newsletter subscription and page SEO metadata.
- Admin for content, translations, media, settings, roles and administrator accounts.
- Google Maps in the admin and on the Contacts page, with the browser key in the Setting `GMAPS_KEY`.
- Website navigation with a choice of full-screen, default and slide menus through the `MENU_TYPE` Setting.
