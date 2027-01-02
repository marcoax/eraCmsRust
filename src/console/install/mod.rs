mod database;
mod environment;
mod server_port;
mod website_languages;

use laravel::config::Env;
use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::db::{self, AssertSqlSafe, DatabaseManager, Driver};

pub use self::environment::Installation;

use super::create_admin::create_first_administrator;
use crate::config::admin_path::{AdminPath, Prefix};
use crate::config::capabilities::Capabilities;
use crate::seeders;

const SKELETON: &str = "Skeleton";
const DUMMY: &str = "Dummy";

const POPULATED: &str = "The database is not empty, so nothing was changed. \
     Install on an empty database, or pass --force to DELETE its tables, views and data and reinstall.";
const ADMINISTRATOR_MISSING: &str = "The installation is not finished: there is no First Administrator. \
     Run `laravel eracms:create-admin` to finish it.";

/// What the operator chose besides the database, saved in `.env`.
struct Choices {
    newsletter: bool,
    contact_form: bool,
    admin_path: Prefix,
    server_port: u16,
    app_name: Option<String>,
    /// Only when `APP_URL` has to follow the port.
    app_url: Option<String>,
}

impl Choices {
    fn variables(&self) -> Vec<(&'static str, String)> {
        let mut variables = vec![
            ("ERACMS_NEWSLETTER", self.newsletter.to_string()),
            ("ERACMS_CONTACT_FORM", self.contact_form.to_string()),
            ("ERACMS_ADMIN_PATH", self.admin_path.to_string()),
            ("SERVER_PORT", self.server_port.to_string()),
        ];
        variables.extend(self.app_url.clone().map(|url| ("APP_URL", url)));
        variables.extend(self.app_name.clone().map(|name| ("APP_NAME", name)));
        variables
    }
}

/// Install eraCmsRust on an empty database. With --force, DELETE its tables, views and data first.
#[command("eracms:install")]
async fn install(
    /// DELETE every table and view of the configured database, with all the data and without confirmation, then
    /// install. On PostgreSQL: those on the connection's search path, and what depends on them in any other schema.
    /// What an extension owns stays.
    #[arg(long)]
    force: bool,
    console: &mut Console,
    installation: Inject<Installation>,
    manager: Inject<DatabaseManager>,
) -> laravel::Result<u8> {
    let new_environment = !installation.has_environment_file();
    // Without `.env` the framework assumes production, so only a declared one can refuse then.
    if installation.declares_production()? || (!new_environment && laravel::config().app.env.is_production()) {
        console.error("eracms:install cannot run in production, not even with --force.");
        return Ok(1);
    }

    if new_environment {
        installation.create_environment_file()?;
        console.success("`.env` created from `.env.example`.");
    }
    let new_key = !new_environment && installation.fill_application_key()?;

    let url = installation.variables()?.remove("DATABASE_URL").unwrap_or_default();
    let new_database = new_environment || url.trim().is_empty();
    // The languages come first: a run stopped after the database is saved would not ask for them again.
    if new_database
        && !(website_languages::configure(console, &installation).await?
            && database::configure(console, &installation, &manager).await?)
    {
        return Ok(1);
    }
    // The configuration is read once, at startup.
    if new_environment || new_key || new_database {
        return installation.restart();
    }

    if !force && !verify_empty(console).await {
        return Ok(1);
    }

    let profile = console
        .choice("Which profile do you want to install?", [SKELETON, DUMMY])
        .default(SKELETON)
        .await?;
    let choices = ask_choices(console, &installation).await?;
    let answers = choices.variables();
    let overriding = installation.overriding(&answers);
    if !overriding.is_empty() {
        database::report_overriding(console, &overriding);
        return Ok(1);
    }

    // The prompts may have stayed open while something else filled the database...
    if !force && !verify_empty(console).await {
        return Ok(1);
    }
    installation.write(&answers)?;
    if force {
        console.step("Deleting the tables and views...");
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

    console.success("eraCmsRust installed.");
    let url = installation
        .variables()?
        .remove("APP_URL")
        .unwrap_or_else(|| laravel::config().app.url.clone());
    let url = url.trim_end_matches('/');
    console.info(format!("Website: {url}"));
    console.info(format!("Admin: {url}/{}", choices.admin_path));
    Ok(0)
}

/// Proposes what the application would read now.
async fn ask_choices(console: &mut Console, installation: &Installation) -> laravel::Result<Choices> {
    let env = installation.env()?;
    let capabilities = Capabilities::from_env(&env);
    let newsletter = console
        .confirm("Turn on the newsletter subscription?")
        .default(capabilities.newsletter)
        .await?;
    let contact_form = console
        .confirm("Turn on the contact form?")
        .default(capabilities.contact_form)
        .await?;

    let admin_path = ask_admin_path(console, &env).await?;
    let server_port = ask_server_port(console, &env).await?;
    let app_name = ask_app_name(console, installation, &env).await?;
    let app_url = env
        .get::<String>("APP_URL")
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| "http://localhost".to_owned());

    Ok(Choices {
        newsletter,
        contact_form,
        admin_path,
        server_port,
        app_name,
        app_url: server_port::local_url_on(&app_url, server_port),
    })
}

async fn ask_admin_path(console: &mut Console, env: &Env) -> laravel::Result<Prefix> {
    let current = AdminPath::from_env(env).prefix;
    loop {
        let answer = console.ask("Admin Path").default(current.as_str()).await?;
        match answer.trim().parse() {
            Ok(admin_path) => return Ok(admin_path),
            Err(reason) => console.error(format!("`{answer}` cannot be the Admin Path: {reason}.")),
        }
    }
}

async fn ask_server_port(console: &mut Console, env: &Env) -> laravel::Result<u16> {
    let current = server_port::current(env).to_string();
    loop {
        let answer = console.ask("Server port").default(current.as_str()).await?;
        let Some(port) = server_port::parse(&answer) else {
            console.error(format!("`{answer}` is not a port: give a number from 1 to 65535."));
            continue;
        };
        if server_port::is_in_use(env, port) {
            console.warn(format!(
                "Port {port} is already in use. Unless this site's own server holds it, stop that process or \
                 change `SERVER_PORT` and `APP_URL` in `.env` before starting the server."
            ));
        }
        return Ok(port);
    }
}

async fn ask_app_name(
    console: &mut Console,
    installation: &Installation,
    env: &Env,
) -> laravel::Result<Option<String>> {
    if installation.is_set_by_process("APP_NAME") {
        let name = laravel::config::app::App::from_env(env).name;
        console.info(format!(
            "Application name: {name} (from APP_NAME in the process environment)"
        ));
        return Ok(None);
    }

    let configured = env.get::<String>("APP_NAME").filter(|name| !name.trim().is_empty());
    let current = configured.as_deref().unwrap_or("eraCmsRust");
    let answer = console.ask("Application name").default(current).await?;
    if answer == current || answer.trim().is_empty() {
        return Ok(configured.is_none().then(|| current.to_owned()));
    }
    Ok(Some(answer.trim().to_owned()))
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
