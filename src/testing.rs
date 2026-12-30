use laravel::Application;
use laravel::config::database::{ConnectionConfig, Database, Source};
use laravel::foundation::ApplicationBuilder;

use crate::config::website_locales::WebsiteLocales;
use crate::languages::languages;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    with_sections(crate::config::admin_list::SECTIONS)
}

pub fn with_sections(sections: &'static [&'static crate::admin_list::ListSection]) -> ApplicationBuilder {
    without_database(sections).refresh_database()
}

/// The active languages of a test application, whichever ones `resources/languages.json` marks.
const WEBSITE_LANGUAGES: &[&str] = &["en", "it"];

/// `builder` as if `resources/languages.json` marked only `codes` active. The last call wins.
pub fn with_active_languages(builder: ApplicationBuilder, codes: &'static [&'static str]) -> ApplicationBuilder {
    builder.with_config(move |config, env| {
        let active = languages()
            .iter()
            .filter(|language| codes.contains(&language.code.as_str()))
            .map(|language| language.code.clone())
            .collect();
        config.set(WebsiteLocales::from_env(env, active));
    })
}

/// Selects a declared filter by key when a test customizes a section.
pub const fn list_filter(section: &crate::admin_list::ListSection, key: &str) -> crate::admin_list::SearchField {
    let mut fields = section.search;
    while let Some((field, rest)) = fields.split_first() {
        if crate::config::admin_list::same(field.key(), key) {
            return *field;
        }
        fields = rest;
    }
    panic!("unknown list filter")
}

/// The connection to the server's own `postgres` database, to create and drop the one of `on_committed_database` from.
pub const SERVER_CONNECTION: &str = "server";

/// An application whose transactions really commit, for tests where two connections meet: under `configure` every
/// connection stays in a transaction the others cannot see into. The test creates `database` on the configured
/// PostgreSQL server, migrates it and drops it.
pub fn on_committed_database(database: &'static str) -> ApplicationBuilder {
    on_committed_database_with_sections(database, crate::config::admin_list::SECTIONS)
}

pub fn on_committed_database_with_sections(
    database: &'static str,
    sections: &'static [&'static crate::admin_list::ListSection],
) -> ApplicationBuilder {
    without_database(sections).with_config(move |config, _| {
        let connections = config.section_mut::<Database>();
        let Some(Source::Url(configured)) = connections.connections.get(&connections.default).map(|c| &c.source) else {
            panic!("the test database is configured by URL");
        };
        // The last `dbname` wins over the path and over any other `dbname` of the configured URL.
        let separator = if configured.contains('?') { '&' } else { '?' };
        let on = |name: &str| ConnectionConfig::new(format!("{configured}{separator}dbname={name}"));
        let (own, maintenance) = (on(database), on("postgres"));
        connections
            .add_connection(connections.default.clone(), own)
            .add_connection(SERVER_CONNECTION, maintenance);
    })
}

fn without_database(sections: &'static [&'static crate::admin_list::ListSection]) -> ApplicationBuilder {
    let builder = crate::app::configure_sections(crate::admin_list::Sections(sections));
    with_active_languages(builder, WEBSITE_LANGUAGES)
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("ERACMS_PLACEHOLDER_CONTENT", "false"),
            ("ERACMS_LANG_ENABLED", "true"),
            ("ERACMS_PASSWORD_MIN_LENGTH", "10"),
            ("ERACMS_TRUSTED_FORWARDED_HEADERS", ""),
            ("ERACMS_TRUSTED_PROXIES", ""),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            // Blank counts as unset: a leftover of the developer's `.env` would stop every test application.
            ("WEBSITE_LOCALES", ""),
            ("WEBSITE_PRIMARY_LOCALE", "en"),
            ("WORKFLOW_STORE", "memory"),
        ])
}

/// An application in `environment` on an empty in-memory database, for commands that depend on either: the database
/// helpers of `configure` only run in `testing`, on a migrated database.
pub fn on_empty_database(environment: &str) -> ApplicationBuilder {
    with_active_languages(crate::app::configure(), WEBSITE_LANGUAGES)
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", environment),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("DB_CONNECTION", "sqlite"),
            // Blank counts as unset: inherited, these would send the test's queries to another database.
            ("DB_READ_HOSTS", ""),
            ("DB_WRITE_URL", ""),
            ("ERACMS_LANG_ENABLED", "true"),
            ("ERACMS_PASSWORD_MIN_LENGTH", "10"),
            ("ERACMS_TRUSTED_FORWARDED_HEADERS", ""),
            ("ERACMS_TRUSTED_PROXIES", ""),
            ("INERTIA_SSR", "false"),
            ("SESSION_DRIVER", "memory"),
            // Blank counts as unset: a leftover of the developer's `.env` would stop every test application.
            ("WEBSITE_LOCALES", ""),
            ("WEBSITE_PRIMARY_LOCALE", "en"),
        ])
}

/// `on_empty_database` for a test that opens a page: its shared props query together, and each connection has an
/// in-memory database of its own.
pub fn on_empty_database_for_pages(environment: &str) -> ApplicationBuilder {
    on_empty_database(environment).with_envs([("DB_MAX_CONNECTIONS", "1")])
}
