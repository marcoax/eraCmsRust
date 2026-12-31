//! The newsletter form of the website's footer.

use crate::common::single_website_locale;
use app::mail::{NewsletterSubscriberEmail, NewsletterWelcomeEmail};
use app::models::{Newsletter, Setting};
use app::testing::with_active_languages;
use laravel::http::client;
use laravel::mail;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const PAGE: &str = "/en/news";
const PAGINA: &str = "/it/news";
const ACTION: &str = "/en/api/newsletter";

fn with_company_email() -> Application {
    app::testing::configure()
        .with_env("ERACMS_CONTACT_EMAIL", "office@example.test")
        .create()
}

fn without_company_email() -> Application {
    app::testing::configure().with_env("ERACMS_CONTACT_EMAIL", "").create()
}

fn without_newsletter() -> Application {
    app::testing::configure()
        .with_env("ERACMS_NEWSLETTER", "false")
        .create()
}

fn with_a_long_locale() -> Application {
    with_active_languages(app::testing::configure(), &["en", "it", "ace"])
        .with_envs([("ERACMS_CONTACT_EMAIL", ""), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

fn request() -> Value {
    json!({"email": "ada@example.test", "privacy": true})
}

fn with(field: &str, value: Value) -> Value {
    let mut request = request();
    request[field] = value;
    request
}

/// What the footer sends from `page`: an Inertia request with the session and CSRF token of a visit to it.
async fn submit_to(app: &Application, page: &str, action: &str, body: Value) -> TestResponse {
    let visit = app.get(page).await;
    app.post(action)
        .from(page)
        .with_cookies_from(&visit)
        .header("X-CSRF-TOKEN", visit.cookie("XSRF-TOKEN").unwrap())
        .json(body)
        .header("Accept", "text/html, application/xhtml+xml")
        .header("X-Requested-With", "XMLHttpRequest")
        .header("X-Inertia", "true")
        .header("X-Inertia-Error-Bag", "newsletter")
        .await
}

async fn submit(app: &Application, body: Value) -> TestResponse {
    submit_to(app, PAGE, ACTION, body).await
}

async fn captcha_keys() -> laravel::Result<()> {
    for (key, value) in [("captcha_site", "site-key"), ("captcha_secret", "secret-key")] {
        create!(Setting::factory() { key: key, value: value }).await?;
    }
    Ok(())
}

#[laravel::test(app = with_company_email)]
async fn a_subscription_keeps_the_locale_of_its_page_and_queues_both_emails(app: Application) -> laravel::Result<()> {
    app.get(PAGINA)
        .await
        .assert_inertia()
        .equals("footer.newsletter.action", "/it/api/newsletter")
        .missing("footer.newsletter.captchaKey");
    let mail = mail::fake();

    submit_to(&app, PAGINA, "/it/api/newsletter", request())
        .await
        .assert_redirect_to(PAGINA);

    let subscription = Newsletter::query().sole().await?;
    assert_eq!(
        (
            subscription.email.as_str(),
            subscription.locale.as_str(),
            subscription.coupon_code
        ),
        ("ada@example.test", "it", None)
    );
    mail.assert_queued_where::<NewsletterWelcomeEmail>(|queued| {
        queued.has_to("ada@example.test")
            && queued.subject().starts_with("Iscrizione alla Newsletter - ")
            && queued.html().unwrap_or_default().contains("Benvenuto nella community")
    });
    mail.assert_queued_where::<NewsletterSubscriberEmail>(|queued| {
        let html = queued.html().unwrap_or_default();
        queued.has_to("office@example.test")
            && html.contains("Gentile Amministratore")
            && html.contains("ada@example.test")
    });
    Ok(())
}

#[laravel::test(app = without_company_email)]
async fn without_a_company_address_only_the_welcome_is_queued(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    submit(&app, request()).await.assert_redirect_to(PAGE);

    app.assert_database_count("newsletters", 1).await;
    mail.assert_queued_times::<NewsletterWelcomeEmail>(1);
    mail.assert_queued_times::<NewsletterSubscriberEmail>(0);
    Ok(())
}

#[laravel::test(app = with_a_long_locale)]
async fn a_subscription_keeps_a_locale_longer_than_two_characters(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    submit_to(&app, "/ace/news", "/ace/api/newsletter", request())
        .await
        .assert_redirect_to("/ace/news");

    let subscription = Newsletter::query().sole().await?;
    assert_eq!(subscription.locale, "ace");
    mail.assert_queued_times::<NewsletterWelcomeEmail>(1);
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_one_website_locale_the_form_posts_without_a_prefix(app: Application) -> laravel::Result<()> {
    app.get("/news")
        .await
        .assert_inertia()
        .equals("footer.newsletter.action", "/api/newsletter");
    submit_to(&app, "/news", "/api/newsletter", request())
        .await
        .assert_redirect_to("/news");

    let subscription = Newsletter::query().sole().await?;
    assert_eq!(subscription.locale, "en");
    Ok(())
}

#[laravel::test(app = with_company_email)]
async fn a_refused_address_or_an_unaccepted_privacy_stores_and_sends_nothing(app: Application) -> laravel::Result<()> {
    create!(Newsletter::factory() { email: "taken@example.test" }).await?;
    let mail = mail::fake();
    for (field, value) in [
        ("email", json!("")),
        ("email", json!("not-an-address")),
        ("email", json!(format!("{}@example.test", "a".repeat(60)))),
        ("email", json!("Taken@Example.test")),
        ("privacy", json!(false)),
    ] {
        submit(&app, with(field, value))
            .await
            .assert_invalid_in("newsletter", &[field]);
    }
    app.assert_database_count("newsletters", 1).await;
    mail.assert_queued_times::<NewsletterWelcomeEmail>(0);
    mail.assert_queued_times::<NewsletterSubscriberEmail>(0);
    Ok(())
}

#[laravel::test]
async fn an_address_already_subscribed_is_reported_in_the_language_of_the_page(
    app: Application,
) -> laravel::Result<()> {
    create!(Newsletter::factory() { email: "ada@example.test" }).await?;
    let response = submit_to(&app, PAGINA, "/it/api/newsletter", request()).await;
    app.get(PAGINA)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("errors.newsletter.email", "L'email scelta è già presente");
    Ok(())
}

#[laravel::test]
async fn a_write_without_the_session_token_is_refused(app: Application) -> laravel::Result<()> {
    let visit = app.get(PAGE).await;
    let write = || {
        app.post(ACTION)
            .with_cookies_from(&visit)
            .header("sec-fetch-site", "same-origin")
            .json(request())
    };
    write().await.assert_forbidden();
    write().header("X-CSRF-TOKEN", "wrong").await.assert_forbidden();
    app.assert_database_count("newsletters", 0).await;
    Ok(())
}

#[laravel::test(app = with_company_email)]
async fn with_captcha_keys_only_a_token_google_accepts_subscribes(app: Application) -> laravel::Result<()> {
    captcha_keys().await?;
    let mail = mail::fake();
    app.get(PAGE)
        .await
        .assert_inertia()
        .equals("footer.newsletter.captchaKey", "site-key");
    let token = || with("captcha_token", json!("token"));

    let google = client::fake();
    submit(&app, request()).await.assert_invalid_in("newsletter", &["form"]);
    google.assert_sent_count(0);
    drop(google);

    for answer in [
        json!({"success": false}),
        json!({"success": true, "score": 0.5, "action": "newsletter"}),
        json!({"success": true, "score": 0.9, "action": "contact"}),
    ] {
        let _google = client::fake().with("www.google.com/*", answer);
        submit(&app, token()).await.assert_invalid_in("newsletter", &["form"]);
    }
    app.assert_database_count("newsletters", 0).await;
    mail.assert_queued_times::<NewsletterWelcomeEmail>(0);
    mail.assert_queued_times::<NewsletterSubscriberEmail>(0);
    Ok(())
}

#[laravel::test]
async fn an_unreachable_google_refuses_and_an_accepting_one_subscribes(app: Application) -> laravel::Result<()> {
    captcha_keys().await?;
    let token = || with("captcha_token", json!("token"));
    {
        let _google = client::fake().with("www.google.com/*", client::failed_connection());
        submit(&app, token()).await.assert_invalid_in("newsletter", &["form"]);
        app.assert_database_count("newsletters", 0).await;
    }

    let _google = client::fake().with(
        "www.google.com/*",
        json!({"success": true, "score": 0.6, "action": "newsletter"}),
    );
    submit(&app, token()).await.assert_redirect_to(PAGE);
    app.assert_database_count("newsletters", 1).await;
    Ok(())
}

#[laravel::test]
async fn the_sixth_submission_in_a_minute_is_refused_with_a_message(app: Application) -> laravel::Result<()> {
    for _ in 0..5 {
        submit(&app, json!({})).await;
    }
    let response = submit(&app, request()).await;
    response.assert_invalid_in("newsletter", &["form"]);
    app.get(PAGE)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals(
            "errors.newsletter.form",
            "Too many requests. Please try again in a minute.",
        );
    let response = submit_to(&app, PAGINA, "/it/api/newsletter", request()).await;
    app.get(PAGINA)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("errors.newsletter.form", "Troppe richieste. Riprova tra un minuto.");
    app.assert_database_count("newsletters", 0).await;
    Ok(())
}

#[laravel::test(app = without_newsletter)]
async fn with_the_capability_off_there_is_no_form_and_the_route_refuses(app: Application) -> laravel::Result<()> {
    app.get(PAGE).await.assert_inertia().missing("footer.newsletter");

    app.post(ACTION)
        .form([("email", "ada@example.test")])
        .await
        .assert_redirect_to("/");
    app.post(ACTION).json(request()).await.assert_not_found();
    app.assert_database_count("newsletters", 0).await;
    Ok(())
}
