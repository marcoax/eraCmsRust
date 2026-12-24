//! Every database here is disposable: an empty in-memory one, or the test copy whose transaction is never committed.

mod common;

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};

use app::models::{AdminUser, Article, ArticleTranslation, Role};
use app::seeders;
use app::testing::{on_empty_database, on_empty_database_for_pages};
use common::authenticated;
use laravel::db::{self, Driver};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestCommand, TestResponse};
use tempfile::TempDir;

const INSTALL: &str = "eracms:install";
const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Lovelace!2026";

fn local() -> Application {
    on_empty_database_for_pages("local").create()
}

fn local_in_italian() -> Application {
    on_empty_database_for_pages("local")
        .with_envs([("WEBSITE_LOCALES", "it"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

fn production() -> Application {
    on_empty_database("production").create()
}

fn unreachable() -> Application {
    on_empty_database("local")
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://nobody@127.0.0.1:1/nowhere"),
        ])
        .create()
}

fn answered(command: TestCommand, password: &str) -> TestCommand {
    administrator_details(
        command.expects_choice("Which profile do you want to install?", "Skeleton"),
        password,
    )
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

    let admin = AdminUser::with_roles().sole().await?;
    assert_eq!(admin.email, "ada@example.org");
    assert!(admin.is_active);
    assert_eq!(
        admin.roles.iter().map(|role| role.name.as_str()).collect::<Vec<_>>(),
        ["su"]
    );

    app.assert_database_count("countries", 247).await;
    app.assert_database_count("domains", 2).await;
    app.assert_database_count("settings", 6).await;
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
        .assert_error_output_contains("eraCms installed");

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
        .assert_error_output_missing("eraCms installed");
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

#[laravel::test]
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

#[laravel::test]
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

#[laravel::test]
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

#[laravel::test]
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
    on_empty_database("local")
        .with_envs([("DATABASE_URL", database_url(&directory, EMPTY))])
        // The application owns the directory, which goes away with it...
        .with_services(|app| {
            app.instance(directory);
        })
        .create()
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
        .await
        .assert_failed()
        .assert_error_output_contains("not empty");

    assert_eq!(Role::query().sole().await?.name, "sentinel");
    app.assert_database_empty("articles").await;
    Ok(())
}

#[laravel::test]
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

#[laravel::test]
async fn the_command_help_states_that_force_deletes_the_data(app: Application) {
    app.command("eracms:install --help")
        .await
        .assert_successful()
        .assert_output_contains("DELETE every table")
        .assert_output_contains("search path")
        .assert_output_contains("extension");
}
