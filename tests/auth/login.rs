use std::net::IpAddr;

use app::models::{AdminUser, Article, ArticleTranslation, Role, User};
use laravel::model::{create, update};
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
async fn invalid_credentials_and_an_inactive_admin_user_fail_with_the_same_message(
    app: Application,
) -> laravel::Result<()> {
    ada().await?;

    let inactive = AdminUser::factory().inactive().create().await?;

    for (email, password) in [
        ("ada@example.com", "Wr0ng!Passw0rd"),
        ("nobody@example.com", PASSWORD),
        (inactive.email.as_str(), "password"),
    ] {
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
async fn the_dashboard_carries_no_password_or_remember_token(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let login = log_in(&app, "ada@example.com", PASSWORD).await;

    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_dont_see_html(ada.password.as_str())
        .assert_dont_see_html("remember_token");

    Ok(())
}

#[laravel::test]
async fn a_website_user_has_no_access_to_the_admin_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(DASHBOARD).acting_as(&user).await.assert_redirect_to(LOGIN);

    Ok(())
}

async fn assert_login_error(app: &Application, response: &TestResponse, label: &str, retry_after: Option<u64>) {
    response.assert_redirect_to(LOGIN);
    app.get(LOGIN)
        .with_cookies_from(response)
        .await
        .assert_inertia()
        .component("Admin/Login")
        .equals("errors.email", label)
        .equals("retryAfter", json!(retry_after));
}

#[laravel::test]
async fn five_failures_lock_registered_and_unknown_emails_until_the_first_failure_expires(
    app: Application,
) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();
    let emails = ["ADA@example.com", "UNKNOWN@example.com"];
    for attempt in 0..5 {
        for email in emails {
            let response = log_in(&app, email, "wrong").await;
            assert_login_error(&app, &response, "login.failed", None).await;
        }
        if attempt == 0 {
            app.travel(8.seconds());
        }
    }

    for (elapsed, remaining, password) in [(2, 50, "wrong"), (2, 48, PASSWORD), (47, 1, PASSWORD)] {
        app.travel(elapsed.seconds());
        for email in emails {
            let response = log_in(&app, &email.to_lowercase(), password).await;
            assert_login_error(&app, &response, "login.throttle", Some(remaining)).await;
            app.get(DASHBOARD)
                .with_cookies_from(&response)
                .await
                .assert_redirect_to(LOGIN);
        }
    }

    app.travel(1.second());
    log_in(&app, "ada@example.com", PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);
    Ok(())
}

#[laravel::test]
async fn simultaneous_failures_all_count_towards_the_lock(app: Application) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();
    let fail = || log_in(&app, "ada@example.com", "wrong");

    let (first, second, third, fourth, fifth) = tokio::join!(fail(), fail(), fail(), fail(), fail());

    for response in [first, second, third, fourth, fifth] {
        assert_login_error(&app, &response, "login.failed", None).await;
    }
    let response = log_in(&app, "ada@example.com", PASSWORD).await;
    assert_login_error(&app, &response, "login.throttle", Some(60)).await;
    Ok(())
}

#[laravel::test]
async fn a_successful_login_clears_previous_failures(app: Application) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();
    for _ in 0..2 {
        for _ in 0..4 {
            let response = log_in(&app, "ada@example.com", "wrong").await;
            assert_login_error(&app, &response, "login.failed", None).await;
        }
        log_in(&app, "ada@example.com", PASSWORD)
            .await
            .assert_redirect_to(DASHBOARD);
    }
    Ok(())
}

#[laravel::test]
async fn the_lock_leaves_other_emails_and_addresses_free_to_log_in(app: Application) -> laravel::Result<()> {
    ada().await?;
    let other = AdminUser::factory().create().await?;
    app.freeze_second();
    for _ in 0..5 {
        log_in(&app, "ada@example.com", "wrong").await;
    }
    let response = log_in(&app, "ada@example.com", PASSWORD).await;
    assert_login_error(&app, &response, "login.throttle", Some(60)).await;

    log_in(&app, &other.email, "password")
        .await
        .assert_redirect_to(DASHBOARD);
    app.post(LOGIN)
        .from(LOGIN)
        .with_ip([203, 0, 113, 7])
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await
        .assert_redirect_to(DASHBOARD);

    Ok(())
}

