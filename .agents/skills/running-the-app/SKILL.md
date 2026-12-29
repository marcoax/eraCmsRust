---
name: running-the-app
description: Start eraCmsRust locally, log in to its admin, and open eraCms PHP beside it for comparison. Use when a change must be seen in the running app or checked in the browser.
---

# Running the app

## Start it

Run from the repo root, in the background:

```shell
npm run build
APP_URL=http://127.0.0.1:8010 SERVER_PORT=8010 cargo run > storage/logs/server.log 2>&1
```

- **Port 8010, never 8000.** A service worker left on `localhost:8000` by another project intercepts every request on that origin, and admin navigations hang with the progress bar stuck. Environment variables override `.env`, so these values work whatever `.env` says; `APP_URL` must carry the same port, or the page preview links to the wrong address.
- **Open `127.0.0.1`, not `localhost`.** Cookies ignore the port, so on `localhost` this server and the maintainer's app on port 8000 overwrite each other's session and log you out.
- **The log** goes to `storage/logs/server.log` (ignored by git). The server is ready when it prints `Server running at`; read the log for request errors instead of probing.
- **Assets** come from `public/build`, so run `npm run build` again after changing `resources/`. A `public/hot` file left by `npm run dev:vite` makes the server load assets from the Vite dev server instead: delete it when that server is not running.
- Do not read `.env`; it may hold secrets. To run against another database, set `DATABASE_URL` on the command line the same way.

Emails, such as the admin password reset link, are queued: run `cargo run -- queue:work` with the same variables for them to leave. The default `log` mailer writes them to the log.

Stop the server by its task or process id when done.

## Prepare the database

On an empty database, install the site, then create the development logins. The installer asks for a profile (Skeleton or Dummy, which adds sample content), the functions to turn on, the Admin Path and the First Administrator's details, so it needs a terminal. It writes the answers to `.env`, and asks for the website languages and the database first when `DATABASE_URL` is blank there and not set on the command line:

```shell
cargo run -- eracms:install
APP_ENV=local cargo run -- eracms:create-dev-users
```

`eracms:install --force` **deletes every table and view, with all the data,** of the configured database first, without confirmation (`docs/installation.md`, "Configuration", gives the exact scope on PostgreSQL): never run it on a database whose data matters. `eracms:create-dev-users` is safe to run again: it creates only the missing accounts.

For a **disposable database**, the same steps run without a terminal. Keep the two variables on every later command, the server included:

```shell
export APP_ENV=local DATABASE_URL="sqlite://$(mktemp -d)/review.sqlite?mode=rwc"
cargo run -- migrate && cargo run -- db:seed && cargo run -- db:seed dummy
expect -c 'set timeout 60
spawn cargo run -- eracms:create-admin
foreach {prompt answer} {"First name" Review "Last name" Admin "Email" review@example.test "Password" Review-Pass-2026 "Confirm" Review-Pass-2026} { expect $prompt; send "$answer\r" }
expect eof'
cargo run -- eracms:create-dev-users
```

SQLite orders NULL as MySQL does, so check the order of nullable columns on PostgreSQL. The local server needs the host and the user on every command, since no role has the macOS user's name:

```shell
createdb -h 127.0.0.1 -U postgres eracms_review
export APP_ENV=local DATABASE_URL="postgres://postgres@127.0.0.1/eracms_review"
```

Prepare it with the commands above, and remove it when done with `dropdb -h 127.0.0.1 -U postgres eracms_review`.

## Log in to the admin

- Admin: <http://127.0.0.1:8010/admin-era> (the Admin Path is `ERACMS_ADMIN_PATH`, `admin-era` unless `.env` sets another)
- One login per role, all with the password `password`: `admin@example.com` (su), `operator@example.com` (admin), `user@example.com` (user), `guest@example.com` (Guest)

## Compare with eraCms PHP

The PHP app runs under Laravel Valet at <https://eracmsphp.test>, its admin at <https://eracmsphp.test/admin-era>. Its login is the maintainer's own and is not in either repo: ask for it, or compare the screens a guest can see. `docs/agents/php-parity.md` maps each area to its PHP source.

## Check in the browser

Prefer structural reads to screenshots: the accessibility tree, the page text, or a script that queries the element or its state (for the rich text editor, `document.querySelector('.ck-editor__editable').ckeditorInstance.getData()`). Take a screenshot only for the final visual result or a side-by-side with PHP, at reduced scale (about 0.5).

The Chrome extension's mouse and keyboard events may never reach the page. After the first click without effect, act through the DOM instead (`element.click()`, `form.requestSubmit()`, the native value setter plus `input` and `change` events) and say so in the report.
