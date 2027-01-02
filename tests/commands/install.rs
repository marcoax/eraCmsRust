//! Every database here is disposable: an empty in-memory one, or the test copy whose transaction is never committed.

use std::fs;
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::common::{Installed, authenticated, database_name, environment_of, installable, on_server};
use app::models::{AdminUser, AdminUserBuilder, Article, ArticleTranslation, Role};
use app::seeders;
use app::testing::{on_empty_database, on_empty_database_for_pages, with_active_languages};
use laravel::db::{self, Driver};
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestCommand, TestResponse};
use tempfile::TempDir;

const INSTALL: &str = "eracms:install";
const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Lovelace!2026";

fn with_environment(builder: ApplicationBuilder, environment: &str) -> Application {
    let file = environment_of(environment);
    installable(builder, &[(".env", &file)], &[]).create()
}

fn local() -> Application {
    with_environment(on_empty_database_for_pages("local"), "local")
}

fn local_in_italian() -> Application {
    let italian = on_empty_database_for_pages("local")
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "it")]);
    with_environment(italian, "local")
}

fn production() -> Application {
    with_environment(on_empty_database("production"), "production")
}

fn reinstallable() -> Application {
    with_environment(app::testing::configure(), "testing")
}

fn unreachable() -> Application {
    let builder = on_empty_database("local").with_envs([
        ("DB_CONNECTION", "postgres"),
        ("DATABASE_URL", "postgres://nobody@127.0.0.1:1/nowhere"),
    ]);
    with_environment(builder, "local")
}

fn answered(command: TestCommand, password: &str) -> TestCommand {
    let command = command
        .expects_choice("Which profile do you want to install?", "Skeleton")
        .expects_confirmation("Turn on the newsletter subscription?", true)
        .expects_confirmation("Turn on the contact form?", true)
        .expects_question("Admin Path", "admin-era")
        .expects_question("Server port", "")
        .expects_question("Application name", "");
    administrator_details(command, password)
}

fn administrator_details(command: TestCommand, password: &str) -> TestCommand {
    command
        .expects_question("First name", "Ada")
        .expects_question("Last name", "Lovelace")
        .expects_question("Email", "ada@example.org")
        .expects_password("Password", password)
        .expects_password("Confirm password", password)
}

async fn log_in(app: &Application) -> TestResponse {
    app.post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.org"), ("password", PASSWORD)])
        .await
}

async fn assert_skeleton(app: &Application) -> laravel::Result<()> {
    let roles = Role::query().order_by(Role::level.desc()).get().await?;
    let held: Vec<_> = roles.iter().map(|role| (role.name.as_str(), role.level)).collect();
    assert_eq!(
        held,
        [
            ("su", Some(10)),
            ("admin", Some(8)),
            ("user", Some(2)),
            ("Guest", Some(1))
        ]
    );

    assert!(!Article::query().sole().await?.is_active);

    let admin = AdminUser::query().with_roles().sole().await?;
    assert_eq!(admin.email, "ada@example.org");
    assert!(admin.is_active);
    assert_eq!(
        admin.roles.iter().map(|role| role.name.as_str()).collect::<Vec<_>>(),
        ["su"]
    );

    app.assert_database_count("countries", 247).await;
    app.assert_database_count("domains", 2).await;
    app.assert_database_count("settings", 10).await;
    for table in ["users", "examples", "media"] {
        app.assert_database_empty(table).await;
    }
    Ok(())
}

async fn assert_coming_soon(app: &Application, address: &str) {
    app.get(address)
        .await
        .assert_ok()
        .assert_see_html("noindex")
        .assert_inertia()
        .component("ComingSoon");
}

