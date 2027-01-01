use crate::common;
use app::mail::AdminResetPasswordEmail;
use app::models::{AdminUser, User};
use laravel::auth::Auth;
use laravel::mail;
use laravel::model::{create, update};
use laravel::routing::Bound;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";
const FORGOT: &str = "/admin-era/password/reset";
const SEND: &str = "/admin-era/password/email";
const PASSWORD: &str = "Str0ng!Passw0rd";
const NEW_PASSWORD: &str = "An0ther!Passw0rd";

async fn ada() -> laravel::Result<AdminUser> {
    create!(AdminUser {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await
}

/// A guest's request with the session and CSRF token the request form gave the browser.
async fn with_token(app: &Application, path: &str, request: TestRequest) -> TestRequest {
    common::authenticated(request, &app.get(path).await)
}

async fn ask_link(app: &Application, email: &str) -> TestResponse {
    with_token(app, FORGOT, app.post(SEND))
        .await
        .from(FORGOT)
        .form([("email", email)])
        .await
}

/// The link of each email queued so far, as path and query.
fn links(mail: &mail::MailFake) -> Vec<String> {
    mail.queued::<AdminResetPasswordEmail>()
        .iter()
        .map(|queued| {
            let url = &queued.mailable().url;
            url.strip_prefix(&laravel::config().app.url)
                .unwrap_or_else(|| panic!("{url} is not on APP_URL"))
                .to_owned()
        })
        .collect()
}

fn token_of(link: &str) -> &str {
    let path = link.split('?').next().unwrap();
    path.rsplit('/').next().unwrap()
}

async fn reset(app: &Application, email: &str, token: &str, password: &str) -> TestResponse {
    with_token(app, FORGOT, app.post(FORGOT))
        .await
        .from(FORGOT)
        .form([
            ("token", token),
            ("email", email),
            ("password", password),
            ("password_confirmation", password),
        ])
        .await
}

async fn log_in(app: &Application, password: &str) -> TestResponse {
    app.post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", password)])
        .await
}

async fn assert_refused(app: &Application, response: &TestResponse) {
    response.assert_redirect_to(FORGOT);
    app.get(FORGOT)
        .with_cookies_from(response)
        .await
        .assert_inertia()
        .equals("errors.email", "passwordReset.token");
}

#[laravel::test]
async fn an_admin_user_follows_the_emailed_link_to_a_new_password_and_the_dashboard(
    app: Application,
) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let old_session = log_in(&app, PASSWORD).await;

    ask_link(&app, "  ADA@Example.com ").await.assert_redirect_to(FORGOT);

    mail.assert_queued_to::<AdminResetPasswordEmail>("ada@example.com");
    let link = links(&mail).remove(0);
    app.get(&link)
        .await
        .assert_inertia()
        .component("Admin/ResetPassword")
        .equals("email", "ada@example.com")
        .equals("token", token_of(&link))
        .equals("passwordMinLength", 10);

    let response = reset(&app, "ada@example.com", token_of(&link), NEW_PASSWORD).await;

    response.assert_redirect_to(DASHBOARD);
    app.get(DASHBOARD).with_cookies_from(&response).await.assert_ok();
    app.get(DASHBOARD)
        .with_cookies_from(&old_session)
        .await
        .assert_redirect_to(LOGIN);
    log_in(&app, PASSWORD).await.assert_redirect_to(LOGIN);
    log_in(&app, NEW_PASSWORD).await.assert_redirect_to(DASHBOARD);
    assert_refused(&app, &reset(&app, "ada@example.com", token_of(&link), PASSWORD).await).await;

    Ok(())
}

#[laravel::test]
async fn registered_unknown_and_inactive_emails_get_the_same_answer(app: Application) -> laravel::Result<()> {
    ada().await?;
    let inactive = AdminUser::factory().inactive().create().await?;
    let mail = mail::fake();

    for email in ["ada@example.com", "nobody@example.com", inactive.email.as_str()] {
        let response = ask_link(&app, email).await;

        response.assert_redirect_to(FORGOT);
        app.get(FORGOT)
            .with_cookies_from(&response)
            .await
            .assert_inertia()
            .component("Admin/ForgotPassword")
            .equals("status", "passwordReset.sent")
            .equals("errors", json!({}));
    }

    assert_eq!(links(&mail).len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_link_expires_after_sixty_minutes(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    app.freeze_second();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);

    app.travel(61.minutes());

    assert_refused(
        &app,
        &reset(&app, "ada@example.com", token_of(&link), NEW_PASSWORD).await,
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn one_email_leaves_each_minute_and_the_newest_link_replaces_the_older(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    app.freeze_second();
    ask_link(&app, "ada@example.com").await;
    app.travel(59.seconds());
    ask_link(&app, "ada@example.com").await;
    assert_eq!(links(&mail).len(), 1);

    app.travel(1.second());
    ask_link(&app, "ada@example.com").await;
    let sent = links(&mail);
    assert_eq!(sent.len(), 2);

    assert_refused(
        &app,
        &reset(&app, "ada@example.com", token_of(&sent[0]), NEW_PASSWORD).await,
    )
    .await;
    reset(&app, "ada@example.com", token_of(&sent[1]), NEW_PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);

    Ok(())
}

#[laravel::test]
async fn a_link_stops_working_for_a_deactivated_admin_user_and_for_another_email(
    app: Application,
) -> laravel::Result<()> {
    let mut ada = ada().await?;
    let other = AdminUser::factory().create().await?;
    let mail = mail::fake();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);

    assert_refused(&app, &reset(&app, &other.email, token_of(&link), NEW_PASSWORD).await).await;
    update!(ada { is_active: false }).await?;
    assert_refused(
        &app,
        &reset(&app, "ada@example.com", token_of(&link), NEW_PASSWORD).await,
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_link_stops_working_once_the_password_changes(app: Application) -> laravel::Result<()> {
    let mut ada = ada().await?;
    let mail = mail::fake();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);

    update!(ada { password: NEW_PASSWORD }).await?;

    assert_refused(&app, &reset(&app, "ada@example.com", token_of(&link), PASSWORD).await).await;
    log_in(&app, NEW_PASSWORD).await.assert_redirect_to(DASHBOARD);
    Ok(())
}

#[laravel::test]
async fn a_refused_password_leaves_the_link_usable(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);

    let response = reset(&app, "ada@example.com", token_of(&link), "short").await;

    response.assert_redirect_to(FORGOT);
    app.get(DASHBOARD)
        .with_cookies_from(&response)
        .await
        .assert_redirect_to(LOGIN);
    reset(&app, "ada@example.com", token_of(&link), NEW_PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);

    Ok(())
}

#[laravel::test]
async fn of_two_simultaneous_submissions_of_a_link_only_one_succeeds(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);

    let (first, second) = tokio::join!(
        reset(&app, "ada@example.com", token_of(&link), NEW_PASSWORD),
        reset(&app, "ada@example.com", token_of(&link), "Th1rd!Passw0rd"),
    );

    let succeeded = [first, second]
        .iter()
        .filter(|response| {
            response
                .header("location")
                .is_some_and(|location| location.ends_with(DASHBOARD))
        })
        .count();
    assert_eq!(succeeded, 1);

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
async fn a_website_user_stays_logged_in_through_a_reset(app: Application) -> laravel::Result<()> {
    ada().await?;
    let user = User::factory().create().await?;
    let mail = mail::fake();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);
    let website = app.get(format!("/website-login/{}", user.id)).await;
    let page = app.get(FORGOT).with_cookies_from(&website).await;

    let response = common::authenticated(app.post(FORGOT), &page)
        .form([
            ("token", token_of(&link)),
            ("email", "ada@example.com"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await;

    response.assert_redirect_to(DASHBOARD);
    let website_user = app.get("/website-user").with_cookies_from(&response).await;
    assert_eq!(website_user.text(), user.email);

    Ok(())
}

#[laravel::test]
async fn the_email_is_written_in_the_admin_locale(app: Application) -> laravel::Result<()> {
    let mut ada = ada().await?;
    let mail = mail::fake();
    app.freeze_second();

    for (locale, subject, greeting) in [
        ("en", "User Reset Password Notification", "Hallo there!"),
        ("it", "Notifica richiesta reset password", "Ciao,"),
    ] {
        update!(ada { locale: locale }).await?;
        ask_link(&app, "ada@example.com").await;
        app.travel(1.minute());

        let queued = mail.queued::<AdminResetPasswordEmail>();
        let email = queued.last().unwrap();
        assert!(email.subject().starts_with(subject), "{}", email.subject());
        let html = email.html().unwrap_or_default();
        assert!(html.contains(greeting));
        if locale == "it" {
            assert!(html.contains("incolla questo URL nel browser"));
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_link_ignores_a_forged_host(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    with_token(&app, FORGOT, app.post(SEND))
        .await
        .header("host", "evil.example")
        .form([("email", "ada@example.com")])
        .await;

    assert!(links(&mail)[0].starts_with("/admin-era/password/reset/"));

    Ok(())
}

#[laravel::test]
async fn the_writes_need_a_csrf_token(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    for url in [SEND, FORGOT] {
        app.post(url)
            .header("sec-fetch-site", "same-origin")
            .form([("email", "ada@example.com")])
            .await
            .assert_status(403);
    }

    assert!(links(&mail).is_empty());

    Ok(())
}

#[laravel::test]
async fn a_logged_in_admin_user_is_sent_from_the_reset_pages_to_the_dashboard(app: Application) -> laravel::Result<()> {
    ada().await?;
    let session = log_in(&app, PASSWORD).await;

    for url in [FORGOT, "/admin-era/password/reset/any-token"] {
        app.get(url)
            .with_cookies_from(&session)
            .await
            .assert_redirect_to(DASHBOARD);
    }

    Ok(())
}

fn custom_admin_path() -> Application {
    app::testing::configure()
        .with_env("ERACMS_ADMIN_PATH", "pannello-2026")
        .create()
}

#[laravel::test(app = custom_admin_path)]
async fn the_link_respects_a_custom_admin_path(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    with_token(
        &app,
        "/pannello-2026/password/reset",
        app.post("/pannello-2026/password/email"),
    )
    .await
    .form([("email", "ada@example.com")])
    .await;

    assert!(links(&mail)[0].starts_with("/pannello-2026/password/reset/"));

    Ok(())
}

fn unavailable_queue() -> Application {
    app::testing::configure()
        .with_env("QUEUE_CONNECTION", "database")
        .with_env("DB_QUEUE_TABLE", "unavailable_jobs")
        .create()
}

#[laravel::test(app = unavailable_queue)]
async fn failed_queueing_keeps_the_same_answer_and_allows_an_immediate_retry(app: Application) -> laravel::Result<()> {
    ada().await?;
    let response = ask_link(&app, "ada@example.com").await;
    response.assert_redirect_to(FORGOT);
    app.get(FORGOT)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("status", "passwordReset.sent")
        .equals("errors", json!({}));

    let mail = mail::fake();
    ask_link(&app, "ada@example.com").await;
    mail.assert_queued_to::<AdminResetPasswordEmail>("ada@example.com");
    Ok(())
}

#[laravel::test]
async fn redeeming_a_link_keeps_the_original_resend_deadline(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    app.freeze_second();
    ask_link(&app, "ada@example.com").await;
    let link = links(&mail).remove(0);
    app.travel(59.seconds());
    reset(&app, "ada@example.com", token_of(&link), NEW_PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);
    ask_link(&app, "ada@example.com").await;
    assert_eq!(links(&mail).len(), 1);
    app.travel(1.second());
    ask_link(&app, "ada@example.com").await;
    assert_eq!(links(&mail).len(), 2);
    Ok(())
}

#[laravel::test]
async fn both_reset_pages_follow_the_browser_language(app: Application) {
    for path in [FORGOT, "/admin-era/password/reset/example"] {
        for (language, locale) in [("it-IT,it;q=0.9,en;q=0.8", "it"), ("en", "en"), ("xx", "en")] {
            app.get(path)
                .header("accept-language", language)
                .await
                .assert_inertia()
                .equals("adminLocale", locale);
        }
    }
}

#[laravel::test]
async fn both_forms_reject_a_malformed_email(app: Application) {
    for response in [
        ask_link(&app, "invalid").await,
        reset(&app, "invalid", "unused", NEW_PASSWORD).await,
    ] {
        response.assert_redirect_to(FORGOT);
        app.get(FORGOT)
            .with_cookies_from(&response)
            .await
            .assert_inertia()
            .equals("errors.email", "list.emailInvalid");
    }
}

#[laravel::test]
async fn a_reset_ends_the_remembered_logins(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let login = app
        .post(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD), ("remember", "1")])
        .await;
    let cookie = login.cookie("remember_admin").expect("the remember cookie");
    app.get(DASHBOARD).cookie("remember_admin", &cookie).await.assert_ok();

    ask_link(&app, "ada@example.com").await;
    reset(&app, "ada@example.com", token_of(&links(&mail)[0]), NEW_PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);

    app.get(DASHBOARD)
        .cookie("remember_admin", &cookie)
        .await
        .assert_redirect_to(LOGIN);

    Ok(())
}

#[laravel::test(app = common::with_a_replica)]
async fn a_replica_behind_the_deactivation_sends_no_link(app: Application) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    let mut ada = ada().await?;
    common::copy_to_replica(&app).await?;
    let mail = mail::fake();

    update!(ada { is_active: false }).await?;
    ask_link(&app, &ada.email).await.assert_redirect_to(FORGOT);

    assert!(links(&mail).is_empty());

    Ok(())
}

#[laravel::test(app = common::with_a_replica)]
async fn a_replica_behind_the_deactivation_resets_no_password(app: Application) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    let mut ada = ada().await?;
    common::copy_to_replica(&app).await?;
    let mail = mail::fake();
    ask_link(&app, &ada.email).await;
    let link = links(&mail).remove(0);

    update!(ada { is_active: false }).await?;
    let response = reset(&app, &ada.email, token_of(&link), NEW_PASSWORD).await;

    assert_refused(&app, &response).await;

    Ok(())
}
