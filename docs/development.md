# Local development

[Documentation](README.md) · [Installation](installation.md) · [Deployment](deployment.md)

## Start the development server

After [installation](installation.md#install-from-a-fresh-clone), run this command from the project directory.

```sh
npm run dev
```

This starts the server, a queue worker and Vite. The server restarts when Rust code or `.env` changes. Vite updates the browser when the frontend changes. The worker sends queued emails. Running `cargo run` alone leaves those emails in the queue.

## Laravel CLI

If you prefer the Laravel CLI, `laravel dev` starts the same three processes.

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

The CLI also runs the application's commands: `laravel eracms:install` is the same as `cargo run -- eracms:install`.

## Test accounts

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

Before deploying, [remove the test accounts and check for the public password](deployment.md#before-deploying).

## Reset a local database

Read the [data deletion warning](installation.md#configuration) before resetting a database.

A schema change made to an existing migration, or a switch between profiles, needs a fresh database: `cargo run -- eracms:install --force`, which deletes the data, then `cargo run -- eracms:create-dev-users`. `cargo run -- db:seed` adds the missing Skeleton records to a migrated database, and no account.