async fn publish_home(app: &Application, address: &str) -> laravel::Result<()> {
    let login = log_in(app).await;
    login.assert_redirect_to("/admin-era");
    let home = Article::query().sole().await?;
    let edit = format!("/admin-era/edit/articles/{}", home.id);

    app.get(&edit)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("values.title", "Home");
    authenticated(app.put(&edit), &login)
        .form([
            ("title", "Our site"),
            ("slug", "home"),
            ("sort", "0"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to(&edit);

    app.get(address)
        .await
        .assert_ok()
        .assert_dont_see_html("noindex")
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Our site");
    Ok(())
}

#[laravel::test(app = local)]
async fn an_empty_database_becomes_a_skeleton_site_whose_home_the_installer_publishes(
    app: Application,
) -> laravel::Result<()> {
    answered(app.command(INSTALL), PASSWORD)
        .await
        .assert_successful()
        .assert_error_output_contains("eraCmsRust installed");

    assert_skeleton(&app).await?;
    app.assert_database_count("article_translations", 2).await;
    assert_coming_soon(&app, "/en/").await;
    assert_coming_soon(&app, "/it/").await;
    publish_home(&app, "/en/").await
}

#[laravel::test(app = local_in_italian)]
async fn a_single_website_locale_gets_only_its_own_home_text(app: Application) -> laravel::Result<()> {
    answered(app.command(INSTALL), PASSWORD).await.assert_successful();

    assert_skeleton(&app).await?;
    assert_eq!(ArticleTranslation::query().sole().await?.locale, "it");
    assert_coming_soon(&app, "/").await;
    publish_home(&app, "/").await
}

#[laravel::test(app = local)]
async fn invalid_administrator_answers_leave_the_installation_unfinished(app: Application) {
    let result = answered(app.command(INSTALL), "weak").await;

    result
        .assert_failed()
        .assert_error_output_contains("eracms:create-admin")
        .assert_error_output_missing("eraCmsRust installed");
    app.assert_database_empty("admin_users").await;

    administrator_details(app.command("eracms:create-admin"), PASSWORD)
        .await
        .assert_successful();
}

#[laravel::test(app = local)]
async fn the_default_answers_install_skeleton_and_wait_for_an_administrator(app: Application) -> laravel::Result<()> {
    app.command(INSTALL)
        .await
        .assert_failed()
        .assert_error_output_contains("eracms:create-admin");

    assert!(!Article::query().sole().await?.is_active);
    for table in ["admin_users", "examples", "media"] {
        app.assert_database_empty(table).await;
    }
    Ok(())
}

#[laravel::test(app = production)]
async fn production_refuses_an_empty_database_before_any_prompt(app: Application) -> laravel::Result<()> {
    for command in [INSTALL, "eracms:install --force"] {
        let result = app.command(command).await;
        result.assert_failed().assert_error_output_contains("production");
        assert!(result.questions().is_empty());
    }
    assert!(db::default_connection()?.schema().tables().await?.is_empty());
    Ok(())
}

#[laravel::test(app = production)]
async fn production_refuses_a_populated_database(app: Application) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    create!(Role::factory() { name: "sentinel" }).await?;

    for command in [INSTALL, "eracms:install --force"] {
        app.command(command)
            .await
            .assert_failed()
            .assert_error_output_contains("production");
    }

    assert_eq!(Role::query().sole().await?.name, "sentinel");
    Ok(())
}

/// The names come from the framework's own list, so a seeder added later is covered too.
async fn seeder_names(app: &Application) -> Vec<String> {
    let listed = app.command("db:seed missing-seeder --force").await;
    let names: Vec<_> = listed
        .error_output()
        .split('`')
        .skip(3)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    assert!(
        ["skeleton", "dummy"]
            .iter()
            .all(|known| names.iter().any(|name| name == known)),
        "{names:?}"
    );
    names
}

#[laravel::test(app = production)]
async fn production_refuses_every_seeder_run_directly(app: Application) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();

    for name in seeder_names(&app).await {
        app.command(&format!("db:seed {name} --force"))
            .await
            .assert_failed()
            .assert_error_output_contains("seeders cannot run in production");
        app.command(&format!("db:seed {name}")).await.assert_failed();
    }
    app.command("db:seed --force").await.assert_failed();
    app.command("migrate --seed --force").await.assert_failed();

    for table in [
        "roles",
        "countries",
        "domains",
        "settings",
        "articles",
        "admin_users",
        "users",
        "media",
        "examples",
    ] {
        app.assert_database_empty(table).await;
    }
    Ok(())
}

#[laravel::test(app = reinstallable)]
async fn a_database_with_tables_is_refused_without_force(app: Application) -> laravel::Result<()> {
    create!(Role::factory() { name: "sentinel" }).await?;

    let result = app.command(INSTALL).await;

    result
        .assert_failed()
        .assert_error_output_contains("not empty")
        .assert_error_output_contains("--force");
    assert!(result.questions().is_empty());
    assert_eq!(Role::query().sole().await?.name, "sentinel");
    Ok(())
}

#[laravel::test(app = reinstallable)]
async fn force_replaces_a_populated_database(app: Application) -> laravel::Result<()> {
    create!(Role::factory() { name: "sentinel" }).await?;
    create!(AdminUser::factory().su() { email: "old@example.org" }).await?;
    db::query!("CREATE TABLE left_by_hand (id INTEGER)").statement().await?;
    db::query!("CREATE VIEW role_names AS SELECT name FROM roles")
        .statement()
        .await?;

    answered(app.command("eracms:install --force"), PASSWORD)
        .await
        .assert_successful();

    assert_skeleton(&app).await?;
    let connection = db::default_connection()?;
    assert!(!connection.schema().has_table("left_by_hand").await?);
    assert!(connection.schema().views().await?.is_empty());
    Ok(())
}

#[laravel::test(app = local)]
async fn on_sqlite_force_drops_a_table_with_a_dot_in_its_name(app: Application) -> laravel::Result<()> {
    db::query!("CREATE TABLE \"legacy.notes\" (id INTEGER)")
        .statement()
        .await?;

    answered(app.command("eracms:install --force"), PASSWORD)
        .await
        .assert_successful();

    let tables = db::default_connection()?.schema().tables().await?;
    assert!(tables.iter().all(|table| table.name != "legacy.notes"));
    assert_skeleton(&app).await
}

#[laravel::test(app = unreachable)]
async fn a_database_that_cannot_be_read_is_refused(app: Application) {
    let result = app.command(INSTALL).await;

    result
        .assert_failed()
        .assert_error_output_contains("Cannot verify that the database is empty");
    assert!(result.questions().is_empty());
}

#[laravel::test(app = reinstallable)]
async fn on_postgres_a_table_outside_the_search_path_counts_as_content(app: Application) -> laravel::Result<()> {
    if db::default_connection()?.driver() != Driver::Postgres {
        return Ok(());
    }
    db::query!("DROP SCHEMA public CASCADE").statement().await?;
    db::query!("CREATE SCHEMA public").statement().await?;
    db::query!("CREATE SCHEMA elsewhere").statement().await?;
    db::query!("CREATE TABLE elsewhere.sentinel (id INTEGER)")
        .statement()
        .await?;

    app.command(INSTALL)
        .await
        .assert_failed()
        .assert_error_output_contains("not empty");

    db::query!("DROP TABLE elsewhere.sentinel").statement().await?;
    answered(app.command(INSTALL), PASSWORD).await.assert_successful();
    assert_skeleton(&app).await
}

#[laravel::test(app = reinstallable)]
async fn on_postgres_force_also_drops_the_views_of_other_schemas_that_depend_on_a_dropped_table(
    app: Application,
) -> laravel::Result<()> {
    if db::default_connection()?.driver() != Driver::Postgres {
        return Ok(());
    }
    db::query!("CREATE SCHEMA elsewhere").statement().await?;
    db::query!("CREATE TABLE elsewhere.unrelated (id INTEGER)")
        .statement()
        .await?;
    db::query!("CREATE MATERIALIZED VIEW elsewhere.role_names AS SELECT name FROM roles")
        .statement()
        .await?;

    answered(app.command("eracms:install --force"), PASSWORD)
        .await
        .assert_successful();

    let left: Option<String> = db::query!(
        "SELECT string_agg(relname::text, ',') FROM pg_class
         WHERE relnamespace = 'elsewhere'::regnamespace AND relkind IN ('r', 'm')"
    )
    .scalar()
    .await?;
    assert_eq!(left.as_deref(), Some("unrelated"));
    Ok(())
}

const EMPTY: &str = "empty.sqlite";
const POPULATED: &str = "populated.sqlite";

fn database_url(directory: &TempDir, file: &str) -> String {
    let file = directory.path().join(file);
    format!("sqlite://{}?mode=rwc&journal_mode=delete", file.display())
}

fn local_on_a_file() -> Application {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let builder = on_empty_database("local")
        .with_envs([("DATABASE_URL", database_url(&directory, EMPTY))])
        // The application owns the directory, which goes away with it...
        .with_services(|app| {
            app.instance(directory);
        });
    with_environment(builder, "local")
}

async fn populate(directory: &TempDir) -> laravel::Result<()> {
    let app = on_empty_database("local")
        .with_envs([("DATABASE_URL", database_url(directory, POPULATED))])
        .create();
    app.command("migrate").await.assert_successful();
    app.scope(async || create!(Role::factory() { name: "sentinel" }).await)
        .await?;
    Ok(())
}

#[laravel::test(app = local_on_a_file)]
async fn a_database_populated_while_the_profile_prompt_is_open_is_refused(app: Application) -> laravel::Result<()> {
    let directory = app.resolve::<TempDir>().await;
    populate(&directory).await?;
    let [populated, empty] = [POPULATED, EMPTY].map(|file| directory.path().join(file));

    // A listener runs between two statements of the command: after the first one, which finds no table, the other
    // installation's file takes the place of the empty one...
    let swapped = AtomicBool::new(false);
    db::listen(move |_| {
        if !swapped.swap(true, Ordering::SeqCst) {
            fs::copy(&populated, &empty).expect("the other database is copied");
        }
    });

    app.command(INSTALL)
        .expects_choice("Which profile do you want to install?", "Skeleton")
        .expects_confirmation("Turn on the newsletter subscription?", true)
        .expects_confirmation("Turn on the contact form?", true)
        .expects_question("Admin Path", "admin-era")
        .expects_question("Server port", "")
        .expects_question("Application name", "")
        .await
        .assert_failed()
        .assert_error_output_contains("not empty");

    assert_eq!(Role::query().sole().await?.name, "sentinel");
    app.assert_database_empty("articles").await;
    Ok(())
}

#[laravel::test(app = reinstallable)]
async fn the_seeded_user_role_opens_pages_and_guest_does_not(app: Application) -> laravel::Result<()> {
    app.seed(seeders::skeleton).await;

    for (role, allowed) in [(Role::USER, true), (Role::GUEST, false)] {
        let email = format!("{}@example.org", role.to_lowercase());
        let admin = create!(AdminUser::factory() { email: &email, password: PASSWORD }).await?;
        let role = Role::query().filter(Role::name.eq(role)).sole().await?;
        admin.roles().attach(&role).await?;
        let login = app
            .post(LOGIN)
            .from(LOGIN)
            .form([("email", email.as_str()), ("password", PASSWORD)])
            .await;

        let pages = app.get("/admin-era/list/articles").with_cookies_from(&login).await;
        if allowed {
            pages.assert_ok().assert_inertia().component("Admin/List");
        } else {
            pages.assert_redirect_to("/admin-era");
        }
    }
    Ok(())
}

#[laravel::test(app = reinstallable)]
async fn the_command_help_states_that_force_deletes_the_data(app: Application) {
    app.command("eracms:install --help")
        .await
        .assert_successful()
        .assert_output_contains("DELETE every table")
        .assert_output_contains("search path")
        .assert_output_contains("extension");
}

type Pairs<'a> = &'a [(&'a str, &'a str)];

const TEMPLATE: &str =
    "# The template\nAPP_NAME=eraCmsRust\nAPP_ENV=local\nAPP_KEY=\nDATABASE_URL=\nDB_CONNECTION=postgres\n";
const DATABASE_QUESTION: &str = "Which database do you want to use?";
const PRIMARY_QUESTION: &str = "What is the primary language of the website?";
const MULTILINGUAL_QUESTION: &str = "Is the website multilingual?";

const LANGUAGES_TEMPLATE: &str = "# The template\nAPP_NAME=eraCmsRust\nAPP_ENV=local\nAPP_KEY=\nDATABASE_URL=\n\
     DB_CONNECTION=postgres\nERACMS_LANG_ENABLED=true\nWEBSITE_PRIMARY_LOCALE=en\n";

/// An application started without `.env`, which the framework takes for production.
fn fresh_clone_with(files: &[(&str, &str)], server: &[(&str, &str)]) -> Application {
    installable(on_empty_database("production"), files, server).create()
}

fn fresh_clone() -> Application {
    fresh_clone_with(&[(".env.example", TEMPLATE)], &[])
}

async fn installed_file(app: &Application) -> String {
    app.resolve::<Installed>()
        .await
        .environment_file()
        .expect("an `.env` file")
}

async fn restarts(app: &Application) -> usize {
    app.resolve::<Installed>().await.restarts.load(Ordering::SeqCst)
}

#[laravel::test(app = fresh_clone)]
async fn a_fresh_clone_gets_an_env_with_a_key_and_sqlite_then_starts_again(app: Application) {
    app.command(INSTALL)
        .expects_choice(PRIMARY_QUESTION, "en".to_owned())
        .expects_confirmation(MULTILINGUAL_QUESTION, true)
        .expects_choice(DATABASE_QUESTION, "SQLite")
        .await
        .assert_successful();

    let file = installed_file(&app).await;
    assert!(file.starts_with("# The template\nAPP_NAME=eraCmsRust\nAPP_ENV=local\nAPP_KEY=base64:"));
    assert!(file.ends_with("DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc\nDB_CONNECTION=sqlite\n"));
    let installed = app.resolve::<Installed>().await;
    assert!(installed.directory.path().join("storage/app/database.sqlite").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = installed
            .directory
            .path()
            .join(".env")
            .metadata()
            .unwrap()
            .permissions();
        assert_eq!(permissions.mode() & 0o077, 0);
    }
    assert_eq!(restarts(&app).await, 1);
}

#[laravel::test]
async fn a_declared_production_or_an_unfit_template_leaves_no_env() {
    let blank = TEMPLATE.replace("APP_ENV=local", "APP_ENV=");
    let production = TEMPLATE.replace("APP_ENV=local", "APP_ENV=\"production\"");
    let cases: [(Pairs, Pairs); 4] = [
        (&[(".env.example", TEMPLATE)], &[("APP_ENV", "production")]),
        (&[(".env.example", &blank)], &[]),
        (&[(".env.example", &production)], &[]),
        (&[], &[]),
    ];
    for (files, server) in cases {
        let app = fresh_clone_with(files, server);
        for command in [INSTALL, "eracms:install --force"] {
            app.command(command).await.assert_failed();
        }
        assert_eq!(app.resolve::<Installed>().await.environment_file(), None);
    }
}

const OWN: &str = "# Mine\nCUSTOM=\"two words\" # kept\nAPP_ENV=local\nAPP_KEY=base64:kept\nDATABASE_URL=sqlite::memory:\n\
                   ERACMS_ADMIN_PATH='back-office' # Admin URL\nAPP_NAME='Old Name' # Site name\nMAIL_FROM_NAME=\"${APP_NAME}\"\n";

fn own_environment() -> Application {
    installable(on_empty_database("local"), &[(".env", OWN)], &[]).create()
}

#[laravel::test(app = own_environment)]
async fn the_answers_change_only_their_own_lines_of_an_existing_env(app: Application) {
    let result = administrator_details(
        app.command(INSTALL)
            .expects_choice("Which profile do you want to install?", "Skeleton")
            .expects_confirmation("Turn on the newsletter subscription?", false)
            .expects_confirmation("Turn on the contact form?", true)
            .expects_question("Admin Path", "admin")
            .expects_question("Admin Path", "control-room")
            .expects_question("Server port", "")
            .expects_question("Application name", "  Il Caffè di Roma  "),
        PASSWORD,
    )
    .await;

    result
        .assert_successful()
        .assert_error_output_contains("reserved prefix")
        .assert_error_output_contains("/control-room");
    let added = "ERACMS_NEWSLETTER=false\nERACMS_CONTACT_FORM=true\nSERVER_PORT=8000\nAPP_URL=http://localhost:8000\n";
    let expected = OWN
        .replace("'back-office'", "control-room")
        .replace("'Old Name'", "\"Il Caffè di Roma\"")
        + added;
    let file = installed_file(&app).await;
    assert_eq!(file, expected);
    let name = "Il Caffè di Roma";
    let variables: std::collections::HashMap<_, _> = dotenvy::from_read_iter(file.as_bytes())
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(variables["APP_NAME"], name);
    if std::env::var_os("APP_NAME").is_none() {
        assert_eq!(variables["MAIL_FROM_NAME"], name);
    }
    assert_eq!(restarts(&app).await, 0);
}

fn installed_with(variables: &str, server: &[(&str, &str)]) -> Application {
    let file = environment_of("local") + variables;
    installable(on_empty_database("local"), &[(".env", &file)], server).create()
}

fn answering_the_port(app: &Application, answers: &[&str]) -> TestCommand {
    let mut command = app
        .command(INSTALL)
        .expects_choice("Which profile do you want to install?", "Skeleton")
        .expects_confirmation("Turn on the newsletter subscription?", true)
        .expects_confirmation("Turn on the contact form?", true)
        .expects_question("Admin Path", "admin-era");
    for answer in answers {
        command = command.expects_question("Server port", *answer);
    }
    command
}

const CONFIGURED_NAME: &str = "APP_NAME='Caffè Roma' # Site name\n";

fn with_an_application_name() -> Application {
    installed_with(CONFIGURED_NAME, &[])
}

#[laravel::test(app = with_an_application_name)]
async fn enter_keeps_the_configured_application_name(app: Application) {
    administrator_details(
        answering_the_port(&app, &[""]).expects_question("Application name", ""),
        PASSWORD,
    )
    .await
    .assert_successful();

    assert!(installed_file(&app).await.contains(CONFIGURED_NAME));
}

fn name_set_by_the_process() -> Application {
    installed_with(CONFIGURED_NAME, &[("APP_NAME", "Process name")])
}

#[laravel::test(app = name_set_by_the_process)]
async fn a_process_name_skips_the_question_and_keeps_the_file_value(app: Application) {
    administrator_details(answering_the_port(&app, &[""]), PASSWORD)
        .await
        .assert_successful()
        .assert_error_output_contains("Application name: Process name");

    assert!(installed_file(&app).await.contains(CONFIGURED_NAME));
}

fn on_the_default_port() -> Application {
    installed_with("APP_URL=http://localhost:8000\n", &[])
}

#[laravel::test(app = on_the_default_port)]
async fn the_default_server_port_leaves_the_site_on_8000(app: Application) {
    administrator_details(
        answering_the_port(&app, &[""]).expects_question("Application name", ""),
        PASSWORD,
    )
    .await
    .assert_successful()
    .assert_error_output_contains("Website: http://localhost:8000");

    let file = installed_file(&app).await;
    assert!(file.contains("APP_URL=http://localhost:8000\n"), "{file}");
    assert!(file.contains("SERVER_PORT=8000\n"), "{file}");
    assert!(file.contains("APP_NAME=eraCmsRust\n"), "{file}");
}

#[laravel::test(app = on_the_default_port)]
async fn an_invalid_port_is_asked_again_and_another_one_moves_the_local_address(app: Application) {
    let command = answering_the_port(&app, &["0", "70000", "web", "8010"]);

    administrator_details(command.expects_question("Application name", ""), PASSWORD)
        .await
        .assert_successful()
        .assert_error_output_contains("from 1 to 65535")
        .assert_error_output_contains("Website: http://localhost:8010")
        .assert_error_output_contains("Admin: http://localhost:8010/admin-era");

    let file = installed_file(&app).await;
    assert!(file.contains("APP_URL=http://localhost:8010\n"), "{file}");
    assert!(file.contains("SERVER_PORT=8010\n"), "{file}");
}

fn on_a_real_domain() -> Application {
    installed_with("APP_URL=https://example.org\n", &[])
}

#[laravel::test(app = on_a_real_domain)]
async fn a_real_domain_keeps_its_address(app: Application) {
    administrator_details(
        answering_the_port(&app, &["8010"]).expects_question("Application name", ""),
        PASSWORD,
    )
    .await
    .assert_successful();

    let file = installed_file(&app).await;
    assert!(file.contains("APP_URL=https://example.org\n"), "{file}");
    assert!(file.contains("SERVER_PORT=8010\n"), "{file}");
}

#[laravel::test(app = on_the_default_port)]
async fn a_busy_port_only_warns(app: Application) -> laravel::Result<()> {
    let busy = TcpListener::bind("127.0.0.1:0")?;
    let port = busy.local_addr()?.port().to_string();

    administrator_details(
        answering_the_port(&app, &[&port]).expects_question("Application name", ""),
        PASSWORD,
    )
    .await
    .assert_successful()
    .assert_error_output_contains(&format!("Port {port} is already in use"));

    assert!(installed_file(&app).await.contains(&format!("SERVER_PORT={port}\n")));
    Ok(())
}

fn port_set_by_the_server() -> Application {
    installed_with("", &[("SERVER_PORT", "9000")])
}

#[laravel::test(app = port_set_by_the_server)]
async fn a_port_answer_a_server_variable_would_override_installs_nothing(app: Application) -> laravel::Result<()> {
    answering_the_port(&app, &["8010"])
        .expects_question("Application name", "")
        .await
        .assert_failed()
        .assert_error_output_contains("SERVER_PORT");

    assert_eq!(installed_file(&app).await, environment_of("local"));
    assert!(db::default_connection()?.schema().tables().await?.is_empty());
    Ok(())
}

fn blank_key() -> Application {
    let file = "APP_ENV=local\nAPP_KEY=\nDATABASE_URL=sqlite::memory:\n";
    installable(on_empty_database("local"), &[(".env", file)], &[]).create()
}

#[laravel::test(app = blank_key)]
async fn a_blank_application_key_is_filled_without_asking_for_the_database(app: Application) {
    let result = app.command(INSTALL).await;

    result.assert_successful();
    assert!(result.questions().is_empty());
    assert!(installed_file(&app).await.contains("APP_KEY=base64:"));
    assert_eq!(restarts(&app).await, 1);
}

#[laravel::test(app = fresh_clone)]
async fn three_failed_connections_save_no_database_and_show_no_password(app: Application) {
    let mut command = app
        .command(INSTALL)
        .expects_choice(PRIMARY_QUESTION, "en".to_owned())
        .expects_confirmation(MULTILINGUAL_QUESTION, true);
    for _ in 0..3 {
        command = command
            .expects_choice(DATABASE_QUESTION, "PostgreSQL")
            .expects_question("Database host", "127.0.0.1")
            .expects_question("Database port", "1")
            .expects_question("Database name", "eracms")
            .expects_question("Database user", "nobody")
            .expects_password("Database password", "s3cr@t/#%");
    }

    command
        .await
        .assert_failed()
        .assert_error_output_contains("nothing was installed")
        .assert_error_output_missing("s3cr");
    assert!(installed_file(&app).await.contains("DATABASE_URL=\n"));
    assert_eq!(restarts(&app).await, 0);
}

/// The site started again with the language settings of the `.env` the installer saved.
fn started_with_saved_languages(file: &str, active: &'static [&'static str]) -> Application {
    let variables: std::collections::HashMap<_, _> = dotenvy::from_read_iter(file.as_bytes())
        .collect::<Result<_, _>>()
        .unwrap();
    // Blank counts as unset: a setting missing from the file must not take the value of the test configuration.
    let languages = ["ERACMS_LANG_ENABLED", "WEBSITE_LOCALES", "WEBSITE_PRIMARY_LOCALE"]
        .map(|key| (key, variables.get(key).cloned().unwrap_or_default()));
    with_active_languages(app::testing::configure(), active)
        .with_envs(languages)
        .create()
}

