---
name: running-the-app
description: Start eraCmsRust locally, log in to its admin, and open eraCms PHP beside it for comparison. Use when a change must be seen in the running app or checked in the browser.
---

# Running the app

## Start it

Run from the repo root, in the background:

```shell
npm run build
APP_URL=http://localhost:8010 SERVER_PORT=8010 cargo run > storage/logs/server.log 2>&1
```

- **Port 8010, never 8000.** A service worker left on `localhost:8000` by another project intercepts every request on that origin, and admin navigations hang with the progress bar stuck. Environment variables override `.env`, so these values work whatever `.env` says; `APP_URL` must carry the same port, or the page preview links to the wrong address.
- **The log** goes to `storage/logs/server.log` (ignored by git). The server is ready when it prints `Server running at`; read the log for request errors instead of probing.
- **Assets** come from `public/build`, so run `npm run build` again after changing `resources/`. A `public/hot` file left by `npm run dev:vite` makes the server load assets from the Vite dev server instead: delete it when that server is not running.
- Do not read `.env`; it may hold secrets. To run against another database, set `DATABASE_URL` on the command line the same way.

Stop the server by its task or process id when done.

## Prepare the database

On an empty database, install the site, then create the development logins. The installer asks for a profile (Skeleton or Dummy, which adds sample content) and for the First Administrator's details, so it needs a terminal:

```shell
cargo run -- eracms:install
APP_ENV=local cargo run -- eracms:create-dev-users
```

`eracms:install --force` **deletes every table and view, with all the data,** of the configured database first, without confirmation (README, "Installing eraCms", gives the exact scope on PostgreSQL): never run it on a database whose data matters. `eracms:create-dev-users` is safe to run again: it creates only the missing accounts.

## Log in to the admin

- Admin: <http://localhost:8010/admin-era> (the Admin Path is `ERACMS_ADMIN_PATH`, `admin-era` unless `.env` sets another)
- One login per role, all with the password `password`: `admin@example.com` (su), `operator@example.com` (admin), `user@example.com` (user), `guest@example.com` (Guest)

## Compare with eraCms PHP

The PHP app runs under Laravel Valet at <https://eracmsphp.test>, its admin at <https://eracmsphp.test/admin-era>. Its login is the maintainer's own and is not in either repo: ask for it, or compare the screens a guest can see. `docs/agents/php-parity.md` maps each area to its PHP source.

## Check in the browser

Prefer structural reads to screenshots: the accessibility tree, the page text, or a script that queries the element or its state (for the rich text editor, `document.querySelector('.ck-editor__editable').ckeditorInstance.getData()`). Take a screenshot only for the final visual result or a side-by-side with PHP, at reduced scale (about 0.5).
