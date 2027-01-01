//! A superuser impersonating an Admin User from the Admin Users list.

use crate::common::{self, authenticated, ids};
use app::admin_list::{ActionAvailability, Actions, ListSection};
use app::config::admin_list::ADMIN_USERS;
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
const LIST: &str = "/admin-era/list/adminusers";
const STOP: &str = "/admin-era/impersonate/stop";
const PASSWORD: &str = "Str0ng!Passw0rd";
const NEW_PASSWORD: &str = "An0ther!Passw0rd";
const COOKIE: &str = "remember_admin";

fn start_url(id: u64) -> String {
    format!("/admin-era/impersonate/adminusers/{id}")
}

async fn admin_user(role: &'static str, first_name: &'static str) -> laravel::Result<AdminUser> {
    create!(AdminUser::factory().role(role) { first_name: first_name, last_name: "Test", password: PASSWORD }).await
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

async fn start(app: &Application, session: &TestResponse, target: &AdminUser) -> TestResponse {
    let response = authenticated(app.post(start_url(target.id)), session).await;
    response.assert_redirect_to(DASHBOARD);
    response
}

async fn stop(app: &Application, session: &TestResponse) -> TestResponse {
    authenticated(app.post(STOP), session).await
}

/// Whom the dashboard of `session` names, and whom its banner does.
async fn seen(app: &Application, session: &TestResponse) -> (String, Option<String>) {
    let response = app.get(DASHBOARD).with_cookies_from(session).await;
    let page = response.assert_inertia();
    let text = |key: &str| page.prop(key).and_then(Value::as_str).map(str::to_owned);
    (text("adminUser.fullName").unwrap(), text("impersonation.name"))
}

async fn offered(app: &Application, session: &TestResponse, id: u64) -> bool {
    let response = app.get(LIST).with_cookies_from(session).await;
    let page = response.assert_inertia();
    let rows = page.prop("rows").and_then(Value::as_array).unwrap();
    let row = rows.iter().find(|row| row["id"] == id).expect("the row");
    row["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|action| action["key"] == "impersonate")
}

#[laravel::test]
async fn a_superuser_becomes_the_admin_user_and_returns(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let mut target = admin_user("admin", "Grace").await?;
    update!(target { locale: "it" }).await?;
    let session = log_in(&app, &operator, false).await;

    let started = start(&app, &session, &target).await;

    assert_ne!(
        session.cookie(&laravel::config().session.cookie),
        started.cookie(&laravel::config().session.cookie)
    );
    assert_eq!(
        seen(&app, &started).await,
        ("Grace Test".into(), Some("Grace Test".into()))
    );
    let response = app.get(LIST).with_cookies_from(&started).await;
    response
        .assert_inertia()
        .equals("adminLocale", "it")
        .equals("impersonation.stopUrl", common::absolute(STOP));
    assert!(!ids(&response).contains(&operator.id), "an admin sees no superuser");

    let stopped = stop(&app, &started).await;

    stopped.assert_redirect_to(DASHBOARD);
    assert_ne!(
        started.cookie(&laravel::config().session.cookie),
        stopped.cookie(&laravel::config().session.cookie)
    );
    assert_eq!(seen(&app, &stopped).await, ("Ada Test".into(), None));
    Ok(())
}

#[laravel::test]
async fn the_impersonated_admin_user_has_exactly_their_permissions(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("user", "Grace").await?;
    let session = log_in(&app, &operator, false).await;

    let started = start(&app, &session, &target).await;

    app.get(LIST)
        .with_cookies_from(&started)
        .await
        .assert_redirect_to(DASHBOARD);
    Ok(())
}

#[laravel::test]
async fn the_list_offers_the_action_exactly_where_the_start_accepts_it(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let other_su = admin_user("su", "Linus").await?;
    let mut inactive = admin_user("admin", "Barbara").await?;
    update!(inactive { is_active: false }).await?;
    let target = admin_user("admin", "Grace").await?;
    let session = log_in(&app, &operator, false).await;

    for refused in [&operator, &other_su, &inactive] {
        assert!(!offered(&app, &session, refused.id).await, "{}", refused.first_name);
        authenticated(app.post(start_url(refused.id)), &session)
            .await
            .assert_forbidden();
        assert_eq!(seen(&app, &session).await, ("Ada Test".into(), None));
    }
    authenticated(app.post(start_url(target.id + 100)), &session)
        .await
        .assert_not_found();
    assert!(offered(&app, &session, target.id).await);
    start(&app, &session, &target).await;
    Ok(())
}

fn with_impersonation_disabled() -> Application {
    const DISABLED: ListSection = ListSection {
        actions: Actions {
            impersonate: ActionAvailability::Disabled,
            ..ADMIN_USERS.actions
        },
        ..ADMIN_USERS
    };
    app::testing::with_sections(&[&DISABLED]).create()
}

#[laravel::test(app = with_impersonation_disabled)]
async fn a_disabled_action_refuses_the_start_too(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    let session = log_in(&app, &operator, false).await;

    assert!(!offered(&app, &session, target.id).await);
    authenticated(app.post(start_url(target.id)), &session)
        .await
        .assert_forbidden();
    assert_eq!(seen(&app, &session).await, ("Ada Test".into(), None));
    Ok(())
}

#[laravel::test]
async fn who_is_not_a_superuser_neither_sees_nor_uses_the_action(app: Application) -> laravel::Result<()> {
    let admin = admin_user("admin", "Alan").await?;
    let target = admin_user("user", "Grace").await?;
    let session = log_in(&app, &admin, false).await;

    assert!(!offered(&app, &session, target.id).await);
    for id in [target.id, target.id + 100] {
        authenticated(app.post(start_url(id)), &session)
            .await
            .assert_redirect_to(DASHBOARD);
    }
    assert_eq!(seen(&app, &session).await, ("Alan Test".into(), None));
    Ok(())
}

#[laravel::test]
async fn an_impersonation_allows_no_second_one_and_stop_needs_one(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    let other = admin_user("user", "Alan").await?;
    let session = log_in(&app, &operator, false).await;
    stop(&app, &session).await.assert_forbidden();

    let started = start(&app, &session, &target).await;

    assert!(!offered(&app, &started, other.id).await);
    start(&app, &started, &other).await;
    assert_eq!(seen(&app, &started).await.0, "Grace Test");

    // Even a target who becomes a superuser cannot start another one.
    target.roles().attach(Role::su().first_or_fail().await?.id).await?;
    assert!(!offered(&app, &started, other.id).await);
    authenticated(app.post(start_url(other.id)), &started)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn starting_and_stopping_need_a_submission_with_the_csrf_token(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    let session = log_in(&app, &operator, false).await;
    let refused = |url: String, session: &TestResponse| -> [TestRequest; 2] {
        [None, Some("forged")].map(|token| {
            let request = app
                .post(&url)
                .with_cookies_from(session)
                .header("sec-fetch-site", "same-origin");
            match token {
                Some(token) => request.header("X-CSRF-TOKEN", token),
                None => request,
            }
        })
    };

    assert_eq!(
        app.get(start_url(target.id)).with_cookies_from(&session).await.status(),
        405
    );
    for request in refused(start_url(target.id), &session) {
        request.await.assert_forbidden();
    }
    assert_eq!(seen(&app, &session).await, ("Ada Test".into(), None));

    let started = start(&app, &session, &target).await;
    assert_eq!(app.get(STOP).with_cookies_from(&started).await.status(), 405);
    for request in refused(STOP.into(), &started) {
        request.await.assert_forbidden();
    }
    assert_eq!(seen(&app, &started).await.0, "Grace Test");
    Ok(())
}

#[laravel::test]
async fn logging_out_while_impersonating_closes_both_identities(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    log_in(&app, &target, true).await;
    let target_token = token_of(target.id).await?;
    let session = log_in(&app, &operator, true).await;
    let operator_cookie = session.cookie(COOKIE).unwrap();
    let started = start(&app, &session, &target).await;
    assert!(started.cookie(COOKIE).is_none(), "no cookie for the target");

    let logout = authenticated(app.post(LOGOUT), &started)
        .cookie(COOKIE, &operator_cookie)
        .await;

    logout.assert_redirect_to(LOGIN);
    assert!(removes_cookie(&logout));
    app.get(DASHBOARD)
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to(LOGIN);
    app.get(DASHBOARD)
        .cookie(COOKIE, &operator_cookie)
        .await
        .assert_redirect_to(LOGIN);
    assert_eq!(token_of(target.id).await?, target_token);
    Ok(())
}

#[laravel::test]
async fn starting_and_stopping_leave_the_targets_own_session_and_tokens(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    let own = log_in(&app, &target, true).await;
    let target_token = token_of(target.id).await?;
    let session = log_in(&app, &operator, true).await;
    let operator_token = token_of(operator.id).await?;

    let started = start(&app, &session, &target).await;
    let stopped = stop(&app, &started).await;

    assert!(started.cookie(COOKIE).is_none() && stopped.cookie(COOKIE).is_none());
    assert_eq!(token_of(target.id).await?, target_token);
    assert_eq!(token_of(operator.id).await?, operator_token);
    assert_eq!(seen(&app, &own).await.0, "Grace Test");
    Ok(())
}

#[laravel::test]
async fn a_superuser_no_longer_valid_is_sent_to_the_login_on_return(app: Application) -> laravel::Result<()> {
    let target = admin_user("admin", "Grace").await?;

    for deactivated in [true, false] {
        let mut operator = admin_user("su", "Ada").await?;
        let session = log_in(&app, &operator, false).await;
        let started = start(&app, &session, &target).await;
        if deactivated {
            update!(operator { is_active: false }).await?;
        } else {
            update!(operator { password: NEW_PASSWORD }).await?;
        }

        let stopped = stop(&app, &started).await;

        stopped.assert_redirect_to(DASHBOARD);
        app.get(DASHBOARD)
            .with_cookies_from(&stopped)
            .await
            .assert_redirect_to(LOGIN);
    }
    Ok(())
}

#[laravel::test]
async fn a_target_deactivated_or_given_a_new_password_ends_the_admin_session(app: Application) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;

    for deactivated in [true, false] {
        let mut target = admin_user("admin", "Grace").await?;
        let session = log_in(&app, &operator, false).await;
        let started = start(&app, &session, &target).await;
        if deactivated {
            update!(target { is_active: false }).await?;
        } else {
            update!(target { password: NEW_PASSWORD }).await?;
        }

        let ended = app.get(DASHBOARD).with_cookies_from(&started).await;

        ended.assert_redirect_to(LOGIN);
        stop(&app, &ended).await.assert_redirect_to(LOGIN);
    }
    Ok(())
}

#[laravel::test]
async fn an_interrupted_impersonation_returns_a_remembered_superuser_to_themselves(
    app: Application,
) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let mut target = admin_user("admin", "Grace").await?;
    let other = admin_user("admin", "Alan").await?;
    let session = log_in(&app, &operator, true).await;
    let operator_cookie = session.cookie(COOKIE).unwrap();
    let started = start(&app, &session, &target).await;
    update!(target { is_active: false }).await?;

    // What the page of the impersonated Admin User submits is not done as the superuser.
    let submitted = authenticated(app.post(start_url(other.id)), &started)
        .cookie(COOKIE, &operator_cookie)
        .await;

    submitted.assert_forbidden();
    assert_eq!(seen(&app, &submitted).await, ("Ada Test".into(), None));
    let own = app.get(DASHBOARD).with_cookies_from(&submitted).await;
    stop(&app, &own).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_password_changed_in_the_impersonated_profile_keeps_the_impersonation(
    app: Application,
) -> laravel::Result<()> {
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    let session = log_in(&app, &operator, false).await;
    let started = start(&app, &session, &target).await;

    let edit = format!("/admin-era/edit/adminusers/{}", target.id);
    let saved = authenticated(app.put(&edit), &started)
        .from(&edit)
        .json(json!({
            "first_name": "Grace",
            "last_name": "Test",
            "email": target.email,
            "locale": "en",
            "role": [Role::query().filter(Role::name.eq(Role::ADMIN)).first_or_fail().await?.id],
            "is_active": true,
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .header("Accept", "text/html")
        .await;

    saved.assert_redirect_back_without_errors();
    assert_eq!(
        seen(&app, &saved).await,
        ("Grace Test".into(), Some("Grace Test".into()))
    );
    let stopped = stop(&app, &saved).await;
    assert_eq!(seen(&app, &stopped).await, ("Ada Test".into(), None));
    Ok(())
}

/// The website has no login page yet, so these routes log a User in and name them through the framework's guard.
fn with_website_login() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/website-login/{user}",
                    async |auth: Auth<User>, Bound(user): Bound<User>| auth.login(&user).await,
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
async fn a_website_user_stays_logged_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let operator = admin_user("su", "Ada").await?;
    let target = admin_user("admin", "Grace").await?;
    let website = app.get(format!("/website-login/{}", user.id)).await;
    let login = app
        .post(LOGIN)
        .from(LOGIN)
        .with_cookies_from(&website)
        .header("X-CSRF-TOKEN", website.cookie("XSRF-TOKEN").unwrap())
        .json(json!({ "email": operator.email, "password": PASSWORD }))
        .await;

    let started = start(&app, &login, &target).await;
    let during = app.get("/website-user").with_cookies_from(&started).await;
    assert_eq!(during.text(), user.email);

    let stopped = stop(&app, &started).await;
    let after = app.get("/website-user").with_cookies_from(&stopped).await;
    assert_eq!(after.text(), user.email);
    Ok(())
}

async fn token_of(id: u64) -> laravel::Result<Option<String>> {
    let admin_user = AdminUser::find_or_fail(id).await?;
    Ok(laravel::auth::Authenticatable::remember_token(&admin_user).map(str::to_owned))
}

fn removes_cookie(response: &TestResponse) -> bool {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|header| header.to_str().ok())
        .any(|header| header.starts_with(&format!("{COOKIE}=")) && header.contains("Max-Age=0"))
}
