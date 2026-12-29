# Offer Skeleton and Dummy through one installer

PHP installs a demonstration site with every new installation. In Rust, keep one `eracms:install` command and default to Skeleton so a new project can start without sample content. Dummy extends the same Skeleton with examples so both profiles share the same essential data.

## Schema and initial data

Migrations must only define or change the database schema. They must never read or write application data, directly or indirectly, even for built-in roles. The installer supplies initial data separately and calls `eracms:create-admin` to create the First Administrator in either profile.

CI must check every migration and fail on access to application data. Reviewers must also check indirect calls.

The Rust port has no deployed installations to upgrade. Remove the `su` insert from `create_admin_users_table` and delete the data-only `add_admin_role` migration. Existing development databases need a fresh installation to receive the new defaults. No compatibility command or automatic backfill is planned.

## Profile contents

Skeleton creates an unpublished Home Article so the First Administrator can edit it while visitors see the existing Coming Soon page with `noindex`. Dummy adds sample content to that same Article and publishes it.

Both profiles include all four roles from the PHP installation, preserving their names and levels. The [Pages section](../../src/config/admin_list.rs) already grants access to `user`, so even a site without sample content needs that role available for assignment. Skeleton creates `su` (10), `admin` (8), `user` (2) and `Guest` (1). Only `su` is assigned to the First Administrator.

Include Settings and Domain Values in Skeleton only when a supported feature requires them. Today these are the two `imagetype` categories of the Media tab the Settings of the website footer, `credits_url` and `widgets:footer_contact`, those of the Contacts page, `captcha_site`, `captcha_secret`, `GMAPS_KEY`, `LAT` and `LNG`, those of the Home slider, `HP_SLIDER_TYPE` and `home:hpslider.sort`, and that of the website navigation, `MENU_TYPE`. Add each Setting together with the page that reads it, so the admin never lists a Setting that does nothing.

Skeleton also holds the 247 Countries of the PHP dump, although no feature requires them yet. They are neutral data, tedious to enter by hand, and the store will need them later.

Seeding Skeleton again adds what is missing and never changes an existing record. A Country counts as present when its ISO code or its name matches. The gallery categories are created only while the site has none, because an operator can edit every field that would identify one.

Use PHP’s `db/era_install.sql` as the reference for Dummy pages, Examples, Media, translations and their relationships. Port sample data only for features already available in Rust.

For each new Admin Section, identify which records are essential to Skeleton and which demonstrate the feature in Dummy. Either set may be empty.

## Installation and deployment

Follow the PHP deployment workflow. Build the site locally, then deploy the prepared site and database. In production, refuse both Skeleton and Dummy before making any changes, even on an empty database. The same restriction applies to any direct entry point for installing profile data.

Without `--force`, stop if the configured database already contains any tables or if the installer cannot verify that it is empty. Outside production, `eracms:install --force` replaces the configured database contents without confirmation and installs the chosen profile from scratch. This is a destructive reinstall. It cannot upgrade an existing site or resume an interrupted installation while preserving data. In production, `--force` never overrides the installation ban.

Use the migrations as the single source of schema definitions and Rust seeders for profile data. Run the Skeleton seeders for every installation, then the Dummy seeders only when selected. This avoids maintaining separate SQL dumps that can drift from the migrations.

The installer also prepares the configuration. It creates a missing `.env` from `.env.example`, fills a blank `APP_KEY`, and asks for the website languages and a SQLite or PostgreSQL database when `.env` was missing or `DATABASE_URL` is blank. A new `.env` or `APP_KEY` restarts the command, so the application reads them. It then asks whether to turn on the newsletter subscription and the contact form, and for the Admin Path. These questions come before any change to the database, where PHP seeds first. It changes only the lines it answers, refuses a declared production environment before writing anything, and never saves an answer that a server variable would override.

Both profiles prompt for the First Administrator’s credentials. The installer never creates development accounts because an existing Admin User blocks creation of the First Administrator.

## Local development accounts

Run `laravel eracms:create-dev-users` explicitly after installation, only with `APP_ENV=local`. Create missing accounts with the development password `password`. Leave existing accounts, including their passwords and role assignments, unchanged.

| Email | Account |
| --- | --- |
| admin@example.com | Admin User with `su` |
| operator@example.com | Admin User with `admin` |
| user@example.com | Admin User with `user` |
| guest@example.com | Admin User with `Guest` |
| test@example.com | Website user |

Before deploying the local database, run `laravel eracms:remove-dev-users`. Show all Admin Users and website users with their email, account type and applicable roles. The installer stores no account provenance, so start with every row unchecked. A matching email alone cannot establish who created an account.

Let the operator select multiple accounts and explicitly confirm the selection before deleting anything. Reject the entire selection if it would remove the last active `su`, including when the selection contains several active superusers.

## Pre-deployment diagnostic

Check both Admin Users and website users. Warn when an email matches one of the development addresses above. An email match alone does not fail the check. Fail the check if any account still uses the public development password `password`, even after an email change. The diagnostic must never modify or delete accounts.