async fn assert_unprefixed_website(app: &Application, locale: &str) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(&format!("<html lang=\"{locale}\">"));
    app.get(format!("/{locale}/")).await.assert_not_found();
}

#[laravel::test]
async fn the_chosen_languages_are_saved_before_the_restart() {
    for (primary, multilingual) in [("en", true), ("it", true), ("en", false), ("it", false)] {
        let app = fresh_clone_with(&[(".env.example", LANGUAGES_TEMPLATE)], &[]);
        let result = app
            .command(INSTALL)
            .expects_choice(PRIMARY_QUESTION, primary.to_owned())
            .expects_confirmation(MULTILINGUAL_QUESTION, multilingual)
            .expects_choice(DATABASE_QUESTION, "SQLite")
            .await;
        result
            .assert_successful()
            .assert_error_output_missing("No website translations yet");

        let file = installed_file(&app).await;
        let expected = format!("ERACMS_LANG_ENABLED={multilingual}\nWEBSITE_PRIMARY_LOCALE={primary}\n");
        assert!(file.contains(&expected), "{file}");
        assert_eq!(restarts(&app).await, 1);

        let site = started_with_saved_languages(&file, &["en", "it"]);
        if multilingual {
            site.get("/").await.assert_redirect_to(format!("/{primary}/"));
            for locale in ["en", "it"] {
                site.get(format!("/{locale}/")).await.assert_ok();
            }
        } else {
            assert_unprefixed_website(&site, primary).await;
        }
    }
}

