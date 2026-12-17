use app::models::{AdminUser, Role, User};
use app::seeders;
use app::testing::on_empty_database;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

const CREATE: &str = "eracms:create-dev-users";
const ADMIN_USERS: [(&str, &str); 4] = [
    ("admin@example.com", "su"),
    ("operator@example.com", "admin"),
    ("user@example.com", "user"),
    ("guest@example.com", "Guest"),
];

fn local() -> Application {
    on_empty_database("local").create()
}

fn staging() -> Application {
    on_empty_database("staging").create()
}

fn production() -> Application {
    on_empty_database("production").create()
}

/// What `eracms:install` leaves, whatever the environment of the test.
async fn installed(app: &Application) -> laravel::Result<AdminUser> {
    app.command("migrate --force").await.assert_successful();
    for (_, role) in ADMIN_USERS {
        create!(Role::factory() { name: role }).await?;
    }
    create!(AdminUser::factory().su() { email: "ada@example.org", password: "Lovelace!2026" }).await
}

#[laravel::test(app = local)]
async fn an_installed_local_site_gets_one_login_per_role_and_a_website_user(app: Application) -> laravel::Result<()> {
    installed(&app).await?;

    app.command(CREATE).await.assert_successful();

    for (email, role) in ADMIN_USERS {
        let admin_user = AdminUser::with_roles()
            .filter(AdminUser::email.eq(email))
            .sole()
            .await?;
        assert!(admin_user.is_active);
        assert_eq!(
            admin_user
                .roles
                .iter()
                .map(|role| role.name.as_str())
                .collect::<Vec<_>>(),
            [role]
        );
        app.post("/admin-era/login")
            .from("/admin-era/login")
            .form([("email", email), ("password", "password")])
            .await
            .assert_redirect_to("/admin-era");
    }
    let website_user = User::query().sole().await?;
    assert_eq!(website_user.email, "test@example.com");
    assert!(hash::check("password", &website_user.password).await);
    app.assert_database_count("admin_users", 5).await;
    Ok(())
}

#[laravel::test(app = local)]
async fn running_it_again_keeps_existing_accounts_and_creates_the_missing_ones(
    app: Application,
) -> laravel::Result<()> {
    installed(&app).await?;
    let mine =
        create!(AdminUser::factory().role("user") { email: "admin@example.com", password: "Custom!2026" }).await?;
    let visitor = create!(User::factory() { email: "Test@Example.com", password: "Custom!2026" }).await?;

    app.command(CREATE).await.assert_successful();
    app.command(CREATE).await.assert_successful();

    app.assert_database_count("admin_users", 5).await;
    app.assert_database_count("users", 1).await;
    let kept = AdminUser::with_roles().find_or_fail(mine.id).await?;
    assert_eq!(kept.password.as_str(), mine.password.as_str());
    assert!(kept.has_role(&["user"]) && !kept.is_su());
    assert_eq!(kept.roles.len(), 1);
    assert_eq!(
        User::find_or_fail(visitor.id).await?.password.as_str(),
        visitor.password.as_str()
    );
    Ok(())
}

async fn assert_refused(app: &Application, admin_users: u64, reason: &str) {
    app.command(CREATE)
        .await
        .assert_failed()
        .assert_error_output_contains(reason);
    app.assert_database_count("admin_users", admin_users).await;
    app.assert_database_empty("users").await;
}

#[laravel::test(app = staging)]
async fn staging_is_refused(app: Application) -> laravel::Result<()> {
    installed(&app).await?;
    assert_refused(&app, 1, "APP_ENV=local").await;
    Ok(())
}

#[laravel::test(app = production)]
async fn production_is_refused(app: Application) -> laravel::Result<()> {
    installed(&app).await?;
    assert_refused(&app, 1, "APP_ENV=local").await;
    Ok(())
}

#[laravel::test(app = local)]
async fn a_database_that_was_never_installed_is_refused(app: Application) {
    app.command(CREATE)
        .await
        .assert_failed()
        .assert_error_output_contains("eracms:install");
}

#[laravel::test(app = local)]
async fn an_installation_without_a_superuser_is_refused(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    seeders::skeleton().await?;
    create!(AdminUser::factory().role("admin") { email: "ada@example.org" }).await?;
    assert_refused(&app, 1, "eracms:install").await;
    Ok(())
}

#[laravel::test(app = local)]
async fn an_installation_without_a_built_in_role_is_refused(app: Application) -> laravel::Result<()> {
    installed(&app).await?;
    let guest = Role::query().filter(Role::name.eq("Guest")).sole().await?;
    guest.delete().await?;
    assert_refused(&app, 1, "eracms:install").await;
    Ok(())
}

#[laravel::test(app = local)]
async fn the_default_seeder_creates_no_account(app: Application) {
    app.command("migrate --seed").await.assert_successful();
    app.assert_database_count("roles", 4).await;
    app.assert_database_empty("admin_users").await;
    app.assert_database_empty("users").await;
}
