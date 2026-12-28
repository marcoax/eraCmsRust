# Changelog

## Unreleased

- The Google Maps browser key is now the Setting `GMAPS_KEY`, as in eraCms PHP, and `GOOGLE_MAPS_BROWSER_KEY` is no longer read. Upgrading: copy the key into the Setting in the admin; on a site seeded before, add it under the domain `GMAPS` if it is missing.

## 0.1.0-beta.1

- First public beta of eraCms for Laravel for Rust.
- Guided installation with SQLite or PostgreSQL, a choice of Skeleton or Dummy content, and creation of the First Administrator.
- Multilingual website with a homepage, content pages, news, contact form, newsletter subscription and page SEO metadata.
- Admin for content, translations, media, settings, roles and administrator accounts.
