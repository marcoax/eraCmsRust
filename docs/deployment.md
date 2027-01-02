# Deployment

## Before deploying

The site is prepared locally and transferred with its database, so its accounts go with it. In this order:

1. Prepare the site locally: content, Admin Users, passwords.
2. Delete the development accounts: `cargo run -- eracms:remove-dev-users` lists every Admin User and website user. Select the ones to delete, then confirm. At least one active superuser must remain.
3. Run the diagnostic: `cargo run -- eracms:check-dev-users`. It exits with an error while any account, whatever its email, still uses the public development password. A development address alone is only a warning. It changes nothing.
4. When it passes, transfer the site with its database and `storage/app/media`. Besides `public/`, `resources/views/` and `storage/`, the server needs `lang/` in the application's directory: the binary reads it when it starts, and without it the framework's validation messages are in English. Restart the server after a change to `lang/`.

For a live site, set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the final HTTPS URL. Build the browser assets with `npm ci` and `npm run build`, and the server executable with `cargo build --release`. Deploy the executable with the built assets under `public/` and the files listed above. Keep `.env` private and ensure the runtime can write to `storage/`. For queued mail, run the executable with `queue:work` in the same environment.

To update a site that is already running, see [Upgrades](upgrades.md).
