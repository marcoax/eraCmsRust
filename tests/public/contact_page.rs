//! The Contacts page of the website and its form.

use crate::common::single_website_locale;
use app::mail::ContactRequestEmail;
use app::models::{Article, ArticleInput, ArticleTextInput, Contact, Setting, sent};
use laravel::http::client;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const PAGE: &str = "/en/contacts";
const PAGINA: &str = "/it/contatti";

fn with_company_email() -> Application {
    app::testing::configure()
        .with_env("ERACMS_CONTACT_EMAIL", "office@example.test")
        .create()
}

fn without_company_email() -> Application {
    app::testing::configure().with_env("ERACMS_CONTACT_EMAIL", "").create()
}

fn without_form() -> Application {
    app::testing::configure()
        .with_env("ERACMS_CONTACT_FORM", "false")
        .create()
}

fn request() -> Value {
    json!({
        "name": "Ada",
        "surname": "Lovelace",
        "email": "ada@example.test",
        "phone": "+39 035 1",
        "company": "Engines Ltd",
        "subject": "A question",
        "message": "First line\n<b>second</b>",
        "privacy": true,
    })
}

fn with(field: &str, value: Value) -> Value {
    let mut request = request();
    request[field] = value;
    request
}

/// What the page's form sends: an Inertia request with the session and CSRF token of a visit to `page`.
async fn submit(app: &Application, page: &str, body: Value) -> TestResponse {
    let visit = app.get(page).await;
    app.post(page)
        .from(page)
        .with_cookies_from(&visit)
        .header("X-CSRF-TOKEN", visit.cookie("XSRF-TOKEN").unwrap())
        .json(body)
        .header("Accept", "text/html, application/xhtml+xml")
        .header("X-Requested-With", "XMLHttpRequest")
        .header("X-Inertia", "true")
        .await
}

fn article() -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: sent("contacts"),
        description: sent("<p>Write to us</p>"),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: sent("Scrivici"),
                    slug: sent("contatti"),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..ArticleInput::titled("Reach us")
    }
}

async fn setting(key: &str, value: &str) -> laravel::Result<()> {
    create!(Setting::factory() { key: key, value: value }).await?;
    Ok(())
}

async fn captcha_keys() -> laravel::Result<()> {
    setting("captcha_site", "site-key").await?;
    setting("captcha_secret", "secret-key").await
}

#[laravel::test]
async fn the_page_answers_without_its_article_and_links_the_two_addresses(app: Application) -> laravel::Result<()> {
    app.get(PAGE)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Contacts")
        .equals("title", "Contacts")
        .equals("form.action", PAGE)
        .equals("websiteLocales.1.href", PAGINA)
        .missing("form.captchaKey")
        .missing("description")
        .missing("map");
    app.get(PAGINA)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("title", "Contatti")
        .equals("websiteLocales.0.href", PAGE);
    Ok(())
}

