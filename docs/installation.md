# Installing eraCmsRust

[Documentation](README.md) · [Configuration](configuration.md) · [Local development](development.md) · [Deployment](deployment.md)

## Requirements

| Tool | Check | Where to get it |
| --- | --- | --- |
| Git | `git --version` | [Git downloads](https://git-scm.com/downloads) |
| Rust and Cargo 1.99 or later | `rustc --version` and `cargo --version` | [Install Rust](https://rustup.rs/) and install your platform's native build tools if prompted. |
| Node.js 22.18+ in the 22 series, 24.11+ in the 24 series, or 26+ | `node --version` | [Node.js downloads](https://nodejs.org/en/download). CI uses Node.js 24. |
| npm 11.6.2 | `npm --version` | With a supported Node.js version, run `npm install -g npm@11.6.2` if needed. |
| PostgreSQL, optional | `pg_isready -h 127.0.0.1 -p 5432` | [PostgreSQL downloads](https://www.postgresql.org/download/). CI uses PostgreSQL 18. |

Choose **SQLite** for a local trial. The application opens a database file at `storage/app/database.sqlite`, with no separate server. Choose **PostgreSQL** if you want to use a database server. Start it first and have the connection details for an empty database or an account that can create one.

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

   For [local development](development.md), use `npm run dev` instead to start the server, queue worker and Vite together.

   Wait for `Server running at`. Then open the website at `http://localhost:8000/` and the admin login at `http://localhost:8000/admin-era/login`, or use the addresses printed by the installer if you chose another Admin Path or server port. Sign in with the email and password you entered. Stop with Ctrl+C and restart from the same directory with the same command.

After you sign in, the dashboard should look like this. The available sections and item counts depend on your account and data.

[![Admin dashboard with section cards, item counts and shortcuts to create records](images/dashboard.webp)](images/dashboard.webp)

[Explore the admin](product-tour.md) or review the installer options below.

## Installer questions

| Prompt | Default and when to change it |
| --- | --- |
| What is the primary language of the website? | **English**. Every page must have its text in this language, and the root of the website leads to it. The choices are the [active languages](languages.md#website-languages). The installer first names the ones with no website translations yet, which show the English ones. The admin is separate: each Admin User has their own language, and the First Administrator starts in English. Asked on a new installation or when `DATABASE_URL` is blank. |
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

The installer saves your choices in `.env`. See [environment variables](configuration.md#environment-variables) to change them or [website navigation](configuration.md#website-navigation) to choose a menu style.

> [!CAUTION]
> `cargo run -- eracms:install --force` **deletes tables, views and their data without confirmation**. On PostgreSQL it removes the objects on the connection's search path and dependent objects in other schemas, while preserving objects owned by extensions. Uploaded files under `storage/app/media` stay on disk. Check the configured database first. The installer and seeders refuse to run in production.

## Troubleshooting

| Message shown | What to do |
| --- | --- |
| `command not found: cargo` or `command not found: npm` | Install the missing tool from the requirements above and reopen the terminal. The exact wording depends on your shell. |
| `The connection failed: check the host, the port and that PostgreSQL is running.` | Start PostgreSQL and check the host and port with `pg_isready`. The installer stops after three failed attempts. |
| `The database is not empty, so nothing was changed.` | Use a separate, empty database. If you already installed and only need the First Administrator, run `cargo run -- eracms:create-admin`. |
| `The password field must contain at least one number.` | After the installer has seeded the database, run `cargo run -- eracms:create-admin` and choose a password that meets the policy above. |
| ``failed to serve on `127.0.0.1:8000`: Address already in use`` | Stop the other process, or give eraCmsRust a different port: answer the installer's Server port question with it, or change `.env` as shown under [Configuration](configuration.md#environment-variables). |
| ``WEBSITE_PRIMARY_LOCALE `…` is not an active language`` | Set one of the languages the message lists, or mark yours active as shown under [Website languages](languages.md#website-languages). |
| The page is blank or has no styles, and the server log says ``unable to read the Vite manifest; run `npm run build` or `npm run dev` `` | Run `npm ci` and `npm run build` from the project root. |
| The page is blank or has no styles, and the server log has no such message | If `public/hot` remains from a stopped Vite dev server, remove that stale file. |
