# Installing eraCms

## Requirements

| Tool | Check | Where to get it |
| --- | --- | --- |
| Git | `git --version` | [Git downloads](https://git-scm.com/downloads) |
| Rust and Cargo 1.99 or later | `rustc --version` and `cargo --version` | [Install Rust](https://rustup.rs/) and install your platform's native build tools if prompted. |
| Node.js 22.18+ in the 22 series, 24.11+ in the 24 series, or 26+ | `node --version` | [Node.js downloads](https://nodejs.org/en/download). CI uses Node.js 24. |
| npm 11.6.2 | `npm --version` | With a supported Node.js version, run `npm install -g npm@11.6.2` if needed. |
| PostgreSQL, optional | `pg_isready -h 127.0.0.1 -p 5432` | [PostgreSQL downloads](https://www.postgresql.org/download/). CI uses PostgreSQL 18. |

Choose **SQLite** for a local trial. The application opens a database file at `storage/app/database.sqlite`, with no separate server. Choose **PostgreSQL** if you want to use a database server. Start it first and have the connection details for an empty database or an account that can create one.

## Upgrade existing Article paths

Back up the database and stop the website and workers before upgrading from flat Article URLs. With the new code and the site's database configuration, run these commands in order.

```sh
cargo run -- migrate --force
cargo run -- eracms:backfill-article-parents
```

The migration scopes slug uniqueness to each locale and parent. The second command copies the parent to every existing translation of a nested Article. It is safe to repeat and should report zero updates on a second run. Keep the site offline until both commands succeed. Check the new paths before updating external links. Old flat addresses have no redirects. Fresh installs need no backfill.

## Install from a fresh clone

1. Clone the repository and enter it.

   ```sh
   git clone https://github.com/marcoax/eraCmsRust.git
   cd eraCmsRust
   ```

   You should see `Cargo.toml`, `package.json` and `.env.example` in the project root.

2. Install frontend dependencies and build the assets.

   ```sh
   npm ci
   npm run build
   ```

   The build writes the browser assets and manifest to `public/build/`.

3. Run the interactive installer.

   ```sh
   cargo run -- eracms:install
   ```

   The first run compiles the Rust application. The installer creates `.env` from [the example](../.env.example), fills a blank `APP_KEY`, configures the database, runs migrations, seeds the selected profile and creates the First Administrator. When it prints `eraCmsRust installed.`, note the website and admin addresses. If the administrator details are refused after seeding, run `cargo run -- eracms:create-admin` to finish.

4. Start the server.

   ```sh
   cargo run
   ```

   With the [Laravel CLI](#local-development) installed you can run `laravel dev` instead, which also starts a queue worker and Vite, and reloads as you edit the code.

   Wait for `Server running at`. Open the [website](http://localhost:8000/) and the [default admin login](http://localhost:8000/admin-era/login), or use the addresses printed by the installer if you chose another Admin Path or server port. Sign in with the email and password you entered. The admin dashboard should open. Stop with Ctrl+C and restart from the same directory with the same command.

## Installer questions

| Prompt | Default and when to change it |
| --- | --- |
| What is the primary language of the website? | **English**. Every page must have its text in this language, and the root of the website leads to it. The choices are the [active languages](#website-languages). The installer first names the ones with no website translations yet, which show the English ones. The admin is separate: each Admin User has their own language, and the First Administrator starts in English. Asked on a new installation or when `DATABASE_URL` is blank. |
| Is the website multilingual? | **Yes**. The website is then offered in every active language, each with its prefix in the addresses, such as `/en` and `/it`. Answer No to use the primary language alone, without a prefix. Asked after the primary language when more than one language is active. |
| Which database do you want to use? | **SQLite**. Choose PostgreSQL for a server database. Asked on a new installation or when `DATABASE_URL` is blank. |
| Database host | `127.0.0.1`. For PostgreSQL, enter the server hostname or address. |
| Database port | `5432`. Use the port your PostgreSQL server listens on. |
| Database name | `eracms`. Use the name of the empty database for this site. |
| Database user | `postgres`. Enter the PostgreSQL role assigned to this site. |
| Database password | Enter the role's password, or leave it blank if your PostgreSQL configuration allows that. |
| The database `<name>` does not exist. Create it? | **Yes**. The account needs permission to create databases. If it lacks permission, have the database created first, then rerun the installer. |
| Which profile do you want to install? | **Skeleton**. It includes built-in roles, Countries, gallery categories, website footer Settings and an unpublished Home Article. Visitors see a coming-soon page until you publish Home. Choose **Dummy** for a published Home and connected sample pages, media, documents and an Example. |
| Turn on the newsletter subscription? | **Yes** on a fresh install. Turn it off to hide the subscription form in the footer. |
| Turn on the contact form? | **Yes** on a fresh install. Turn it off to show the Contacts Article without the form. |
| Admin Path | `admin-era`. Use at least eight characters with lowercase letters, digits and single hyphens. Choose a prefix the application does not already use. |
| Server port | The current `SERVER_PORT`, or `8000`. Choose another number from 1 to 65535 when the port is taken; a busy port only gets a warning, since this site's own server may hold it. A local `APP_URL` (`localhost` or `127.0.0.1`) takes the same port. |
| First name, Last name, Email | Enter the First Administrator's details. This account has the `su` role. |
| Password, Confirm password | Enter the same password twice. Use at least 10 characters by default, with uppercase and lowercase letters, a number and a symbol. |

On an existing `.env`, the capability, Admin Path and server port prompts propose the current values. Environment variables set by the shell or server take precedence over `.env`.

To use a database that the questions do not cover, such as a PostgreSQL connection with extra parameters, copy `.env.example` to `.env` and set `DATABASE_URL` there before running the installer. It then skips the database questions.

## Configuration

- `APP_URL` sets the site's base URL. `SERVER_PORT` sets the port the server listens on. To change the local port after installing, change both in `.env`, for example `APP_URL=http://127.0.0.1:8010` and `SERVER_PORT=8010`.
- `APP_ENV` and `APP_DEBUG` control the environment and debug output. `APP_KEY` is generated by the installer and must be kept private.
- `DB_CONNECTION` and `DATABASE_URL` select the database. Restart the application after changing configuration.
- `ERACMS_LANG_ENABLED` and `WEBSITE_PRIMARY_LOCALE` set the [website languages](#website-languages). `APP_LOCALE` sets the application's default language.
- `ERACMS_ADMIN_PATH`, `ERACMS_NEWSLETTER` and `ERACMS_CONTACT_FORM` hold the corresponding installer choices.

> [!CAUTION]
> `cargo run -- eracms:install --force` **deletes tables, views and their data without confirmation**. On PostgreSQL it removes the objects on the connection's search path and dependent objects in other schemas, while preserving objects owned by extensions. Uploaded files under `storage/app/media` stay on disk. Check the configured database first. The installer and seeders refuse to run in production.

### Website languages

The languages of the website are the ones marked `"active": true` in `resources/languages.json`: English and Italian to start with. The list is part of the build, so sites that share a build share their languages. Each site then has two settings in `.env`:

- `ERACMS_LANG_ENABLED`, on by default, offers the website in every active language. `false` leaves the primary language alone, without a language prefix in the addresses.
- `WEBSITE_PRIMARY_LOCALE` is the language every page has its text in. It must be active, or the application does not start.

To add a language, mark it active, rebuild as described in [Before deploying](#before-deploying) and restart. Its form tabs, addresses and language selector entry appear by themselves. A language added after the content starts without texts. Codes longer than 10 characters cannot be active.

Turning a language off hides its texts without deleting them, and turning it on again brings them back. Languages follow the order of the list, except in the admin forms, where the primary one comes first.

Active languages concern the website only. The languages of the admin depend on [their own catalogs](#adding-an-admin-locale).

#### Moving an existing site off `WEBSITE_LOCALES`

`WEBSITE_LOCALES` is no longer used, and the application does not start while it is set. Before restarting on the new version, remove it from `.env` and from the server's variables, then set what matches its old value:

| Old `WEBSITE_LOCALES` | What to set |
| --- | --- |
| One language, such as `it` | `ERACMS_LANG_ENABLED=false` and `WEBSITE_PRIMARY_LOCALE=it`. The addresses stay without a prefix. |
| `en,it` or `it,en` | `ERACMS_LANG_ENABLED=true`. Keep `WEBSITE_PRIMARY_LOCALE` as it is. |
| Any other languages | The same as above for one or for several, after marking exactly those languages active in `resources/languages.json` and rebuilding. |

No content changes.

### Adding a language with an agent

With Claude Code, `/eracms-rust-adding-a-language fr both` translates the admin and the website into French in one pass. [Available skills](skills.md#adding-a-language) gives the other options. To do the same by hand, follow the next two sections.

### Translating the website

A Website Locale works before it is translated: what is missing is shown in English. Add `resources/js/i18n/<code>/website.json` for its Labels and `resources/js/i18n/<code>/routes.json` for its addresses, then rebuild. `lang/<code>.json` translates the messages of the server.

`routes.json` takes the keys of `resources/js/i18n/en/routes.json`. Each path is made of lowercase letters, numbers and hyphens, and keeps the `{…}` segments of the English one. The menu links the contact and news pages by their slug: in the admin, give the two pages the same slug in that language as their path in `routes.json`.

### Adding an Admin Locale

1. Choose a two-letter language code from `resources/languages.json`, such as `fr`. The Admin User form displays its native name. Three-letter codes and regional variants stay in the general list and are unavailable as Admin Locales.
2. Add `resources/js/i18n/fr/admin.json` using the keys in `en/admin.json`. Its presence enables French for Admin Users. A partial catalog is fine. Omit untranslated keys.
3. Add `lang/fr.json` for validation messages and emails. Use the English message as the key. Keep placeholders such as `{{name}}` and `:attribute`.
4. Run `cargo test --test integration public::label_catalogs` and `npm test`. Rebuild the server and frontend as described in [Before deploying](#before-deploying). Deploy the matching `lang/` files and restart the server and queue workers.
5. Select the language on the Admin User form and save. Adding a language requires no database migration.

Missing Labels and server messages use English. The login page stays in English. Password reset pages follow the browser's preferred available language, so `fr-CA` selects `fr` when available. The reset email uses the recipient's choice. Website Locales are independent.

### Website navigation

In the admin, open **Settings** and edit `MENU_TYPE` in the `website` domain. Save one of the values below and reload the website. All three menus use the same published pages and their translations.

| Value | On a wide screen | On a phone |
| --- | --- | --- |
| `fullscreen` | A button opens a full-screen menu. | Same as desktop. |
| `default` | Top-level links appear in the bar. A button opens a floating panel for child pages. | A button opens the list. Child pages expand in place. |
| `slide` | A button opens a drawer on the right. Child pages expand in place. | Same as desktop. |

Skeleton and Dummy start with `fullscreen`. If the setting is missing, blank or unrecognized, the site uses `default`. To keep the previous full-screen menu on an older installation, create the setting with domain `website`, key `MENU_TYPE` and value `fullscreen`.

In `default` and `slide`, use **View All** to visit a parent page. **Esc** closes the open submenu first and returns focus to its button. Press **Esc** again to close the phone list or drawer.

## Local development

`laravel dev` starts the server, a queue worker and the Vite asset server together. It rebuilds the application when the Rust code or `.env` changes and updates the browser when the frontend changes. The queue worker is what sends queued emails, which `cargo run` alone does not do.

If you still need the Laravel CLI, run the installer for your platform. On macOS and Linux, use the following command.

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

On Windows, run the installer in PowerShell.

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Open a new terminal and run `laravel --version`. It should start with `Laravel CLI`. From the project directory, start development with the following command.

```shell
laravel dev
```

If the version check shows `Laravel Installer` or resolves to a Laravel Herd command, start the Rust CLI by its full path.

- On macOS and Linux, run `~/.laravel/bin/laravel dev`.
- In Windows PowerShell, run `& "$env:USERPROFILE\.laravel\bin\laravel.exe" dev`.

To make the short `laravel` command use the Rust CLI, put `$HOME/.laravel/bin` before the Herd or Composer directories in your shell's `PATH`. On Windows, move `%USERPROFILE%\.laravel\bin` above those directories in your user `Path`. Open a new terminal and check `laravel --version` again.

Without the CLI, `npm run dev` starts the same three processes. The CLI also runs the application's commands: `laravel eracms:install` is the same as `cargo run -- eracms:install`.

After installing, with `APP_ENV=local`, create one login per role and a website user:

```shell
cargo run -- eracms:create-dev-users
```

| Email | Kind | Role |
| --- | --- | --- |
| admin@example.com | Admin User | su |
| operator@example.com | Admin User | admin |
| user@example.com | Admin User | user |
| guest@example.com | Admin User | Guest |
| test@example.com | Website user | none |

Their password is `password`, which is public. Running the command again creates only the missing accounts and never changes an existing one.

A schema change made to an existing migration, or a switch between profiles, needs a fresh database: `cargo run -- eracms:install --force`, which deletes the data, then `cargo run -- eracms:create-dev-users`. `cargo run -- db:seed` adds the missing Skeleton records to a migrated database, and no account.

## Before deploying

The site is prepared locally and transferred with its database, so its accounts go with it. In this order:

1. Prepare the site locally: content, Admin Users, passwords.
2. Delete the development accounts: `cargo run -- eracms:remove-dev-users` lists every Admin User and website user. Select the ones to delete, then confirm. At least one active superuser must remain.
3. Run the diagnostic: `cargo run -- eracms:check-dev-users`. It exits with an error while any account, whatever its email, still uses the public development password. A development address alone is only a warning. It changes nothing.
4. When it passes, transfer the site with its database and `storage/app/media`. Besides `public/`, `resources/views/` and `storage/`, the server needs `lang/` in the application's directory: the binary reads it when it starts, and without it the framework's validation messages are in English. Restart the server after a change to `lang/`.

For a live site, set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the final HTTPS URL. Build the browser assets with `npm ci` and `npm run build`, and the server executable with `cargo build --release`. Deploy the executable with the built assets under `public/` and the files listed above. Keep `.env` private and ensure the runtime can write to `storage/`. For queued mail, run the executable with `queue:work` in the same environment.

## Troubleshooting

| Message shown | What to do |
| --- | --- |
| `command not found: cargo` or `command not found: npm` | Install the missing tool from the requirements above and reopen the terminal. The exact wording depends on your shell. |
| `The connection failed: check the host, the port and that PostgreSQL is running.` | Start PostgreSQL and check the host and port with `pg_isready`. The installer stops after three failed attempts. |
| `The database is not empty, so nothing was changed.` | Use a separate, empty database. If you already installed and only need the First Administrator, run `cargo run -- eracms:create-admin`. |
| `The password field must contain at least one number.` | After the installer has seeded the database, run `cargo run -- eracms:create-admin` and choose a password that meets the policy above. |
| ``failed to serve on `127.0.0.1:8000`: Address already in use`` | Stop the other process, or give eraCms a different port: answer the installer's Server port question with it, or change `.env` as shown under [Configuration](#configuration). |
| `WEBSITE_LOCALES is no longer used` | Remove it and set what replaces it: see [Moving an existing site off `WEBSITE_LOCALES`](#moving-an-existing-site-off-website_locales). |
| ``WEBSITE_PRIMARY_LOCALE `…` is not an active language`` | Set one of the languages the message lists, or mark yours active as shown under [Website languages](#website-languages). |
| The page is blank or has no styles, and the server log says ``unable to read the Vite manifest; run `npm run build` or `npm run dev` `` | Run `npm ci` and `npm run build` from the project root. |
| The page is blank or has no styles, and the server log has no such message | If `public/hot` remains from a stopped Vite dev server, remove that stale file. |
