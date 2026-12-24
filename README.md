<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Installing eraCms

Clone the repository, then run the installer from its directory:

```shell
git clone https://github.com/marcoax/eraCmsRust.git
cd eraCmsRust
laravel eracms:install
```

The installer:

1. Creates `.env` from `.env.example` when it is missing, and fills a blank `APP_KEY`. An existing `.env` keeps its other lines.
2. Asks for the database, when `.env` was missing or has a blank `DATABASE_URL`: SQLite (the file `storage/app/database.sqlite`) or PostgreSQL, whose missing database it offers to create. After three failed connections it stops.
3. Asks for a profile, whether to turn on the newsletter subscription and the contact form, and for the Admin Path.
4. Runs the migrations, seeds the profile, asks for the details of the First Administrator and prints the addresses of the website and of the admin.

The choices take effect at the next start of the server. A variable set in the server's environment wins over `.env`, so the installer reports it and saves no answer it would override. To use a database that the questions do not cover, set `DATABASE_URL` in `.env` before running the installer.

| Profile | Content |
| --- | --- |
| Skeleton (default) | The built-in roles, the Countries, the gallery categories, the Settings of the website footer and an unpublished Home Article. Visitors see a "coming soon" notice until you publish it in the admin. |
| Dummy | The same, with the Home filled in and published, plus connected sample pages, images, documents and an Example, for trying the features out. |

If the First Administrator's details are refused, finish with `laravel eracms:create-admin`. The command needs an installed database: on one that was only migrated, it stops because the built-in roles are missing.

The installer never runs in production, and the seeders refuse it too: prepare the site locally, then deploy it with its database. Elsewhere it refuses a database that holds anything, or that it cannot read.

> [!CAUTION]
> `laravel eracms:install --force` **deletes every table and view, with all the data,** of the configured database, without confirmation, and installs from scratch. On PostgreSQL it deletes those in the schemas on the connection's search path, and with them whatever depends on them in any other schema, such as a view; the other tables of those schemas stay, and so does what an extension owns. Uploaded files under `storage/app/media` stay on disk. Check `DATABASE_URL` before you run it.

### Local development

After installing, with `APP_ENV=local`, create one login per role and a website user:

```shell
laravel eracms:create-dev-users
```

| Email | Kind | Role |
| --- | --- | --- |
| admin@example.com | Admin User | su |
| operator@example.com | Admin User | admin |
| user@example.com | Admin User | user |
| guest@example.com | Admin User | Guest |
| test@example.com | Website user | none |

Their password is `password`, which is public. Running the command again creates only the missing accounts and never changes an existing one.

A schema change made to an existing migration, or a switch between profiles, needs a fresh database: `laravel eracms:install --force`, which deletes the data, then `laravel eracms:create-dev-users`. `laravel db:seed` adds the missing Skeleton records to a migrated database, and no account.

### Before deploying

The site is prepared locally and transferred with its database, so its accounts go with it. In this order:

1. Prepare the site locally: content, Admin Users, passwords.
2. Delete the development accounts: `laravel eracms:remove-dev-users` lists every Admin User and website user. Select the ones to delete, then confirm. At least one active superuser must remain.
3. Run the diagnostic: `laravel eracms:check-dev-users`. It exits with an error while any account, whatever its email, still uses the public development password. A development address alone is only a warning. It changes nothing.
4. When it passes, transfer the site with its database and `storage/app/media`. Besides `public/`, `resources/views/` and `storage/`, the server needs `lang/` in the application's directory: the binary reads it when it starts, and without it the framework's validation messages are in English. Restart the server after a change to `lang/`.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
