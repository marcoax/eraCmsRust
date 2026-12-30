use std::panic::catch_unwind;

use crate::common::{PASSWORD, authenticated, edit_article, primary_italian};
use app::models::{AdminUser, Article, ArticleInput, News, NewsTranslation, Tag, TagTranslation, sent};
use app::seeders;
use app::testing::{on_empty_database_for_pages, with_active_languages};
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn website_addresses_and_metadata_follow_the_url(app: Application) {
    app.get("/").await.assert_found().assert_redirect_to("/en/");

    let origin = &laravel::config().app.url;
    for (locale, other) in [("en", "it"), ("it", "en")] {
        let response = app
            .get(format!("/{locale}/"))
            .header("Accept-Language", other)
            .cookie("locale", other)
            .await;
        response
            .assert_ok()
            .assert_see_html(&format!("<html lang=\"{locale}\">"));
        response.assert_head().link("alternate", &format!("{origin}/{other}/"));
        response.assert_see_html(&format!("hreflang=\"{other}\""));
        response
            .assert_inertia()
            .component("ComingSoon")
            .equals("websiteLocale", locale)
            .missing("labels")
            .equals(
                "websiteLocales",
                json!([{"locale": "en", "name": "English", "href": "/en/"}, {"locale": "it", "name": "italiano", "href": "/it/"}]),
            );
    }

    app.get("/fr/").await.assert_not_found();
    app.get("/fr/news").await.assert_not_found();
    app.get("/it/api/version").await.assert_not_found();
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn alternate_addresses_keep_the_rest_of_the_page_url(app: Application) {
    app.get("/it/missing/page?tab=2")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("websiteLocale", "it")
        .equals(
            "websiteLocales",
            json!([
                {"locale": "en", "name": "English", "href": "/en/missing/page?tab=2"},
                {"locale": "it", "name": "italiano", "href": "/it/missing/page?tab=2"}
            ]),
        );
}

#[laravel::test(app = primary_italian)]
async fn the_root_redirect_uses_the_configured_primary_locale(app: Application) {
    app.get("/").await.assert_found().assert_redirect_to("/it/");
}

fn only_italian() -> Application {
    app::testing::configure()
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

#[laravel::test(app = only_italian)]
async fn a_single_website_locale_keeps_unprefixed_addresses_without_alternates(app: Application) {
    let response = app.get("/").await;
    response
        .assert_ok()
        .assert_see_html("<html lang=\"it\">")
        .assert_dont_see_html("rel=\"alternate\"");
    response
        .assert_inertia()
        .component("ComingSoon")
        .equals("websiteLocale", "it")
        .missing("websiteLocales");
    app.get("/it/").await.assert_not_found();
    app.get("/en/").await.assert_not_found();
}

/// Interlingua has neither website Labels nor translated paths.
fn three_languages() -> Application {
    with_active_languages(app::testing::configure(), &["en", "ia", "it"])
        .with_env("WEBSITE_PRIMARY_LOCALE", "it")
        .create()
}

fn selector(paths: [&str; 3]) -> Value {
    let [en, it, ia] = paths;
    json!([
        {"locale": "en", "name": "English", "href": en},
        {"locale": "ia", "name": "interlingua", "href": ia},
        {"locale": "it", "name": "italiano", "href": it}
    ])
}

#[laravel::test(app = three_languages)]
async fn every_website_locale_has_its_addresses_and_the_selector_links_them(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        is_active: true,
        slug: sent("about"),
        title: Some("About".into()),
        ..Default::default()
    })
    .await?;
    let news = create!(News { is_active: true }).await?;
    let tag = create!(Tag {
        slug: Some("events".to_owned()),
    })
    .await?;
    for locale in ["en", "ia", "it"] {
        create!(NewsTranslation {
            news_id: news.id,
            locale: locale,
            title: "Opening",
            slug: format!("opening-{locale}"),
        })
        .await?;
        create!(TagTranslation {
            tag_id: tag.id,
            locale: locale,
            title: "Events",
        })
        .await?;
    }

    for (path, links) in [
        ("/ia/", selector(["/en/", "/it/", "/ia/"])),
        (
            "/ia/news?page=1",
            selector(["/en/news?page=1", "/it/news?page=1", "/ia/news?page=1"]),
        ),
        (
            "/ia/news/tags/events",
            selector(["/en/news/tags/events", "/it/news/tags/events", "/ia/news/tags/events"]),
        ),
        (
            "/ia/news/opening-ia",
            selector(["/en/news/opening-en", "/it/news/opening-it", "/ia/news/opening-ia"]),
        ),
        (
            "/ia/contacts",
            selector(["/en/contacts", "/it/contatti", "/ia/contacts"]),
        ),
        (
            "/it/contatti",
            selector(["/en/contacts", "/it/contatti", "/ia/contacts"]),
        ),
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("websiteLocales", links);
    }
    // The Article has its text in the Primary Locale alone.
    app.get("/it/about").await.assert_ok().assert_inertia().equals(
        "websiteLocales",
        json!([{"locale": "it", "name": "italiano", "href": "/it/about"}]),
    );
    app.get("/ia/about").await.assert_not_found();
    app.get("/ia/contatti").await.assert_not_found();
    app.get("/ia/")
        .await
        .assert_inertia()
        .equals("footer.newsletter.action", "/ia/api/newsletter");

    Ok(())
}