#[laravel::test]
async fn enter_keeps_the_configured_languages() {
    let template = format!("{TEMPLATE}ERACMS_LANG_ENABLED=false\nWEBSITE_PRIMARY_LOCALE=it\n");
    let app = fresh_clone_with(&[(".env.example", &template)], &[]);

    // Without expected prompts, every question takes its default.
    app.command(INSTALL).await.assert_successful();

    let file = installed_file(&app).await;
    assert!(
        file.contains("ERACMS_LANG_ENABLED=false\nWEBSITE_PRIMARY_LOCALE=it\n"),
        "{file}"
    );
}

fn fresh_clone_with_active(codes: &'static [&'static str]) -> Application {
    // Without a `.env` the application starts with no Primary Locale of its own.
    let builder = with_active_languages(on_empty_database("production"), codes).with_env("WEBSITE_PRIMARY_LOCALE", "");
    installable(builder, &[(".env.example", LANGUAGES_TEMPLATE)], &[]).create()
}

#[laravel::test]
async fn an_active_language_without_website_translations_is_offered_and_reported() {
    let app = fresh_clone_with_active(&["en", "ia", "it"]);

    app.command(INSTALL)
        .expects_choice(PRIMARY_QUESTION, "ia".to_owned())
        .expects_confirmation(MULTILINGUAL_QUESTION, true)
        .expects_choice(DATABASE_QUESTION, "SQLite")
        .await
        .assert_successful()
        .assert_error_output_contains(
            "No website translations yet, so the website shows its English ones: Interlingua.",
        );

    assert!(installed_file(&app).await.contains("WEBSITE_PRIMARY_LOCALE=ia\n"));
}

