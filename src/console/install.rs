use laravel::console::{Console, command};
use laravel::db::{self, AssertSqlSafe, Driver};

use super::create_admin::create_first_administrator;
use crate::seeders;

const SKELETON: &str = "Skeleton";
const DUMMY: &str = "Dummy";

const POPULATED: &str = "The database is not empty, so nothing was changed. \
     Install on an empty database, or pass --force to DELETE its tables, views and data and reinstall.";
const ADMINISTRATOR_MISSING: &str = "The installation is not finished: there is no First Administrator. \
     Run `laravel eracms:create-admin` to finish it.";

/// Install eraCms on an empty database. With --force, DELETE its tables, views and data first.
#[command("eracms:install")]
async fn install(
    /// DELETE every table and view of the configured database, with all the data and without confirmation, then
    /// install. On PostgreSQL: those on the connection's search path, and what depends on them in any other schema.
    /// What an extension owns stays.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if laravel::config().app.env.is_production() {
        console.error("eracms:install cannot run in production, not even with --force.");
        return Ok(1);
    }

    if !force && !verify_empty(console).await {
        return Ok(1);
    }

    let profile = console
        .choice("Which profile do you want to install?", [SKELETON, DUMMY])
        .default(SKELETON)
        .await?;

    if force {
        console.step("Deleting the tables and views...");
        drop_tables_and_views().await?;
    } else if !verify_empty(console).await {
        // The prompt may have stayed open while something else filled the database...
        return Ok(1);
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

/// Reports why the installation cannot go on when the database is not empty, or cannot be read.
async fn verify_empty(console: &mut Console) -> bool {
    match database_is_empty().await {
        Ok(true) => true,
        Ok(false) => {
            console.error(POPULATED);
            false
        }
        Err(error) => {
            console.error(format!(
                "Cannot verify that the database is empty, so nothing was changed: {error:#}"
            ));
            false
        }
    }
}

/// On PostgreSQL, counts every schema: the connection's own search path would hide the tables outside it.
async fn database_is_empty() -> laravel::Result<bool> {
    let connection = db::default_connection()?;
    // A read replica may lag behind and still look empty...
    connection.use_write_connection_when_reading(true);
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

/// Drops what `migrate:fresh` does among tables and views: the framework has no public call for it.
///
/// On PostgreSQL it picks the tables and views on the search path, except those an extension owns. `CASCADE` then takes
/// whatever depends on them in any schema too, such as a view elsewhere: it cannot outlive its table.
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
            let views = connection.schema().views().await?.into_iter();
            let tables = connection.schema().tables().await?.into_iter();
            let drops = views
                .map(|view| ("VIEW", view.name))
                .chain(tables.map(|table| ("TABLE", table.name)));
            for (kind, name) in drops {
                // Quoted here because `schema().drop` would read a dot in the name as a schema separator...
                let name = name.replace('"', "\"\"");
                connection
                    .query(AssertSqlSafe(format!("DROP {kind} \"{name}\"")))
                    .statement()
                    .await?;
            }
            Ok(())
        })
        .await
}
