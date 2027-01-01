//! What the test files share: applications in another Website Locale, logged-in sessions and requests, list rows and Article fixtures.

use std::future::poll_fn;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::Poll;

use app::Installation;
use app::models::{AdminUser, ArticleInput};
use app::testing::{SERVER_CONNECTION, on_empty_database};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::{Timestamp, ToSpan};
use laravel::{db, task};
use serde_json::Value;
use tempfile::TempDir;

pub const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";

const LOGIN: &str = "/admin-era/login";
pub const PASSWORD: &str = "Str0ng!Passw0rd";

pub fn single_website_locale() -> Application {
    app::testing::configure()
        .with_env("ERACMS_LANG_ENABLED", "false")
        .create()
}

pub fn primary_italian() -> Application {
    app::testing::configure()
        .with_env("WEBSITE_PRIMARY_LOCALE", "it")
        .create()
}

/// The store on, for what the Product form has only with it.
pub fn with_store() -> Application {
    app::testing::configure()
        .with_env("ERACMS_STORE_ENABLED", "true")
        .create()
}

const REPLICA: &str = "replica.sqlite";

/// Reads from a replica, empty until `copy_to_replica`, unless a query asks for the writer. Migrate it first.
pub fn with_a_replica() -> Application {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let url = |file| {
        format!(
            "sqlite://{}?mode=rwc&journal_mode=delete",
            directory.path().join(file).display()
        )
    };
    let (writer, replica) = (url("writer.sqlite"), url(REPLICA));
    on_empty_database("testing")
        .with_envs([("DATABASE_URL", writer), ("DB_READ_HOSTS", replica)])
        // The application owns the directory, which goes away with it.
        .with_services(|app| {
            app.instance(directory);
        })
        .create()
}

/// Gives the replica the rows written so far. It stays behind every later write.
pub async fn copy_to_replica(app: &Application) -> laravel::Result<()> {
    let replica = app.resolve::<TempDir>().await.path().join(REPLICA);
    let replica = replica.display().to_string();
    db::query!("VACUUM INTO {replica}").statement().await?;
    Ok(())
}

/// Logs in a new Admin User holding `role`.
pub async fn login(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    let user = create!(AdminUser::factory().role(role) { password: PASSWORD }).await?;
    Ok(submit_login(app, &user.email).await)
}

/// Logs in a new Admin User holding `role`, whose Admin Locale is Italian.
pub async fn login_in_italian(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    let user = create!(AdminUser::factory().role(role) { password: PASSWORD, locale: "it" }).await?;
    Ok(submit_login(app, &user.email).await)
}

/// Logs in Ada Lovelace, a superuser.
pub async fn logged_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().su() {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await?;
    Ok(submit_login(app, "ada@example.com").await)
}

pub async fn italian_superuser(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().su() {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
        locale: "it",
    })
    .await?;
    Ok(submit_login(app, "ada@example.com").await)
}

async fn submit_login(app: &Application, email: &str) -> TestResponse {
    app.post(LOGIN)
        .from(LOGIN)
        .form([("email", email), ("password", PASSWORD)])
        .await
}

/// `request` with the session and the CSRF token of `session`.
pub fn authenticated(request: TestRequest, session: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(session)
        .header("X-CSRF-TOKEN", session.cookie("XSRF-TOKEN").unwrap())
}

/// Uploads `file` to `url` as the form does.
pub async fn send(app: &Application, login: &TestResponse, url: &str, file: Attachment) -> TestResponse {
    authenticated(app.post(url), login)
        .header("Accept", "application/json")
        .attach("file", file)
        .await
}

pub async fn upload_media(app: &Application, session: &TestResponse, url: &str, file: Attachment) -> u64 {
    uploaded_id(&send(app, session, url, file).await)
}

pub fn uploaded_id(response: &TestResponse) -> u64 {
    response.assert_ok();
    response.json()["id"].as_u64().expect("the media id")
}

