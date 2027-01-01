use app::models::{AdminUser, AdminUserBuilder, Role};
use laravel::model::create;
use laravel::testing::{TestCommand, prelude::*};
use laravel::{db, hash};

const COMMAND: &str = "eracms:create-admin";
const PASSWORD: &str = "Lovelace!2026";
const VALID: [&str; 5] = ["Ada", "Lovelace", " Ada@Example.COM ", PASSWORD, PASSWORD];

fn create_admin(app: &Application, [first, last, email, password, confirmation]: [&str; 5]) -> TestCommand {
    app.command(COMMAND)
        .expects_question("First name", first)
        .expects_question("Last name", last)
        .expects_question("Email", email)
        .expects_password("Password", password)
        .expects_password("Confirm password", confirmation)
}

/// The only role the command needs: profile data is refused in production.
async fn create_su_role() -> laravel::Result<()> {
    create!(Role::factory() { name: Role::SU }).await?;
    Ok(())
}

fn production() -> Application {
    app::testing::on_empty_database("production").create()
}

#[laravel::test(app = production)]
async fn creates_the_first_administrator_in_production(app: Application) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    create_su_role().await?;
    create_admin(&app, VALID)
        .await
        .assert_successful()
        .assert_error_output_contains("ada@example.com");

    app.assert_database_count("admin_users", 1).await;
    let admin = AdminUser::query().with_roles().first_or_fail().await?;
    assert_eq!(admin.first_name, "Ada");
    assert_eq!(admin.last_name, "Lovelace");
    assert_eq!(admin.email, "ada@example.com");
    assert_eq!(admin.locale, "en");
    assert!(admin.is_active);
    assert!(admin.is_su());
    assert_ne!(admin.password.as_str(), PASSWORD);
    assert!(hash::check(PASSWORD, &admin.password).await);
    Ok(())
}

#[laravel::test]
async fn refuses_when_even_an_inactive_admin_user_exists(app: Application) -> laravel::Result<()> {
    let existing = AdminUser::factory().inactive().create().await?;
    app.command(COMMAND)
        .await
        .assert_failed()
        .assert_error_output_contains("already exists");
    app.assert_database_count("admin_users", 1).await;
    assert!(!AdminUser::find_or_fail(existing.id).await?.is_active);
    app.assert_database_empty("admin_user_role").await;
    Ok(())
}

#[laravel::test]
async fn rejects_invalid_answers_without_creating_an_admin_user(app: Application) -> laravel::Result<()> {
    create_su_role().await?;
    for (field, invalid, message) in [
        (0, "", "first name"),
        (1, "   ", "last name"),
        (2, "invalid", "email"),
        (3, "weak", "password"),
        (4, "Mismatch!2026", "confirmation"),
    ] {
        let mut answers = VALID;
        answers[field] = invalid;
        if field == 3 {
            answers[4] = invalid;
        }
        create_admin(&app, answers)
            .await
            .assert_failed()
            .assert_error_output_contains(message);
        app.assert_database_empty("admin_users").await;
    }
    Ok(())
}

#[laravel::test(app = production)]
async fn a_migrated_production_database_without_the_su_role_is_refused_before_any_prompt(app: Application) {
    app.command("migrate --force").await.assert_successful();

    let result = app.command(COMMAND).await;

    result
        .assert_failed()
        .assert_error_output_contains("`su` role")
        .assert_error_output_contains("eracms:install");
    assert!(result.questions().is_empty());
    app.assert_database_empty("admin_users").await;
    app.assert_database_empty("roles").await;
}

#[laravel::test]
async fn rolls_back_the_admin_user_when_role_assignment_fails(app: Application) -> laravel::Result<()> {
    create_su_role().await?;
    db::query!("ALTER TABLE admin_user_role ADD COLUMN required_for_test INTEGER NOT NULL")
        .statement()
        .await?;
    create_admin(&app, VALID).await.assert_failed();
    app.assert_database_empty("admin_users").await;
    app.assert_database_empty("admin_user_role").await;
    Ok(())
}

#[laravel::test]
async fn lists_the_first_administrator_command(app: Application) {
    app.command("list")
        .await
        .assert_successful()
        .assert_output_contains(COMMAND)
        .assert_output_contains("First Administrator");
}
