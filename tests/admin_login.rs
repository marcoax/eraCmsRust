use app::models::{AdminUser, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Str0ng!Passw0rd";

async fn ada() -> laravel::Result<AdminUser> {
    create!(AdminUser {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await
}

async fn log_in(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post(LOGIN)
        .from(LOGIN)
        .form([("email", email), ("password", password)])
        .await
}

fn session_id(response: &TestResponse) -> Option<String> {
    response.cookie(&laravel::config().session.cookie)
}

fn custom_admin_path() -> Application {
    app::testing::configure()
        .with_env("ERACMS_ADMIN_PATH", "pannello-2026")
        .create()
}

#[laravel::test]
async fn a_guest_opening_the_dashboard_is_sent_to_the_admin_login(app: Application) {
    app.get(DASHBOARD).await.assert_redirect_to(LOGIN);
}

#[laravel::test]
async fn a_guest_asking_the_dashboard_for_json_is_unauthorized(app: Application) {
    app.get(DASHBOARD)
        .header("accept", "application/json")
        .await
        .assert_status(401);
}

#[laravel::test]
async fn a_guest_reaches_the_login_form_under_the_admin_path(app: Application) {
    app.get(LOGIN)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Login");
}

#[laravel::test]
async fn the_right_email_and_password_lead_to_the_dashboard_showing_the_name(app: Application) -> laravel::Result<()> {
    ada().await?;

    let response = log_in(&app, "ada@example.com", PASSWORD).await;

    response.assert_redirect_to(DASHBOARD);
    app.get(DASHBOARD)
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("adminUser.fullName", "Ada Lovelace");

    Ok(())
}

#[laravel::test]
async fn the_email_may_differ_in_case_and_carry_surrounding_spaces(app: Application) -> laravel::Result<()> {
    ada().await?;

    log_in(&app, "  ADA@Example.com ", PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_and_an_unknown_email_fail_with_the_same_message(app: Application) -> laravel::Result<()> {
    ada().await?;

    for (email, password) in [("ada@example.com", "Wr0ng!Passw0rd"), ("nobody@example.com", PASSWORD)] {
        let response = log_in(&app, email, password).await;

        response.assert_redirect_to(LOGIN);
        app.get(LOGIN)
            .with_cookies_from(&response)
            .await
            .assert_inertia()
            .component("Admin/Login")
            .equals("errors", json!({ "email": "login.failed" }));
        app.get(DASHBOARD)
            .with_cookies_from(&response)
            .await
            .assert_redirect_to(LOGIN);
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_login_brings_back_the_email_but_not_the_password(app: Application) -> laravel::Result<()> {
    ada().await?;

    log_in(&app, "ada@example.com", "Wr0ng!Passw0rd")
        .await
        .assert_session_has_input("email", "ada@example.com")
        .assert_session_missing_input("password");

    Ok(())
}

#[laravel::test]
async fn logging_in_changes_the_session_id(app: Application) -> laravel::Result<()> {
    ada().await?;
    let form = app.get(LOGIN).await;

    let response = app
        .post(LOGIN)
        .from(LOGIN)
        .with_cookies_from(&form)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await;

    response.assert_redirect_to(DASHBOARD);
    let before = session_id(&form).expect("the login form starts a session");
    let after = session_id(&response).expect("the login sets the session cookie");
    assert_ne!(before, after);

    Ok(())
}

#[laravel::test]
async fn a_logged_in_admin_user_opening_the_login_form_is_sent_to_the_dashboard(
    app: Application,
) -> laravel::Result<()> {
    ada().await?;
    let login = log_in(&app, "ada@example.com", PASSWORD).await;

    app.get(LOGIN)
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(DASHBOARD);

    Ok(())
}

#[laravel::test]
async fn an_unknown_address_under_the_admin_path_is_not_found(app: Application) -> laravel::Result<()> {
    ada().await?;
    let login = log_in(&app, "ada@example.com", PASSWORD).await;

    app.get("/admin-era/nowhere").await.assert_not_found();
    app.get("/admin-era/nowhere")
        .with_cookies_from(&login)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = custom_admin_path)]
async fn a_custom_admin_path_replaces_admin_era(app: Application) {
    app.get("/pannello-2026/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Login");
    app.get("/pannello-2026")
        .await
        .assert_redirect_to("/pannello-2026/login");

    app.get(LOGIN).await.assert_not_found();
    app.get(DASHBOARD).await.assert_not_found();
}

#[laravel::test]
async fn the_dashboard_receives_only_the_name_and_initials_of_the_admin_user(app: Application) -> laravel::Result<()> {
    ada().await?;
    let login = log_in(&app, "ada@example.com", PASSWORD).await;

    // A scope fails on any prop left unasserted, so naming these two rules out password and remember_token...
    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .scope("adminUser", |admin_user| {
            admin_user.equals("fullName", "Ada Lovelace").equals("initials", "AL")
        });

    Ok(())
}

#[laravel::test]
async fn a_website_user_has_no_access_to_the_admin_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(DASHBOARD).acting_as(&user).await.assert_redirect_to(LOGIN);

    Ok(())
}
