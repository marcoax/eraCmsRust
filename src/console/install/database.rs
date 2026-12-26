//! The database question of `eracms:install`: ask, test the connection, create a missing database.

use std::path::Path;

use laravel::config::database::ConnectionConfig;
use laravel::console::Console;
use laravel::db::{AssertSqlSafe, Connection, DatabaseError, DatabaseManager};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use super::environment::Installation;

const SQLITE: &str = "SQLite";
const POSTGRES: &str = "PostgreSQL";
const SQLITE_FILE: &str = "storage/app/database.sqlite";
const ATTEMPTS: u8 = 3;

struct Server {
    host: String,
    port: u16,
    database: String,
    user: String,
    password: String,
}

impl Server {
    fn url(&self, database: &str) -> String {
        let encode = |value: &str| utf8_percent_encode(value, NON_ALPHANUMERIC).to_string();
        let password = if self.password.is_empty() {
            String::new()
        } else {
            format!(":{}", encode(&self.password))
        };
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        format!(
            "postgres://{}{password}@{host}:{}/{}",
            encode(&self.user),
            self.port,
            encode(database)
        )
    }
}

/// Asks for the database and saves it once it connects. `false` when nothing was saved, for a reason already reported.
pub(super) async fn configure(
    console: &mut Console,
    installation: &Installation,
    manager: &DatabaseManager,
) -> laravel::Result<bool> {
    let mut server = Server {
        host: "127.0.0.1".to_owned(),
        port: 5432,
        database: "eracms".to_owned(),
        user: "postgres".to_owned(),
        password: String::new(),
    };
    let mut driver = SQLITE;

    for _ in 0..ATTEMPTS {
        driver = if console
            .choice("Which database do you want to use?", [SQLITE, POSTGRES])
            .default(driver)
            .await?
            == POSTGRES
        {
            POSTGRES
        } else {
            SQLITE
        };
        let (connection, url) = if driver == SQLITE {
            ("sqlite", format!("sqlite://{SQLITE_FILE}?mode=rwc"))
        } else {
            if !ask_server(console, &mut server).await? {
                continue;
            }
            ("postgres", server.url(&server.database))
        };

        let answers = [("DB_CONNECTION", connection.to_owned()), ("DATABASE_URL", url.clone())];
        let overriding = installation.overriding(&answers);
        if !overriding.is_empty() {
            report_overriding(console, &overriding);
            return Ok(false);
        }
        if installation
            .env()?
            .get::<String>("DB_WRITE_URL")
            .is_some_and(|writer| writer != url)
        {
            console.error(
                "DB_WRITE_URL sets a different database for writes. Clear it before running `eracms:install` again.",
            );
            return Ok(false);
        }

        let connects = if driver == SQLITE {
            test_sqlite(console, installation.directory(), manager).await?
        } else {
            match test(manager, &url).await {
                Ok(()) => true,
                Err(error) if is_missing_database(&error) => {
                    return create(console, manager, &server, installation, &answers).await;
                }
                Err(error) => {
                    console.error(describe(&error));
                    false
                }
            }
        };
        if connects {
            installation.write(&answers)?;
            return Ok(true);
        }
    }

    console.error("The database connection failed every time, so nothing was installed.");
    Ok(false)
}

pub(super) fn report_overriding(console: &mut Console, variables: &[&str]) {
    console.error(format!(
        "The server sets {}, which wins over `.env`: the answer would be ignored. Unset it, or give it the value \
         you want, then run `eracms:install` again.",
        variables.join(", ")
    ));
}

async fn ask_server(console: &mut Console, server: &mut Server) -> laravel::Result<bool> {
    server.host = console
        .ask("Database host")
        .default(&server.host)
        .await?
        .trim()
        .to_owned();
    let port = console.ask("Database port").default(server.port.to_string()).await?;
    server.database = console
        .ask("Database name")
        .default(&server.database)
        .await?
        .trim()
        .to_owned();
    server.user = console
        .ask("Database user")
        .default(&server.user)
        .await?
        .trim()
        .to_owned();
    server.password = console.password("Database password").await?;

    let host_is_valid = !server.host.is_empty()
        && server
            .host
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || ".-_:".contains(character));
    match port.trim().parse() {
        Ok(port) if port > 0 && host_is_valid && !server.database.is_empty() => {
            server.port = port;
            Ok(true)
        }
        _ => {
            console.error("Give a host name or address, a port from 1 to 65535 and a database name.");
            Ok(false)
        }
    }
}

/// The URL saved in `.env` is relative to the directory of the installation, so the test opens the file there.
async fn test_sqlite(console: &mut Console, directory: &Path, manager: &DatabaseManager) -> laravel::Result<bool> {
    let file = directory.join(SQLITE_FILE);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match test(manager, &format!("sqlite://{}?mode=rwc", file.display())).await {
        Ok(()) => Ok(true),
        Err(error) => {
            console.error(format!("The connection failed: {error:#}"));
            Ok(false)
        }
    }
}

fn open(manager: &DatabaseManager, url: &str) -> laravel::Result<Connection> {
    let mut configuration = ConnectionConfig::new(url);
    configuration.max_connections = 1;
    manager.connect(configuration)
}

async fn test(manager: &DatabaseManager, url: &str) -> laravel::Result<()> {
    let connection = open(manager, url)?;
    let tested = connection.query("SELECT 1").select().await.map(drop);
    connection.close().await;
    tested
}

fn server_code(error: &laravel::Error) -> Option<&str> {
    error
        .downcast_ref::<DatabaseError>()?
        .as_server_error()?
        .code
        .as_deref()
}

fn is_missing_database(error: &laravel::Error) -> bool {
    server_code(error) == Some("3D000")
}

/// Fixed descriptions: a driver's own message could repeat the connection URL, password included.
fn describe(error: &laravel::Error) -> String {
    match server_code(error) {
        Some("28P01" | "28000") => "The connection failed: the server rejected the user or password.".to_owned(),
        Some(code) => format!("The connection failed: the server refused it with error {code}."),
        None => "The connection failed: check the host, the port and that PostgreSQL is running.".to_owned(),
    }
}

async fn create(
    console: &mut Console,
    manager: &DatabaseManager,
    server: &Server,
    installation: &Installation,
    answers: &[(&str, String)],
) -> laravel::Result<bool> {
    let name = &server.database;
    if !console
        .confirm(format!("The database `{name}` does not exist. Create it?"))
        .default(true)
        .await?
    {
        console.error("Create the database, then run `eracms:install` again.");
        return Ok(false);
    }

    let maintenance = open(manager, &server.url("postgres"))?;
    let created = maintenance
        .query(AssertSqlSafe(format!(
            "CREATE DATABASE \"{}\"",
            name.replace('"', "\"\"")
        )))
        .statement()
        .await
        .map(drop);
    maintenance.close().await;
    let connected = match created {
        Ok(()) => test(manager, &server.url(name)).await,
        Err(error) => Err(error),
    };
    if let Err(error) = connected {
        console.error(format!(
            "The database `{name}` could not be created. {}",
            describe(&error)
        ));
        return Ok(false);
    }

    console.success(format!("Database `{name}` created."));
    installation.write(answers)?;
    Ok(true)
}