#[laravel::test]
async fn with_one_active_language_the_installer_replaces_an_inactive_primary_and_skips_the_multilingual_question() {
    let app = fresh_clone_with_active(&["it"]);

    let result = app.command(INSTALL).await;

    result.assert_successful();
    let file = installed_file(&app).await;
    assert!(
        file.contains("ERACMS_LANG_ENABLED=true\nWEBSITE_PRIMARY_LOCALE=it\n"),
        "{file}"
    );
    let site = started_with_saved_languages(&file, &["it"]);
    assert_unprefixed_website(&site, "it").await;
}

#[laravel::test]
async fn a_language_answer_a_server_variable_would_override_is_not_saved() {
    for (variable, value) in [("WEBSITE_PRIMARY_LOCALE", "en"), ("ERACMS_LANG_ENABLED", "true")] {
        let app = fresh_clone_with(&[(".env.example", TEMPLATE)], &[(variable, value)]);

        app.command(INSTALL)
            .expects_choice(PRIMARY_QUESTION, "it".to_owned())
            .expects_confirmation(MULTILINGUAL_QUESTION, false)
            .await
            .assert_failed()
            .assert_error_output_contains(variable);

        let file = installed_file(&app).await;
        assert!(
            !file.contains("WEBSITE_") && !file.contains("ERACMS_LANG_ENABLED"),
            "{file}"
        );
        assert_eq!(restarts(&app).await, 0);
    }
}