#[laravel::test]
async fn a_published_article_gives_the_title_and_text_and_a_draft_gives_neither(
    app: Application,
) -> laravel::Result<()> {
    let mut article = Article::compose(article()).await?;
    app.get(PAGE)
        .await
        .assert_inertia()
        .component("Contacts")
        .equals("title", "Reach us")
        .equals("description", "<p>Write to us</p>")
        .equals("currentArticle.id", article.id);
    app.get(PAGINA).await.assert_inertia().equals("title", "Scrivici");

    update!(article { is_active: false }).await?;
    app.get(PAGE)
        .await
        .assert_inertia()
        .equals("title", "Contacts")
        .missing("description");
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_one_website_locale_the_page_has_no_prefix_and_still_replaces_the_article(
    app: Application,
) -> laravel::Result<()> {
    app.get("/contacts")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Contacts")
        .equals("form.action", "/contacts");
    Ok(())
}

#[laravel::test(app = with_company_email)]
async fn a_valid_request_is_stored_unread_and_emailed_to_the_company(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    submit(&app, PAGINA, request()).await.assert_redirect_to(PAGINA);

    let contact = Contact::query().sole().await?;
    assert_eq!(
        (contact.company.as_deref(), contact.status, contact.message.as_str()),
        (Some("Engines Ltd"), false, "First line\n<b>second</b>")
    );
    mail.assert_queued_times::<ContactRequestEmail>(1);
    mail.assert_queued_where::<ContactRequestEmail>(|queued| {
        let html = queued.html().unwrap_or_default();
        queued.has_to("office@example.test")
            && queued.subject() == "Nuova richiesta informazioni da: Ada Engines Ltd"
            && [
                "Ada Lovelace",
                "Engines Ltd",
                "ada@example.test",
                "+39 035 1",
                "A question",
            ]
            .iter()
            .all(|value| html.contains(value))
            && html.contains("First line<br>")
            && html.contains("&lt;b&gt;second")
            && !html.contains("<b>second")
    });
    Ok(())
}

#[laravel::test(app = without_company_email)]
async fn without_a_company_address_the_request_is_stored_and_no_email_is_queued(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    submit(&app, PAGE, request()).await.assert_redirect_to(PAGE);

    app.assert_database_count("contacts", 1).await;
    mail.assert_queued_times::<ContactRequestEmail>(0);
    Ok(())
}

#[laravel::test(app = with_company_email)]
async fn an_invalid_request_stores_and_sends_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    for (field, value) in [
        ("name", json!("")),
        ("surname", json!(null)),
        ("email", json!("not-an-address")),
        ("phone", json!("")),
        ("company", json!("c".repeat(256))),
    ] {
        submit(&app, PAGE, with(field, value))
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    app.assert_database_count("contacts", 0).await;
    mail.assert_queued_times::<ContactRequestEmail>(0);
    Ok(())
}

#[laravel::test]
async fn the_long_fields_and_the_privacy_checkbox_are_checked_too(app: Application) -> laravel::Result<()> {
    for (field, value) in [
        ("email", json!(format!("{}@example.test", "a".repeat(60)))),
        ("subject", json!("")),
        ("message", json!("m".repeat(5001))),
        ("privacy", json!(false)),
    ] {
        submit(&app, PAGE, with(field, value))
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    app.assert_database_count("contacts", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_write_without_the_session_token_is_refused(app: Application) -> laravel::Result<()> {
    let visit = app.get(PAGE).await;
    let write = || {
        app.post(PAGE)
            .with_cookies_from(&visit)
            .header("sec-fetch-site", "same-origin")
            .json(request())
    };
    write().await.assert_forbidden();
    write().header("X-CSRF-TOKEN", "wrong").await.assert_forbidden();
    app.assert_database_count("contacts", 0).await;
    Ok(())
}

#[laravel::test(app = with_company_email)]
async fn with_captcha_keys_only_a_token_google_accepts_stores_the_request(app: Application) -> laravel::Result<()> {
    captcha_keys().await?;
    let mail = mail::fake();
    app.get(PAGE)
        .await
        .assert_inertia()
        .equals("form.captchaKey", "site-key")
        .missing("form.captchaSecret");

    let google = client::fake();
    submit(&app, PAGE, request())
        .await
        .assert_redirect_back_with_errors(&["form"]);
    google.assert_sent_count(0);
    drop(google);

    for answer in [
        json!({"success": false}),
        json!({"success": true, "score": 0.5, "action": "contact"}),
        json!({"success": true, "score": 0.9, "action": "newsletter"}),
    ] {
        let _google = client::fake().with("www.google.com/*", answer);
        submit(&app, PAGE, with("captcha_token", json!("token")))
            .await
            .assert_redirect_back_with_errors(&["form"]);
    }
    app.assert_database_count("contacts", 0).await;
    mail.assert_queued_times::<ContactRequestEmail>(0);
    Ok(())
}

#[laravel::test]
async fn an_unreachable_google_refuses_and_an_accepting_one_stores(app: Application) -> laravel::Result<()> {
    captcha_keys().await?;
    let token = || with("captcha_token", json!("token"));
    {
        let _google = client::fake().with("www.google.com/*", client::failed_connection());
        submit(&app, PAGE, token())
            .await
            .assert_redirect_back_with_errors(&["form"]);
        app.assert_database_count("contacts", 0).await;
    }

    let _google = client::fake().with(
        "www.google.com/*",
        json!({"success": true, "score": 0.6, "action": "contact"}),
    );
    submit(&app, PAGE, token()).await.assert_redirect_to(PAGE);
    app.assert_database_count("contacts", 1).await;
    Ok(())
}

#[laravel::test]
async fn the_sixth_submission_in_a_minute_is_refused_whatever_the_outcome_of_the_others(
    app: Application,
) -> laravel::Result<()> {
    for _ in 0..5 {
        submit(&app, PAGE, json!({})).await;
    }
    submit(&app, PAGE, request())
        .await
        .assert_redirect_back_with_errors(&["form"]);
    app.assert_database_count("contacts", 0).await;
    Ok(())
}

#[laravel::test(app = without_form)]
async fn with_the_capability_off_the_page_keeps_its_text_and_the_route_refuses(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(article()).await?;
    app.get(PAGE)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("description", "<p>Write to us</p>")
        .missing("form");

    app.post(PAGE).form([("name", "Ada")]).await.assert_redirect_to("/");
    app.post(PAGE).json(request()).await.assert_not_found();
    app.assert_database_count("contacts", 0).await;
    Ok(())
}

#[laravel::test]
async fn the_map_needs_valid_coordinates(app: Application) -> laravel::Result<()> {
    setting("GMAPS_KEY", "maps-key").await?;
    app.get(PAGE).await.assert_inertia().missing("map");
    setting("LAT", "45.6").await?;
    app.get(PAGE).await.assert_inertia().missing("map");
    setting("LNG", "200").await?;
    app.get(PAGE).await.assert_inertia().missing("map");

    let mut longitude = Setting::query().filter(Setting::key.eq("LNG")).sole().await?;
    update!(longitude { value: "9.7" }).await?;
    app.get(PAGE)
        .await
        .assert_inertia()
        .equals("map.key", "maps-key")
        .equals("map.lat", 45.6)
        .equals("map.lng", 9.7);
    Ok(())
}

#[laravel::test]
async fn the_map_follows_the_key_setting(app: Application) -> laravel::Result<()> {
    setting("LAT", "45.6").await?;
    setting("LNG", "9.7").await?;
    app.get(PAGE).await.assert_inertia().missing("map");

    setting("GMAPS_KEY", "  ").await?;
    app.get(PAGE).await.assert_inertia().missing("map");

    let mut key = Setting::query().filter(Setting::key.eq("GMAPS_KEY")).sole().await?;
    for value in ["first-key", "second-key"] {
        update!(key { value: value }).await?;
        app.get(PAGE).await.assert_inertia().equals("map.key", value);
    }
    update!(key { value: "" }).await?;
    app.get(PAGE).await.assert_inertia().missing("map");
    Ok(())
}
