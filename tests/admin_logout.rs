use app::models::AdminUser;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";
const LOGOUT: &str = "/admin-era/logout";
const PASSWORD: &str = "Str0ng!Passw0rd";

async fn logged_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await?;

    let login = app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await;
    login.assert_redirect_to(DASHBOARD);

    Ok(login)
}

fn logout_from_dashboard(app: &Application, login: &TestResponse) -> TestRequest {
    let token = login
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|header| header.to_str().ok())
        .find_map(|header| header.split(';').next()?.strip_prefix("XSRF-TOKEN="))
        .expect("login sets the XSRF cookie");
    app.post(LOGOUT).with_cookies_from(login).header(
        "X-XSRF-TOKEN",
        percent_encoding::percent_decode_str(token)
            .decode_utf8()
            .unwrap()
            .as_ref(),
    )
}

fn session_id(response: &TestResponse) -> Option<String> {
    response.cookie(&laravel::config().session.cookie)
}

#[laravel::test]
async fn the_dashboard_offers_the_logout(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("adminLogoutUrl", format!("{}{LOGOUT}", laravel::config().app.url))
        .equals("adminDashboardUrl", format!("{}{DASHBOARD}", laravel::config().app.url));

    Ok(())
}

#[laravel::test]
async fn logging_out_leads_to_the_login_form_and_protects_the_dashboard_again(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    let logout = logout_from_dashboard(&app, &login).await;

    logout.assert_redirect_to(LOGIN);
    app.get(DASHBOARD)
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to(LOGIN);

    Ok(())
}

#[laravel::test]
async fn a_get_to_the_logout_address_leaves_the_admin_user_logged_in(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    let response = app.get(LOGOUT).with_cookies_from(&login).await;

    assert_eq!(response.status(), 405);
    app.get(DASHBOARD).with_cookies_from(&login).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_logout_without_a_valid_csrf_token_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for (origin, token) in [
        ("same-origin", None),
        ("same-origin", Some("forged")),
        ("cross-site", Some("forged")),
    ] {
        let request = app
            .post(LOGOUT)
            .with_cookies_from(&login)
            .header("sec-fetch-site", origin);
        let request = match token {
            Some(token) => request.header("X-CSRF-TOKEN", token),
            None => request,
        };
        request.await.assert_forbidden();
        app.get(DASHBOARD).with_cookies_from(&login).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn a_guest_sending_the_logout_is_sent_to_the_login_form(app: Application) {
    app.post(LOGOUT).await.assert_redirect_to(LOGIN);
}

#[laravel::test]
async fn logging_out_changes_the_session_id(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    let logout = logout_from_dashboard(&app, &login).await;

    let before = session_id(&login).expect("the login sets the session cookie");
    let after = session_id(&logout).expect("the logout sets the session cookie");
    assert_ne!(before, after);
    assert_ne!(
        login.cookie("XSRF-TOKEN").unwrap(),
        logout.cookie("XSRF-TOKEN").unwrap()
    );

    Ok(())
}

#[laravel::test]
async fn a_session_value_unrelated_to_the_admin_user_survives_the_logout(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    logout_from_dashboard(&app, &login)
        .with_session(json!({ "website_cart": "3 items" }))
        .await
        .assert_redirect_to(LOGIN)
        .assert_session_has("website_cart", "3 items");

    Ok(())
}