fn database_set_by_the_server() -> Application {
    fresh_clone_with(&[(".env.example", TEMPLATE)], &[("DATABASE_URL", "sqlite::memory:")])
}

#[laravel::test(app = database_set_by_the_server)]
async fn a_database_answer_a_server_variable_would_override_is_not_saved(app: Application) {
    app.command(INSTALL)
        .expects_choice(PRIMARY_QUESTION, "en".to_owned())
        .expects_confirmation(MULTILINGUAL_QUESTION, true)
        .expects_choice(DATABASE_QUESTION, "SQLite")
        .await
        .assert_failed()
        .assert_error_output_contains("DATABASE_URL");

    assert!(installed_file(&app).await.contains("DATABASE_URL=\n"));
}

#[laravel::test]
async fn choosing_a_database_with_a_different_writer_is_refused_before_restarting() {
    let template = format!("{TEMPLATE}DB_WRITE_URL=sqlite::memory:\n");
    for app in [
        fresh_clone_with(&[(".env.example", TEMPLATE)], &[("DB_WRITE_URL", "sqlite::memory:")]),
        fresh_clone_with(&[(".env.example", &template)], &[]),
    ] {
        app.command("eracms:install --force")
            .expects_choice(PRIMARY_QUESTION, "en".to_owned())
            .expects_confirmation(MULTILINGUAL_QUESTION, true)
            .expects_choice(DATABASE_QUESTION, "SQLite")
            .await
            .assert_failed()
            .assert_error_output_contains("DB_WRITE_URL");

        assert!(installed_file(&app).await.contains("DATABASE_URL=\n"));
        assert_eq!(restarts(&app).await, 0);
        let installed = app.resolve::<Installed>().await;
        assert!(!installed.directory.path().join("storage/app/database.sqlite").exists());
    }
}

