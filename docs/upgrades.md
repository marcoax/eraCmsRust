# Upgrades

## Upgrade existing Article paths

Back up the database and stop the website and workers before upgrading from flat Article URLs. With the new code and the site's database configuration, run these commands in order.

```sh
cargo run -- migrate --force
cargo run -- eracms:backfill-article-parents
```

The migration scopes slug uniqueness to each locale and parent. The second command copies the parent to every existing translation of a nested Article. It is safe to repeat and should report zero updates on a second run. Keep the site offline until both commands succeed. Check the new paths before updating external links. Old flat addresses have no redirects. Fresh installs need no backfill.
