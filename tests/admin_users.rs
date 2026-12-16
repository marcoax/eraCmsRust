use app::models::{AdminUser, Role};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn admin_user_with_email(email: &str) -> laravel::Result<AdminUser> {
    create!(AdminUser {
        first_name: "Ada",
        last_name: "Lovelace",
        email: email,
        password: "Str0ng!Passw0rd",
    })
    .await
}

#[laravel::test]
async fn the_su_role_exists_after_the_migrations_without_a_seeder(app: Application) {
    app.assert_database_has("roles", json!({ "name": "su" })).await;
}

#[laravel::test]
async fn an_admin_user_created_with_only_the_required_fields_is_active_and_english(
    _app: Application,
) -> laravel::Result<()> {
    let created = admin_user_with_email("ada@example.com").await?;

    let admin_user = AdminUser::find_or_fail(created.id).await?;

    assert!(admin_user.is_active);
    assert_eq!(admin_user.locale, "en");
    assert_eq!(admin_user.first_name, "Ada");
    assert_eq!(admin_user.last_name, "Lovelace");

    Ok(())
}

#[laravel::test]
async fn an_email_is_saved_lowercase_and_without_surrounding_spaces(_app: Application) -> laravel::Result<()> {
    let created = admin_user_with_email("  Ada.Lovelace@Example.COM ").await?;

    let admin_user = AdminUser::find_or_fail(created.id).await?;

    assert_eq!(admin_user.email, "ada.lovelace@example.com");

    Ok(())
}

#[laravel::test]
async fn a_changed_email_is_saved_lowercase_and_without_surrounding_spaces(_app: Application) -> laravel::Result<()> {
    let mut admin_user = admin_user_with_email("ada@example.com").await?;

    update!(admin_user {
        email: " Ada.Byron@Example.COM ",
    })
    .await?;

    let admin_user = AdminUser::find_or_fail(admin_user.id).await?;

    assert_eq!(admin_user.email, "ada.byron@example.com");

    Ok(())
}

#[laravel::test]
async fn a_second_admin_user_with_the_same_email_is_rejected(app: Application) -> laravel::Result<()> {
    admin_user_with_email("ada@example.com").await?;

    let error = admin_user_with_email("ada@example.com")
        .await
        .expect_err("the same email should be rejected");

    assert!(db::is_unique_violation(&error), "unexpected error: {error}");
    app.assert_database_count("admin_users", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_second_admin_user_whose_email_differs_only_by_case_is_rejected(app: Application) -> laravel::Result<()> {
    admin_user_with_email("ada@example.com").await?;

    let error = admin_user_with_email("ADA@Example.com")
        .await
        .expect_err("the same email in another case should be rejected");

    assert!(db::is_unique_violation(&error), "unexpected error: {error}");
    app.assert_database_count("admin_users", 1).await;

    Ok(())
}

#[laravel::test]
async fn only_an_admin_user_linked_to_the_su_role_is_su(_app: Application) -> laravel::Result<()> {
    let su = AdminUser::factory().su().create().await?;
    let plain = AdminUser::factory().create().await?;

    assert!(AdminUser::with_roles().find_or_fail(su.id).await?.is_su());
    assert!(!AdminUser::with_roles().find_or_fail(plain.id).await?.is_su());
    assert!(
        !AdminUser::find_or_fail(su.id).await?.is_su(),
        "an Admin User read without its roles is never su"
    );

    Ok(())
}

#[laravel::test]
async fn deleting_an_admin_user_removes_its_role_links_and_keeps_the_su_role(app: Application) -> laravel::Result<()> {
    let admin_user = AdminUser::factory().su().create().await?;
    app.assert_database_count("admin_user_role", 1).await;

    admin_user.delete().await?;

    app.assert_database_empty("admin_users").await;
    app.assert_database_empty("admin_user_role").await;
    assert!(Role::su().exists().await?);

    Ok(())
}

#[laravel::test]
async fn the_factory_creates_an_active_english_admin_user_without_roles(app: Application) -> laravel::Result<()> {
    let created = AdminUser::factory().create().await?;

    let admin_user = AdminUser::with_roles().find_or_fail(created.id).await?;

    assert!(admin_user.is_active);
    assert_eq!(admin_user.locale, "en");
    assert!(admin_user.roles.is_empty());
    app.assert_database_empty("admin_user_role").await;

    Ok(())
}

#[laravel::test]
async fn the_factory_su_state_links_the_admin_user_to_the_su_role_only(app: Application) -> laravel::Result<()> {
    let created = AdminUser::factory().su().create().await?;

    let admin_user = AdminUser::with_roles().find_or_fail(created.id).await?;
    let roles: Vec<&str> = admin_user.roles.iter().map(|role| role.name.as_str()).collect();

    assert_eq!(roles, [Role::SU]);
    app.assert_database_count("admin_user_role", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_serialized_admin_user_carries_no_password_and_no_remember_token(_app: Application) -> laravel::Result<()> {
    let created = AdminUser::factory().su().create().await?;
    let admin_user = AdminUser::with_roles().find_or_fail(created.id).await?;

    let serialized = serde_json::to_value(&admin_user)?;
    let fields = serialized.as_object().expect("an Admin User serializes to an object");

    assert_eq!(fields["email"], json!(admin_user.email));
    assert!(!fields.contains_key("password"));
    assert!(!fields.contains_key("remember_token"));
    assert!(!serialized.to_string().contains(admin_user.password.as_str()));

    Ok(())
}
