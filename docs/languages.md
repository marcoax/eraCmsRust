# Languages and translations

[Documentation](README.md) · [Configuration](configuration.md) · [AI skills](skills.md#adding-a-language)

## Website languages

Upgrading an existing site? Before restarting, check the [language settings that changed in 0.2.0-beta.1](../CHANGELOG.md#breaking-changes). If you use a custom set of languages, check the active languages below and rebuild after any changes.

The languages of the website are the ones marked `"active": true` in `resources/languages.json`: English and Italian to start with. The list is part of the build, so sites that share a build share their languages. Each site then has two settings in `.env`:

- `ERACMS_LANG_ENABLED`, on by default, offers the website in every active language. `false` leaves the primary language alone, without a language prefix in the addresses.
- `WEBSITE_PRIMARY_LOCALE` is the language every page has its text in. It must be active, or the application does not start.

To add a language, mark it active, rebuild as described in [Before deploying](deployment.md#before-deploying) and restart. Its form tabs, addresses and language selector entry appear by themselves. A language added after the content starts without texts. Codes longer than 10 characters cannot be active.

Turning a language off hides its texts without deleting them, and turning it on again brings them back. Languages follow the order of the list, except in the admin forms, where the primary one comes first.

Open a page in the admin and switch between the language tabs to enter a title, slug and content for each translation.

[![Page editor with English and Italian tabs above the title, slug and description fields](images/pages-editor.webp)](images/pages-editor.webp)

Active languages concern the website only. The languages of the admin depend on [their own catalogs](#adding-an-admin-locale).

## Adding a language with an agent

With Claude Code, `/eracms-rust-adding-a-language fr both` translates the admin and the website into French in one pass. [Available skills](skills.md#adding-a-language) gives the other options. To do the same by hand, follow the next two sections.

## Translating the website

Missing interface labels appear in English. Page content has no language fallback. If a translation has no title, visitors cannot see the page in that language.

Add `resources/js/i18n/<code>/website.json` for interface labels and `resources/js/i18n/<code>/routes.json` for translated addresses, then rebuild. `lang/<code>.json` translates the messages of the server.

`routes.json` takes the keys of `resources/js/i18n/en/routes.json`. Each path is made of lowercase letters, numbers and hyphens, and keeps the `{…}` segments of the English one. The menu links the contact and news pages by their slug: in the admin, give the two pages the same slug in that language as their path in `routes.json`.

[![The contact page in English and in Italian side by side: the address, the form labels and the button change with the language](images/website-languages.webp)](images/website-languages.webp)

The same page in the two languages included: the labels and the button come from `website.json`, the address from `routes.json`. The page title is content written in the admin.

## Adding an Admin Locale

1. Choose a two-letter language code from `resources/languages.json`, such as `fr`. The Admin User form displays its native name. Three-letter codes and regional variants stay in the general list and are unavailable as Admin Locales.
2. Add `resources/js/i18n/fr/admin.json` using the keys in `en/admin.json`. Its presence enables French for Admin Users. A partial catalog is fine. Omit untranslated keys.
3. Add `lang/fr.json` for validation messages and emails. Use the English message as the key. Keep placeholders such as `{{name}}` and `:attribute`.
4. Run `cargo test --test integration public::label_catalogs` and `npm test`. Rebuild the server and frontend as described in [Before deploying](deployment.md#before-deploying). Deploy the matching `lang/` files and restart the server and queue workers.
5. Select the language on the Admin User form and save. Adding a language requires no database migration.

Missing Labels and server messages use English. The login page stays in English. Password reset pages follow the browser's preferred available language, so `fr-CA` selects `fr` when available. The reset email uses the recipient's choice. Website Locales are independent.
