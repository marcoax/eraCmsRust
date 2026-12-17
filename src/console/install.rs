use laravel::console::{Console, command};
use laravel::db::{self, AssertSqlSafe, Driver};

use super::create_admin::create_first_administrator;
use crate::seeders;

const SKELETON: &str = "Skeleton";
const DUMMY: &str = "Dummy";

const POPULATED: &str = "The database is not empty, so nothing was changed. \
     Install on an empty database, or pass --force to DELETE everything in it and reinstall.";
const ADMINISTRATOR_MISSING: &str = "The installation is not finished: there is no First Administrator. \
     Run `laravel eracms:create-admin` to finish it.";

/// Install eraCms on an empty database. With --force, DELETE everything in the database first.
#[command("eracms:install")]
async fn install(
    /// DELETE every table of the configured database, with all its data and without confirmation, then install.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if laravel::config().app.env.is_production() {
        console.error("eracms:install cannot run in production, not even with --force.");
        return Ok(1);
    }

    if !force {
        match database_is_empty().await {
            Ok(true) => {}
            Ok(false) => {
                console.error(POPULATED);
                return Ok(1);
            }
            Err(error) => {
                console.error(format!(
                    "Cannot verify that the database is empty, so nothing was changed: {error:#}"
                ));
                return Ok(1);
            }
        }
    }

    let profile = console
        .choice("Which profile do you want to install?", [SKELETON, DUMMY])
        .default(SKELETON)
        .await?;

    if force {
        console.step("Deleting the database contents...");
        drop_tables_and_views().await?;
    }
    console.step("Running the migrations...");
    db::migrate().await?;
    console.step(format!("Seeding the {profile} profile..."));
    db::transaction(async |_| {
        if profile == DUMMY {
            seeders::dummy().await
        } else {
            seeders::skeleton().await
        }
    })
    .await?;

    console.step("Creating the First Administrator...");
    let administrator = create_first_administrator(console).await;
    if !matches!(administrator, Ok(0)) {
        console.error(ADMINISTRATOR_MISSING);
        return administrator;
    }

    console.success("eraCms installed.");
    Ok(0)
}

/// On PostgreSQL, counts every schema: the connection's own search path would hide the tables outside it.
async fn database_is_empty() -> laravel::Result<bool> {
    let connection = db::default_connection()?;
    if connection.driver() != Driver::Postgres {
        return Ok(connection.schema().tables().await?.is_empty() && connection.schema().views().await?.is_empty());
    }

    let found = db::query!(
        "SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
         WHERE c.relkind IN ('r', 'p', 'f', 'm', 'v')
         AND n.nspname <> 'information_schema' AND n.nspname NOT LIKE 'pg\\_%' LIMIT 1"
    )
    .select()
    .await?;
    Ok(found.is_empty())
}

/// Drops what `migrate:fresh` does among tables and views: the framework has no public call for it. On PostgreSQL it
/// stays within the search path and leaves what an extension owns.
async fn drop_tables_and_views() -> laravel::Result<()> {
    let connection = db::default_connection()?;
    if connection.driver() == Driver::Postgres {
        return db::transaction(async |_| {
            let drops = db::query!(
                "SELECT format('DROP %s IF EXISTS %I.%I CASCADE',
                     CASE c.relkind WHEN 'm' THEN 'MATERIALIZED VIEW' WHEN 'v' THEN 'VIEW'
                         WHEN 'f' THEN 'FOREIGN TABLE' ELSE 'TABLE' END,
                     n.nspname, c.relname) AS statement
                 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                 WHERE c.relkind IN ('r', 'p', 'f', 'm', 'v') AND n.nspname = ANY (current_schemas(false))
                 AND NOT EXISTS (SELECT 1 FROM pg_depend d
                     WHERE d.classid = 'pg_class'::regclass AND d.objid = c.oid AND d.deptype = 'e')"
            )
            .select()
            .await?;
            for drop in &drops {
                let statement: String = drop.try_get("statement")?;
                connection.query(AssertSqlSafe(statement)).statement().await?;
            }
            Ok(())
        })
        .await;
    }

    connection
        .schema()
        .without_foreign_key_constraints(async |_| {
            for view in connection.schema().views().await? {
                let name = view.name.replace('"', "\"\"");
                connection
                    .query(AssertSqlSafe(format!("DROP VIEW \"{name}\"")))
                    .statement()
                    .await?;
            }
            for table in connection.schema().tables().await? {
                connection.schema().drop(table.name).await?;
            }
            Ok(())
        })
        .await
}
