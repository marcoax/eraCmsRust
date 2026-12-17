use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    with_sections(crate::config::admin_list::SECTIONS)
}

pub fn with_sections(sections: &'static [&'static crate::admin_list::ListSection]) -> ApplicationBuilder {
    crate::app::configure_sections(crate::admin_list::Sections(sections))
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("ERACMS_PLACEHOLDER_CONTENT", "false"),
            ("ERACMS_PASSWORD_MIN_LENGTH", "10"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WEBSITE_LOCALES", "en,it"),
            ("WEBSITE_PRIMARY_LOCALE", "en"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// An application in `environment` on an empty in-memory database, for commands that depend on either: the database
/// helpers of `configure` only run in `testing`, on a migrated database.
pub fn on_empty_database(environment: &str) -> ApplicationBuilder {
    crate::app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", environment),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("DB_CONNECTION", "sqlite"),
            ("ERACMS_PASSWORD_MIN_LENGTH", "10"),
            ("INERTIA_SSR", "false"),
            ("SESSION_DRIVER", "memory"),
            ("WEBSITE_LOCALES", "en,it"),
            ("WEBSITE_PRIMARY_LOCALE", "en"),
        ])
}