pub fn absolute(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

/// Checks that the head holds exactly the `expected` hreflang links, given as language and path.
pub fn assert_hreflang(response: &TestResponse, expected: &[(&str, &str)]) {
    let html = response.text();
    let (head, _) = html.split_once("</head>").expect("rendered head");
    let links: Vec<_> = head
        .split('<')
        .filter_map(|tag| tag.strip_prefix("link ")?.split_once('>'))
        .map(|(attributes, _)| attributes)
        .filter(|attributes| attributes.contains("hreflang="))
        .collect();
    assert_eq!(links.len(), expected.len(), "{links:?}");
    for (locale, path) in expected {
        let language = format!(r#"hreflang="{locale}""#);
        let href = format!(r#"href="{}""#, absolute(path));
        assert!(
            links
                .iter()
                .any(|link| link.contains(r#"rel="alternate""#) && link.contains(&language) && link.contains(&href)),
            "missing {language} {href} in {links:?}"
        );
    }
}

/// The ids of the list's rows, in the order shown.
pub fn ids(page: &TestResponse) -> Vec<u64> {
    let page = page.assert_inertia();
    let rows = page.prop("rows").and_then(Value::as_array).unwrap();
    rows.iter().map(|row| row["id"].as_u64().unwrap()).collect()
}

pub fn at(moment: &str) -> Timestamp {
    moment.parse().expect("a valid timestamp")
}

pub fn edit_article(id: u64) -> String {
    format!("/admin-era/edit/articles/{id}")
}

pub fn article(title: &str, sort: i32) -> ArticleInput {
    ArticleInput {
        title: Some(title.into()),
        sort: Some(sort),
        ..Default::default()
    }
}

/// Runs `statement` on the server's own database, for an application of `on_committed_database`.
pub async fn on_server(statement: String) -> laravel::Result<()> {
    let server = db::connection(SERVER_CONNECTION)?;
    let query = server.query(db::AssertSqlSafe(statement));
    task::timeout(30.seconds(), query.statement()).await?.map(drop)
}

/// Creates the database `name` of `on_committed_database`, runs `test` within a minute and drops it. The test comes
/// boxed: moved here by value, a long one overflows the stack.
pub async fn on_created_database(
    name: &str,
    test: Pin<Box<dyn Future<Output = laravel::Result<()>> + '_>>,
) -> laravel::Result<()> {
    // Fails if the database exists, so the test and the cleanup only touch one created here.
    on_server(format!("CREATE DATABASE {name}")).await?;

    let mut test = pin!(task::timeout(60.seconds(), test));
    let outcome = poll_fn(|context| {
        // A panic must not skip the cleanup.
        match catch_unwind(AssertUnwindSafe(|| test.as_mut().poll(context))) {
            Ok(progress) => progress.map(Ok),
            Err(panic) => Poll::Ready(Err(panic)),
        }
    })
    .await;

    // `FORCE` closes the connections that a panic or the time limit left open.
    let dropped = on_server(format!("DROP DATABASE {name} WITH (FORCE)")).await;
    outcome.unwrap_or_else(|panic| resume_unwind(panic))??;
    dropped
}

pub fn database_name() -> String {
    format!("eracms_test_{}", laravel::str::uuid().simple())
}

/// Returns once PostgreSQL reports the expected number of blocked queries. The test's time limit ends the wait.
pub async fn wait_for_locks(pattern: &str, expected: i64) -> laravel::Result<()> {
    // Inside the transaction `pg_stat_activity` would keep repeating its first answer.
    let observer = db::default_connection()?.outside_transaction();
    loop {
        let waiting = observer
            .query(
                "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database() \
                 AND wait_event_type = 'Lock' AND query ILIKE $1",
            )
            .bind(pattern)
            .scalar::<i64>()
            .await?;
        if waiting == Some(expected) {
            return Ok(());
        }
        task::sleep(10.milliseconds()).await;
    }
}

/// Where `eracms:install` installs in a test, and how often it asked to continue in a new process.
pub struct Installed {
    pub directory: tempfile::TempDir,
    pub restarts: Arc<AtomicUsize>,
}

impl Installed {
    pub fn environment_file(&self) -> Option<String> {
        std::fs::read_to_string(self.directory.path().join(".env")).ok()
    }
}

/// Gives the installer a directory of its own, so that no test writes the developer's `.env`. `files` are the ones
/// the directory holds, and `server` the variables set outside them.
pub fn installable(builder: ApplicationBuilder, files: &[(&str, &str)], server: &[(&str, &str)]) -> ApplicationBuilder {
    let directory = tempfile::tempdir().expect("a temporary directory");
    for (name, contents) in files {
        std::fs::write(directory.path().join(name), contents).expect("the file is written");
    }
    let server = server
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    let restarts = Arc::new(AtomicUsize::new(0));
    let counted = restarts.clone();
    let installation = Installation::new(directory.path(), server, move || {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(0)
    });
    builder.with_services(move |app| {
        app.instance(installation);
        app.instance(Installed { directory, restarts });
    })
}

/// The `.env` of a site whose database is already chosen.
pub fn environment_of(environment: &str) -> String {
    format!("APP_ENV={environment}\nAPP_KEY=base64:kept\nDATABASE_URL=sqlite::memory:\n")
}
