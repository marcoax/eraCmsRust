use app::models::{AdminUser, Role, User};
use app::seeders;
use app::testing::on_empty_database;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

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

const REMOVE: &str = "eracms:remove-dev-users";
const WHICH: &str = "Which accounts do you want to delete?";

fn admin_key(user: &AdminUser) -> String {
    format!("admin-user:{}", user.id)
}

fn website_key(user: &User) -> String {
    format!("website-user:{}", user.id)
}

#[laravel::test]
async fn only_the_selected_accounts_are_deleted_even_with_shared_ids_and_emails(
    app: Application,
) -> laravel::Result<()> {
    let kept_su = create!(AdminUser::factory().su() { email: "ada@example.org" }).await?;
    let admin =
        create!(AdminUser::factory().role("admin").role("user").inactive() { email: "same@example.org" }).await?;
    let twin = create!(User::factory() { id: admin.id, email: "same@example.org" }).await?;
    let website = create!(User::factory() { id: kept_su.id, email: "ada@example.org" }).await?;

    app.command(REMOVE)
        .expects_multiselect(WHICH, [admin_key(&admin), website_key(&website)])
        .expects_confirmation("Delete these accounts (2)?", true)
        .await
        .assert_successful()
        .assert_output_contains("same@example.org | Admin User | admin, user | inactive")
        .assert_output_contains("ada@example.org | Website user");

    assert_eq!(AdminUser::query().sole().await?.id, kept_su.id);
    assert_eq!(User::query().sole().await?.id, twin.id);
    Ok(())
}

#[laravel::test]
async fn every_account_is_listed_and_none_is_preselected(app: Application) -> laravel::Result<()> {
    let su = create!(AdminUser::factory().su() { email: "ada@example.org" }).await?;
    let plain = create!(AdminUser::factory().inactive() { email: "plain@example.org" }).await?;
    let visitor = User::factory().create().await?;

    // A preselected row would be the default answer of an unattended run; without one the prompt fails...
    app.command(REMOVE).await.assert_failed();
    app.command(REMOVE)
        .expects_multiselect(WHICH, [admin_key(&su), admin_key(&plain), website_key(&visitor)])
        .expects_confirmation("Delete these accounts (3)?", false)
        .await
        .assert_successful()
        .assert_output_contains("ada@example.org | Admin User | su")
        .assert_output_contains("plain@example.org | Admin User | no role | inactive")
        .assert_output_contains(&format!("{} | Website user", visitor.email));

    app.assert_database_count("admin_users", 2).await;
    app.assert_database_count("users", 1).await;
    Ok(())
}

#[laravel::test]
async fn selecting_nothing_deletes_nothing(app: Application) -> laravel::Result<()> {
    AdminUser::factory().create().await?;

    app.command(REMOVE)
        .expects_multiselect(WHICH, Vec::<String>::new())
        .await
        .assert_successful();

    app.assert_database_count("admin_users", 1).await;
    Ok(())
}

#[laravel::test]
async fn a_selection_with_every_active_superuser_is_refused_as_a_whole(app: Application) -> laravel::Result<()> {
    let first = AdminUser::factory().su().create().await?;
    let second = AdminUser::factory().su().create().await?;
    AdminUser::factory().su().inactive().create().await?;
    let operator = AdminUser::factory().role("admin").create().await?;
    let visitor = User::factory().create().await?;

    app.command(REMOVE)
        .expects_multiselect(
            WHICH,
            [
                admin_key(&first),
                admin_key(&second),
                admin_key(&operator),
                website_key(&visitor),
            ],
        )
        .expects_confirmation("Delete these accounts (4)?", true)
        .await
        .assert_failed()
        .assert_error_output_contains("every active superuser");
    app.assert_database_count("admin_users", 4).await;
    app.assert_database_count("users", 1).await;

    app.command(REMOVE)
        .expects_multiselect(WHICH, [admin_key(&first)])
        .expects_confirmation("Delete these accounts (1)?", true)
        .await
        .assert_successful();
    app.assert_database_count("admin_users", 3).await;
    Ok(())
}

const CHECK: &str = "eracms:check-dev-users";

/// Every column that a check could change, the hash included.
async fn stored_accounts() -> laravel::Result<Vec<(u64, String, String, Timestamp)>> {
    let admin_users = AdminUser::query().order_by(AdminUser::id).get().await?;
    let website_users = User::query().order_by(User::id).get().await?;
    Ok(admin_users
        .into_iter()
        .map(|user| (user.id, user.email, user.password.as_str().to_owned(), user.updated_at))
        .chain(
            website_users
                .into_iter()
                .map(|user| (user.id, user.email, user.password.as_str().to_owned(), user.updated_at)),
        )
        .collect())
}

#[laravel::test]
async fn the_diagnostic_passes_unrelated_accounts_and_warns_on_addresses(app: Application) -> laravel::Result<()> {
    create!(AdminUser::factory() { email: "ada@example.org", password: "Lovelace!2026" }).await?;
    create!(User::factory() { email: "visitor@example.org", password: "Lovelace!2026" }).await?;

    app.command(CHECK)
        .await
        .assert_successful()
        .assert_error_output_missing("example.org");

    create!(AdminUser::factory() { email: "guest@example.com", password: "Lovelace!2026" }).await?;
    create!(User::factory() { email: "Test@Example.com", password: "Lovelace!2026" }).await?;

    app.command(CHECK)
        .await
        .assert_successful()
        .assert_error_output_contains("guest@example.com (Admin User) is a development address")
        .assert_error_output_contains("Test@Example.com (Website user) is a development address");
    Ok(())
}

#[laravel::test]
async fn the_diagnostic_fails_on_the_public_password_and_changes_nothing(app: Application) -> laravel::Result<()> {
    let renamed = create!(AdminUser::factory().inactive() { email: "renamed@example.org" }).await?;
    create!(AdminUser::factory() { email: "admin@example.com" }).await?;
    create!(User::factory() { email: "visitor@example.org" }).await?;
    create!(User::factory() { email: "test@example.com" }).await?;
    let before = stored_accounts().await?;

    let result = app.command(CHECK).await;

    result
        .assert_failed()
        .assert_error_output_contains("Accounts to fix before deploying: 4")
        .assert_error_output_missing("renamed@example.org (Admin User) is a development address")
        .assert_error_output_missing("visitor@example.org (Website user) is a development address");
    for account in [
        "renamed@example.org (Admin User)",
        "admin@example.com (Admin User)",
        "visitor@example.org (Website user)",
        "test@example.com (Website user)",
    ] {
        result.assert_error_output_contains(&format!("{account} still uses the public development password"));
    }
    for address in ["admin@example.com (Admin User)", "test@example.com (Website user)"] {
        result.assert_error_output_contains(&format!("{address} is a development address"));
    }
    let printed = format!("{}{}", result.output(), result.error_output());
    assert!(!printed.contains(renamed.password.as_str()) && !printed.contains("$2"));
    assert_eq!(stored_accounts().await?, before);
    Ok(())
}

#[laravel::test]
async fn one_renamed_account_with_the_public_password_is_enough_to_fail(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "renamed@example.org" }).await?;
    app.command(CHECK).await.assert_failed();

    User::query().delete().await?;
    create!(AdminUser::factory() { email: "renamed@example.org" }).await?;
    app.command(CHECK).await.assert_failed();
    Ok(())
}