async fn log_in_from(app: &Application, ip: &str, password: &str) -> TestResponse {
    app.post(LOGIN)
        .from(LOGIN)
        .with_ip(ip.parse::<IpAddr>().unwrap())
        .form([("email", "ada@example.com"), ("password", password)])
        .await
}

#[laravel::test]
async fn the_lock_covers_an_ipv6_network_and_a_single_ipv4_address(app: Application) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();
    for host in 1..=5 {
        for ip in [format!("2001:db8:0:1::{host}"), "203.0.113.7".to_owned()] {
            let response = log_in_from(&app, &ip, "wrong").await;
            assert_login_error(&app, &response, "login.failed", None).await;
        }
    }

    for ip in ["2001:db8:0:1:ffff::6", "203.0.113.7"] {
        let response = log_in_from(&app, ip, PASSWORD).await;
        assert_login_error(&app, &response, "login.throttle", Some(60)).await;
    }
    for ip in ["2001:db8:0:2::1", "203.0.113.8"] {
        log_in_from(&app, ip, PASSWORD).await.assert_redirect_to(DASHBOARD);
    }
    Ok(())
}

const PROXY: &str = "10.0.0.2";

fn behind_a_proxy() -> Application {
    app::testing::configure()
        .with_env("ERACMS_TRUSTED_PROXIES", "10.0.0.0/8, 192.0.2.1")
        .create()
}

async fn log_in_through(app: &Application, peer: &str, client: &str, password: &str) -> TestResponse {
    app.post(LOGIN)
        .from(LOGIN)
        .with_ip(peer.parse::<IpAddr>().unwrap())
        .header("x-forwarded-for", client)
        .form([("email", "ada@example.com"), ("password", password)])
        .await
}

#[laravel::test(app = behind_a_proxy)]
async fn behind_a_trusted_proxy_the_lock_holds_only_the_client_that_failed(app: Application) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();
    for _ in 0..5 {
        log_in_through(&app, PROXY, "203.0.113.7", "wrong").await;
    }

    let response = log_in_through(&app, PROXY, "203.0.113.7", PASSWORD).await;
    assert_login_error(&app, &response, "login.throttle", Some(60)).await;
    log_in_through(&app, PROXY, "203.0.113.8", PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);
    Ok(())
}

#[laravel::test]
async fn without_a_trusted_proxy_a_forged_address_does_not_escape_the_lock(app: Application) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();
    for host in 1..=5 {
        log_in_through(&app, PROXY, &format!("203.0.113.{host}"), "wrong").await;
    }

    let response = log_in_through(&app, PROXY, "203.0.113.6", PASSWORD).await;
    assert_login_error(&app, &response, "login.throttle", Some(60)).await;
    Ok(())
}

fn behind_a_proxy_that_passes_the_host_along() -> Application {
    app::testing::configure()
        .with_env("ERACMS_TRUSTED_PROXIES", PROXY)
        .with_env("ERACMS_TRUSTED_FORWARDED_HEADERS", "X-Forwarded-For, X-Forwarded-Proto")
        .create()
}

#[laravel::test(app = behind_a_proxy_that_passes_the_host_along)]
async fn a_forwarded_header_left_out_is_ignored_and_the_others_still_count(app: Application) -> laravel::Result<()> {
    ada().await?;
    app.freeze_second();

    let host = laravel::config().app.url.split_once("://").unwrap().1.to_owned();
    app.get("/en/")
        .with_ip(PROXY.parse::<IpAddr>().unwrap())
        .header("x-forwarded-proto", "https")
        .header("x-forwarded-host", "forged.example")
        .await
        .assert_head()
        .link("alternate", &format!("https://{host}/it/"));

    for _ in 0..5 {
        log_in_through(&app, PROXY, "203.0.113.7", "wrong").await;
    }
    log_in_through(&app, PROXY, "203.0.113.8", PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);
    Ok(())
}

#[test]
#[should_panic(expected = "ERACMS_TRUSTED_FORWARDED_HEADERS is invalid")]
fn an_unknown_forwarded_header_stops_the_application() {
    app::testing::configure()
        .with_env("ERACMS_TRUSTED_FORWARDED_HEADERS", "X-Forwarded-For,X-Real-IP")
        .create();
}

