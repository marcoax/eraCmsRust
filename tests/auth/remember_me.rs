use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{AdminUser, Role, User};
use laravel::auth::Auth;
use laravel::model::{create, update};
use laravel::routing::Bound;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::Value;

const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";
const LOGOUT: &str = "/admin-era/logout";
const PASSWORD: &str = "Str0ng!Passw0rd";
const NEW_PASSWORD: &str = "An0ther!Passw0rd";
const COOKIE: &str = "remember_admin";

async fn superuser() -> laravel::Result<AdminUser> {
    create!(AdminUser::factory().su() { password: PASSWORD }).await
}

async fn log_in(app: &Application, admin_user: &AdminUser, remember: bool) -> TestResponse {
    let login = app
        .post(LOGIN)
        .from(LOGIN)
        .json(json!({ "email": admin_user.email, "password": PASSWORD, "remember": remember }))
        .await;
    login.assert_redirect_to(DASHBOARD);
    login
}

fn remember_cookie(response: &TestResponse) -> String {
    response.cookie(COOKIE).expect("the response sets the remember cookie")
}

/// The request of a browser whose session expired: it sends only the remember cookie.
fn remembered(request: TestRequest, cookie: &str) -> TestRequest {
    request.cookie(COOKIE, cookie)
}

fn with_token(request: TestRequest, session: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(session)
        .header("X-CSRF-TOKEN", session.cookie("XSRF-TOKEN").unwrap())
}

fn removes_cookie(response: &TestResponse) -> bool {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|header| header.to_str().ok())
        .any(|header| header.starts_with(&format!("{COOKIE}=")) && header.contains("Max-Age=0"))
}

async fn assert_refused(app: &Application, cookie: &str) {
    let response = remembered(app.get(DASHBOARD), cookie).await;

    response.assert_redirect_to(LOGIN);
    assert!(removes_cookie(&response), "a refused cookie is removed");
}

async fn password_form(target: &AdminUser) -> laravel::Result<Value> {
    Ok(json!({
        "first_name": target.first_name,
        "last_name": target.last_name,
        "email": target.email,
        "locale": "en",
        "role": [Role::su().first_or_fail().await?.id],
        "is_active": true,
        "password": NEW_PASSWORD,
        "password_confirmation": NEW_PASSWORD,
    }))
}

async fn change_password(
    app: &Application,
    session: &TestResponse,
    target: &AdminUser,
) -> laravel::Result<TestResponse> {
    let form = password_form(target).await?;
    let url = format!("/admin-era/edit/adminusers/{}", target.id);
    let saved = with_token(app.put(url), session).json(form).await;
    assert!(
        target.fresh().await?.unwrap().password != target.password,
        "the password changed"
    );
    Ok(saved)
}

#[laravel::test]
async fn only_a_checked_box_remembers_the_browser(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;

    assert_eq!(log_in(&app, &ada, false).await.cookie(COOKIE), None);

    let login = log_in(&app, &ada, true).await;
    let header = login
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|header| header.to_str().ok())
        .find(|header| header.starts_with(COOKIE))
        .expect("the remember cookie")
        .to_owned();
    for attribute in ["Max-Age=34560000", "HttpOnly", "SameSite=Lax", "Path=/"] {
        assert!(header.contains(attribute), "{attribute} is missing from {header}");
    }

    Ok(())
}

#[laravel::test]
async fn a_remembered_browser_opens_an_admin_page_under_a_new_session(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);
    let session = laravel::config().session.cookie.clone();
    // A guest session, as one someone prepared for this browser.
    let prepared = app.get(LOGIN).await.cookie(&session).expect("a guest session");

    let recalled = remembered(app.get(DASHBOARD), &cookie)
        .cookie(&session, &prepared)
        .await;

    recalled.assert_ok();
    assert_ne!(recalled.cookie(&session), Some(prepared));
    // The recall opened a session of its own, which no longer needs the cookie.
    app.get(DASHBOARD).with_cookies_from(&recalled).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_login_page_leads_a_remembered_browser_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);

    remembered(app.get(LOGIN), &cookie).await.assert_redirect_to(DASHBOARD);

    Ok(())
}

