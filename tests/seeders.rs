use app::models::{AdminUser, Article, Role};
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_role_seeder_creates_the_four_built_in_roles(_app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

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
    Ok(())
}

#[laravel::test]
async fn seeding_the_roles_again_keeps_what_an_operator_changed(_app: Application) -> laravel::Result<()> {
    let mut admin = create!(Role::factory() { name: Role::ADMIN, level: 4 }).await?;
    update!(admin {
        display_name: "Operator",
        description: None
    })
    .await?;

    seeders::roles().await?;
    seeders::roles().await?;

    assert_eq!(Role::query().count().await?, 4);
    let admin = Role::find_or_fail(admin.id).await?;
    assert_eq!(admin.display_name.as_deref(), Some("Operator"));
    assert_eq!((admin.description, admin.level), (None, Some(4)));
    Ok(())
}

#[laravel::test]
async fn the_development_seeder_leaves_one_unpublished_home_however_often_it_runs(
    app: Application,
) -> laravel::Result<()> {
    // `app.seed` skips a seeder that already ran in the test, so only direct calls run it twice...
    seeders::database().await?;
    seeders::database().await?;

    assert!(!Article::query().sole().await?.is_active);
    app.assert_database_count("article_translations", 2).await;
    app.assert_database_count("roles", 4).await;
    app.get("/en/").await.assert_inertia().component("ComingSoon");

    Ok(())
}

/// The test database helpers only run in `testing`, so these environments migrate their own in-memory database.
fn in_environment(environment: &str) -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", environment),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("BCRYPT_ROUNDS", "4"),
        ])
        .create()
}

fn local() -> Application {
    in_environment("local")
}

#[laravel::test(app = local)]
async fn in_a_local_environment_the_development_seeder_gives_an_su_admin_login(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    seeders::database().await?;
    seeders::admin_user().await?;

    let login = app
        .post("/admin-era/login")
        .from("/admin-era/login")
        .form([("email", "admin@example.com"), ("password", "password")])
        .await;

    login.assert_redirect_to("/admin-era");
    let admin_user = AdminUser::with_roles()
        .filter(AdminUser::email.eq("admin@example.com"))
        .first_or_fail()
        .await?;
    assert!(admin_user.is_su());

    app.post("/admin-era/login")
        .from("/admin-era/login")
        .form([("email", "operator@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/admin-era");
    let operator = AdminUser::with_roles()
        .filter(AdminUser::email.eq("operator@example.com"))
        .first_or_fail()
        .await?;
    assert!(!operator.is_su());
    assert!(operator.has_role(&["admin"]));
    app.assert_database_count("admin_users", 2).await;

    Ok(())
}