#[laravel::test]
async fn a_stored_email_that_was_never_normalized_still_logs_in(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    laravel::db::table("admin_users")
        .filter(laravel::db::col("id").eq(ada.id))
        .update(laravel::db::values! { email: " Ada@Example.com" })
        .await?;

    log_in(&app, "ada@example.com", PASSWORD)
        .await
        .assert_redirect_to(DASHBOARD);

    Ok(())
}

#[laravel::test]
async fn admin_pages_carry_no_website_locales(app: Application) {
    app.get(LOGIN)
        .await
        .assert_dont_see_html("rel=\"alternate\"")
        .assert_inertia()
        .missing("websiteLocales");
}

#[laravel::test]
async fn deactivating_a_logged_in_admin_user_makes_the_session_a_guest(app: Application) -> laravel::Result<()> {
    let mut admin_user = AdminUser::factory().create().await?;
    let login = log_in(&app, &admin_user.email, "password").await;
    login.assert_redirect_to(DASHBOARD);
    app.get(DASHBOARD).with_cookies_from(&login).await.assert_ok();

    update!(admin_user { is_active: false }).await?;

    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(LOGIN);
    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .header("accept", "application/json")
        .await
        .assert_status(401);
    app.get(LOGIN)
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Login");

    Ok(())
}

#[laravel::test]
async fn a_reactivated_admin_user_can_log_in_again(app: Application) -> laravel::Result<()> {
    let mut admin_user = AdminUser::factory().inactive().create().await?;
    assert!(!admin_user.is_active);
    log_in(&app, &admin_user.email, "password")
        .await
        .assert_redirect_to(LOGIN);

    update!(admin_user { is_active: true }).await?;

    let login = log_in(&app, &admin_user.email, "password").await;
    login.assert_redirect_to(DASHBOARD);
    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard");

    Ok(())
}

#[laravel::test]
async fn the_admin_interface_follows_the_locale_of_the_admin_user_and_defaults_to_english(
    app: Application,
) -> laravel::Result<()> {
    app.get(LOGIN)
        .await
        .assert_see_html("<html lang=\"en\">")
        .assert_inertia()
        .equals("adminLocale", "en");

    let mut admin_user = ada().await?;
    for (stored, shown) in [("it", "it"), ("en", "en"), ("xx", "en"), ("", "en")] {
        update!(admin_user { locale: stored }).await?;
        let response = log_in(&app, "ada@example.com", PASSWORD).await;
        app.get(DASHBOARD)
            .with_cookies_from(&response)
            .await
            .assert_see_html(&format!("<html lang=\"{shown}\">"))
            .assert_inertia()
            .equals("adminLocale", shown);
    }

    Ok(())
}

#[laravel::test]
async fn admin_errors_use_the_admin_locale_even_for_an_unknown_route(app: Application) -> laravel::Result<()> {
    let mut admin_user = ada().await?;
    update!(admin_user { locale: "it" }).await?;
    let login = log_in(&app, "ada@example.com", PASSWORD).await;
    let url = "/admin-era/not-a-route";

    app.get(url)
        .with_cookies_from(&login)
        .await
        .assert_not_found()
        .assert_see_html("<html lang=\"it\">")
        .assert_inertia()
        .component("Error")
        .equals("adminLocale", "it");

    app.get("/not-a-route")
        .with_cookies_from(&login)
        .await
        .assert_not_found()
        .assert_see_html("<html lang=\"en\">")
        .assert_inertia()
        .missing("adminLocale");

    Ok(())
}

#[laravel::test]
async fn admin_tab_titles_use_admin_labels(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::roles).await;
    let mut admin_user = ada().await?;
    update!(admin_user { locale: "it" }).await?;
    let su = Role::su().first_or_fail().await?;
    admin_user.roles().attach(&su).await?;
    let login = log_in(&app, "ada@example.com", PASSWORD).await;
    let article = create!(Article {
        translation: ArticleTranslation {
            locale: "en",
            title: "About us",
            slug: "about-us",
        },
    })
    .await?;
    let edit_url = format!("/admin-era/edit/articles/{}", article.id);

    for (url, title) in [
        ("/admin-era/list/articles", "Pagine · eraCmsRust"),
        ("/admin-era/create/articles", "Nuovo · Pagine · eraCmsRust"),
        (&edit_url, "About us · Pagine · eraCmsRust"),
    ] {
        app.get(url)
            .with_cookies_from(&login)
            .await
            .assert_ok()
            .assert_head()
            .title(title);
    }

    Ok(())
}