#[laravel::test]
async fn the_first_remembered_login_creates_the_token_and_later_ones_reuse_it(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let updated_at = ada.fresh().await?.unwrap().updated_at;

    let first = remember_cookie(&log_in(&app, &ada, true).await);
    let token = ada.fresh().await?.unwrap().remember_token;
    let second = remember_cookie(&log_in(&app, &ada, true).await);

    let stored = ada.fresh().await?.unwrap();
    assert!(token.is_some());
    assert!(stored.remember_token == token);
    assert_eq!(stored.updated_at, updated_at);
    remembered(app.get(DASHBOARD), &first).await.assert_ok();
    remembered(app.get(DASHBOARD), &second).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn logging_out_forgets_every_device(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let here = log_in(&app, &ada, true).await;
    let elsewhere = log_in(&app, &ada, true).await;

    let logout = with_token(app.post(LOGOUT), &here).await;

    logout.assert_redirect_to(LOGIN);
    assert!(removes_cookie(&logout));
    assert_refused(&app, &remember_cookie(&elsewhere)).await;
    // As PHP, a session already open on the other device continues.
    app.get(DASHBOARD).with_cookies_from(&elsewhere).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_deactivated_admin_user_is_not_remembered(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);

    let mut stored = ada.fresh().await?.unwrap();
    update!(stored { is_active: false }).await?;

    assert_refused(&app, &cookie).await;

    Ok(())
}

#[laravel::test]
async fn changing_the_own_password_keeps_only_this_browser_remembered(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let here = log_in(&app, &ada, true).await;
    let elsewhere = remember_cookie(&log_in(&app, &ada, true).await);

    let saved = change_password(&app, &here, &ada).await?;

    remembered(app.get(DASHBOARD), &remember_cookie(&saved))
        .await
        .assert_ok();
    assert_refused(&app, &remember_cookie(&here)).await;
    assert_refused(&app, &elsewhere).await;

    Ok(())
}

#[laravel::test]
async fn changing_the_own_password_does_not_start_remembering_a_browser(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let here = log_in(&app, &ada, false).await;

    let saved = change_password(&app, &here, &ada).await?;

    assert_eq!(saved.cookie(COOKIE), None);

    Ok(())
}

#[laravel::test]
async fn a_password_changed_by_another_ends_the_remembered_login(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let grace = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);
    let other = log_in(&app, &grace, false).await;

    change_password(&app, &other, &ada).await?;

    assert_refused(&app, &cookie).await;

    Ok(())
}

#[laravel::test]
async fn an_expired_cookie_is_refused_by_the_server(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);

    app.travel(399.days());
    remembered(app.get(DASHBOARD), &cookie).await.assert_ok();
    app.travel(2.days());
    assert_refused(&app, &cookie).await;

    Ok(())
}

#[laravel::test]
async fn an_altered_or_foreign_cookie_is_refused(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);
    let token_altered = {
        let mut value: Value = serde_json::from_str(&cookie)?;
        value["token"] = json!("x".repeat(60));
        value.to_string()
    };

    assert_refused(&app, "not a remember cookie").await;
    assert_refused(&app, &token_altered).await;
    // A header the server never encrypted, which the cookie middleware drops before the application reads it.
    let forged = app.get(DASHBOARD).header("cookie", format!("{COOKIE}=forged")).await;
    forged.assert_redirect_to(LOGIN);
    assert!(removes_cookie(&forged));

    Ok(())
}

#[laravel::test]
async fn an_id_that_now_belongs_to_another_admin_user_is_refused(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let grace = superuser().await?;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);
    log_in(&app, &grace, true).await;
    let mut value: Value = serde_json::from_str(&cookie)?;
    value["id"] = json!(grace.id);

    assert_refused(&app, &value.to_string()).await;

    Ok(())
}

/// The website has no login page yet, so these routes log a User in and name them through the framework's guard.
fn with_website_login() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/website-login/{user}",
                    async |auth: Auth<User>, Bound(user): Bound<User>| auth.login(&user).remember(true).await,
                );
                route.get("/website-user", async |auth: Auth<User>| -> laravel::Result<String> {
                    let user = auth.user().await?;
                    Ok(user.map_or_else(|| "guest".to_owned(), |user| user.email))
                });
            });
        })
        .create()
}

#[laravel::test(app = with_website_login)]
async fn the_admin_cookie_leaves_a_website_login_alone(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let user = User::factory().create().await?;
    let website = app.get(format!("/website-login/{}", user.id)).await;
    let cookie = remember_cookie(&log_in(&app, &ada, true).await);

    let recalled = remembered(app.get(DASHBOARD).with_cookies_from(&website), &cookie).await;
    recalled.assert_ok();
    let logout = with_token(app.post(LOGOUT), &recalled).await;
    logout.assert_redirect_to(LOGIN);

    assert_eq!(logout.cookie("remember_web"), None);
    let response = app.get("/website-user").with_cookies_from(&logout).await;
    assert_eq!(response.text(), user.email);

    Ok(())
}

#[laravel::test]
async fn a_recall_reads_the_admin_user_once(app: Application) -> laravel::Result<()> {
    let cookie = remember_cookie(&log_in(&app, &superuser().await?, true).await);
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&queries);
    laravel::db::listen(move |query| {
        if query.sql.contains("\"admin_users\"") {
            counter.fetch_add(1, Ordering::SeqCst);
        }
    });

    remembered(app.get(DASHBOARD), &cookie).await.assert_ok();

    assert_eq!(queries.load(Ordering::SeqCst), 1);

    Ok(())
}