fn newsletter_set_by_the_server() -> Application {
    let file = environment_of("local");
    installable(
        on_empty_database("local"),
        &[(".env", &file)],
        &[("ERACMS_NEWSLETTER", "true")],
    )
    .create()
}

#[laravel::test(app = newsletter_set_by_the_server)]
async fn a_function_answer_a_server_variable_would_override_installs_nothing(app: Application) -> laravel::Result<()> {
    app.command(INSTALL)
        .expects_choice("Which profile do you want to install?", "Skeleton")
        .expects_confirmation("Turn on the newsletter subscription?", false)
        .expects_confirmation("Turn on the contact form?", true)
        .expects_question("Admin Path", "admin-era")
        .expects_question("Server port", "")
        .expects_question("Application name", "")
        .await
        .assert_failed()
        .assert_error_output_contains("ERACMS_NEWSLETTER");

    assert_eq!(installed_file(&app).await, environment_of("local"));
    assert!(db::default_connection()?.schema().tables().await?.is_empty());
    Ok(())
}

fn reinstallable_with_a_newsletter_set_by_the_server() -> Application {
    let file = environment_of("testing");
    installable(
        app::testing::configure(),
        &[(".env", &file)],
        &[("ERACMS_NEWSLETTER", "true")],
    )
    .create()
}

