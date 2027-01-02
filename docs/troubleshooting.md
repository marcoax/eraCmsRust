# Troubleshooting

Problems you can meet while [installing eraCmsRust](installation.md) or starting it.

| Message shown | What to do |
| --- | --- |
| `command not found: cargo` or `command not found: npm` | Install the missing tool from the [requirements](installation.md#requirements) and reopen the terminal. The exact wording depends on your shell. |
| `The connection failed: check the host, the port and that PostgreSQL is running.` | Start PostgreSQL and check the host and port with `pg_isready`. The installer stops after three failed attempts. |
| `The database is not empty, so nothing was changed.` | Use a separate, empty database. If you already installed and only need the First Administrator, run `cargo run -- eracms:create-admin`. |
| `The password field must contain at least one number.` | After the installer has seeded the database, run `cargo run -- eracms:create-admin` and choose a password that meets the [password rules](installation.md#installer-questions). |
| ``failed to serve on `127.0.0.1:8000`: Address already in use`` | Stop the other process, or give eraCmsRust a different port: answer the installer's Server port question with it, or change `.env` as shown under [Configuration](configuration.md#environment-variables). |
| ``WEBSITE_PRIMARY_LOCALE `…` is not an active language`` | Set one of the languages the message lists, or mark yours active as shown under [Website languages](languages.md#website-languages). |
| The page is blank or has no styles, and the server log says ``unable to read the Vite manifest; run `npm run build` or `npm run dev` `` | Run `npm ci` and `npm run build` from the project root. |
| The page is blank or has no styles, and the server log has no such message | If `public/hot` remains from a stopped Vite dev server, remove that stale file. |
