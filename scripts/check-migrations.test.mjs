import { describe, expect, it } from 'vitest';
import { violations } from './check-migrations.mjs';

const migration = (body, imports = 'use laravel::db::{self, Transaction};') =>
    `${imports}\npub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {\n${body}\n}`;

describe('schema-only migrations', () => {
    it.each([
        ['a framework table macro', 'laravel::cache::tables!();'],
        [
            'defaults, checks, indexes and foreign key actions',
            migration(
                `tx.schema().create("posts", |table| {
                    table.foreign_id("user_id").constrained().cascade_on_delete();
                    table.date("day").default(db::raw!("current_date"));
                    table.integer("sort").default(0);
                    table.check("posts_sort", col("sort").ge(0));
                    table.string("slug").unique();
                }).await`,
                'use laravel::db::{self, Transaction, col};',
            ),
        ],
        [
            'a branch on the driver and the existing schema',
            migration(
                `if tx.driver() == Driver::Postgres && !tx.schema().has_table("posts").await? {
                    tx
                        .schema().ensure_vector_extension().await?;
                }
                Ok(())`,
                'use laravel::db::{Driver, Transaction};',
            ),
        ],
        [
            'a migration outside a transaction',
            `use laravel::db::Connection;
            pub async fn migrate(db: &Connection) -> laravel::Result<()> {
                db.schema().alter("posts", |table| { table.index("slug").online(); }).await
            }`,
        ],
        [
            'data access named only in comments and strings',
            migration(`// db::query!("DELETE FROM posts")
                /* Role::query() */
                tx.schema().alter("posts", |table| { table.string("note").default("Role::all() // x"); }).await`),
        ],
        [
            'a partial index the schema builder cannot declare',
            migration(
                `tx.query(AssertSqlSafe("CREATE UNIQUE INDEX posts_slug ON posts (slug) WHERE parent_id IS NULL"))
                    .statement()
                    .await`,
                'use laravel::db::{AssertSqlSafe, Transaction};',
            ),
        ],
    ])('allows %s', (_, source) => {
        expect(violations(source)).toEqual([]);
    });

    it.each([
        ['an insert', migration(`db::query!("INSERT INTO roles (name) VALUES ('su')").insert().await?; Ok(())`)],
        [
            'an update of no rows',
            migration('db::query!("UPDATE roles SET level = 1 WHERE 1 = 0").update().await?; Ok(())'),
        ],
        ['a read', migration('let count = db::table("roles").count().await?; Ok(())')],
        ['raw SQL on the connection', migration('tx.query("DELETE FROM roles").statement().await?; Ok(())')],
        ['a model', migration('Role::query().delete().await?; Ok(())', 'use app::models::Role;')],
        ['a model by its full path', migration('app::models::Role::query().delete().await?; Ok(())')],
        ['a helper given the connection', migration('fill_roles(tx).await')],
        ['an imported helper', migration('roles().await', 'use app::seeders::roles;')],
        [
            'a renamed import',
            migration('run!("DELETE FROM roles").await', 'use laravel::db::{Transaction, query as run};'),
        ],
        ['a glob import', migration('table("roles").delete().await', 'use laravel::db::*;')],
        ['an included file', migration('include!("roles.rs")')],
        ['another module', 'mod roles;\nlaravel::cache::tables!();'],
    ])('refuses %s', (_, source) => {
        expect(violations(source)).not.toEqual([]);
    });
});

describe('raw statements', () => {
    it.each([
        '"UPDATE posts SET slug = 1"',
        '"UPDATE posts SET slug = 1",',
        'r#"UPDATE posts SET slug = 1"#',
        '"CREATE INDEX posts_slug ON posts (slug); DELETE FROM posts"',
    ])('refuses a write passed as raw SQL with %s', (sql) => {
        const source = migration(
            `tx.query(AssertSqlSafe(${sql})).statement().await`,
            'use laravel::db::{AssertSqlSafe, Transaction};',
        );

        expect(violations(source)).not.toEqual([]);
    });
});