/// The test console cannot interrupt a prompt, so this stops at the last check before the database is touched.
#[laravel::test(app = reinstallable_with_a_newsletter_set_by_the_server)]
async fn a_forced_reinstall_stopped_at_the_questions_leaves_the_database(app: Application) -> laravel::Result<()> {
    create!(Role::factory() { name: "sentinel" }).await?;

    app.command("eracms:install --force")
        .expects_choice("Which profile do you want to install?", "Skeleton")
        .expects_confirmation("Turn on the newsletter subscription?", false)
        .expects_confirmation("Turn on the contact form?", true)
        .expects_question("Admin Path", "admin-era")
        .expects_question("Server port", "")
        .expects_question("Application name", "")
        .await
        .assert_failed();

    assert_eq!(Role::query().sole().await?.name, "sentinel");
    Ok(())
}

fn server_of_the_tests() -> Application {
    app::testing::on_committed_database("postgres").create()
}

/// Needs a PostgreSQL test database whose user may create roles; skipped on SQLite.
#[laravel::test(app = server_of_the_tests)]
async fn a_missing_postgres_database_is_created_for_a_password_full_of_url_characters(
    _app: Application,
) -> laravel::Result<()> {
    const SECRET: &str = "s3cr@t/#%?: x";
    if db::default_connection()?.driver() != Driver::Postgres {
        return Ok(());
    }
    let port: i32 = db::query!("SELECT inet_server_port()")
        .scalar()
        .await?
        .expect("the server is reached over TCP");
    // The role and the database it creates share the name, unique to this run...
    let name = database_name();
    on_server(format!("CREATE ROLE {name} LOGIN CREATEDB PASSWORD '{SECRET}'")).await?;

    let installer = fresh_clone();
    let result = installer
        .command(INSTALL)
        .expects_choice(PRIMARY_QUESTION, "en".to_owned())
        .expects_confirmation(MULTILINGUAL_QUESTION, true)
        .expects_choice(DATABASE_QUESTION, "PostgreSQL")
        .expects_question("Database host", "127.0.0.1")
        .expects_question("Database port", port.to_string())
        .expects_question("Database name", &name)
        .expects_question("Database user", &name)
        .expects_password("Database password", SECRET)
        .expects_confirmation(format!("The database `{name}` does not exist. Create it?"), true)
        .await;
    let file = installed_file(&installer).await;
    on_server(format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")).await?;
    on_server(format!("DROP ROLE {name}")).await?;

    result.assert_successful().assert_error_output_missing("s3cr");
    let url = format!(
        "DATABASE_URL=postgres://{}:s3cr%40t%2F%23%25%3F%3A%20x@127.0.0.1:{port}/",
        name.replace('_', "%5F")
    );
    assert!(file.contains(&url), "{file}");
    assert!(file.contains("DB_CONNECTION=postgres\n"));
    assert_eq!(restarts(&installer).await, 1);
    Ok(())
}
