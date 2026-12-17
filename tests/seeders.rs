use app::models::{Article, Role};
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