/// The same site started again, with other languages: `database` outlives each start.
fn restarted_on(database: &str, codes: &'static [&'static str], multilingual: &str) -> Application {
    with_active_languages(on_empty_database_for_pages("testing"), codes)
        .with_envs([("DATABASE_URL", database), ("ERACMS_LANG_ENABLED", multilingual)])
        .create()
}

#[laravel::test]
async fn a_language_turned_off_hides_its_texts_and_turned_on_again_brings_them_back() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let database = format!("sqlite://{}?mode=rwc", directory.path().join("site.sqlite").display());
    const THREE: &[&str] = &["en", "it", "fr"];
    let mut input = json!({
        "title": "About", "slug": "about", "sort": 1, "is_active": true,
        "secondary": { "it": { "title": "Chi siamo", "slug": "chi-siamo" }, "fr": { "title": "Qui", "slug": "qui" } },
    });

    let app = restarted_on(&database, THREE, "true");
    app.command("migrate --force").await.assert_successful();
    let edit = app
        .scope(async || {
            seeders::roles().await?;
            create!(AdminUser::factory().su() { email: EMAIL, password: PASSWORD }).await?;
            let session = log_in(&app).await;
            authenticated(app.post("/admin-era/create/articles").json(input.clone()), &session)
                .await
                .assert_redirect();
            Ok::<_, laravel::Error>(edit_article(Article::query().sole().await?.id))
        })
        .await
        .unwrap();
    app.get("/fr/qui").await.assert_ok();

    // Each start without French saves the Article too: saving must not delete what the form does not show.
    for (codes, multilingual, locales, shown, hidden) in [
        (
            &["en", "it"][..],
            "true",
            json!(["en", "it"]),
            "/it/chi-siamo",
            "/fr/qui",
        ),
        (THREE, "false", json!(["en"]), "/about", "/qui"),
    ] {
        let app = restarted_on(&database, codes, multilingual);
        app.get(shown).await.assert_ok();
        app.get(hidden).await.assert_not_found();
        app.get("/fr/").await.assert_not_found();
        let session = log_in(&app).await;
        app.get(&edit)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("locales", locales)
            .missing("values.secondary.fr");
        input["secondary"].as_object_mut().unwrap().remove("fr");
        if multilingual == "false" {
            input["secondary"].as_object_mut().unwrap().clear();
        }
        authenticated(app.put(&edit).json(input.clone()), &session)
            .await
            .assert_redirect();
    }

    let app = restarted_on(&database, THREE, "true");
    for (address, title) in [
        ("/en/about", "About"),
        ("/it/chi-siamo", "Chi siamo"),
        ("/fr/qui", "Qui"),
    ] {
        app.get(address)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("article.title", title);
    }
    let session = log_in(&app).await;
    app.get(&edit)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("locales", json!(["en", "fr", "it"]))
        .equals("values.secondary.it.title", "Chi siamo")
        .equals("values.secondary.fr.title", "Qui");
}

const EMAIL: &str = "ada@example.org";

async fn log_in(app: &Application) -> TestResponse {
    app.post("/admin-era/login")
        .from("/admin-era/login")
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await
}

fn started(builder: ApplicationBuilder, envs: &[(&'static str, &'static str)]) {
    let _ = builder.with_envs(envs.iter().copied()).try_create();
}

#[test]
#[should_panic(expected = "WEBSITE_PRIMARY_LOCALE `fr` is not an active language. Set one of: en, it.")]
fn startup_rejects_a_primary_locale_that_is_not_active() {
    started(app::testing::configure(), &[("WEBSITE_PRIMARY_LOCALE", "fr")]);
}

#[test]
#[should_panic(expected = "WEBSITE_PRIMARY_LOCALE `fr` is not an active language")]
fn startup_rejects_an_inactive_primary_locale_with_the_multilingual_website_off() {
    started(
        app::testing::configure(),
        &[("WEBSITE_PRIMARY_LOCALE", "fr"), ("ERACMS_LANG_ENABLED", "false")],
    );
}

#[test]
#[should_panic(expected = "`ca-valencia` cannot be active")]
fn startup_rejects_a_code_the_database_cannot_store() {
    started(
        with_active_languages(app::testing::configure(), &["en", "ca-valencia"]),
        &[],
    );
}

#[test]
fn startup_rejects_a_leftover_website_locales_and_names_its_replacements() {
    let refusal = catch_unwind(|| started(app::testing::configure(), &[("WEBSITE_LOCALES", "en")])).unwrap_err();
    let message = refusal.downcast_ref::<String>().map(String::as_str);
    let message = message.or(refusal.downcast_ref::<&str>().copied()).unwrap();
    for named in [
        "WEBSITE_LOCALES is no longer used",
        "resources/languages.json",
        "ERACMS_LANG_ENABLED",
        "WEBSITE_PRIMARY_LOCALE",
    ] {
        assert!(message.contains(named), "{message}");
    }
}
