use crate::common::primary_italian;
use app::models::{Article, ArticleInput, News, NewsTranslation, Tag, TagTranslation, sent};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[test]
#[should_panic(expected = "WEBSITE_PRIMARY_LOCALE `en` must be listed in WEBSITE_LOCALES")]
fn startup_rejects_a_primary_locale_outside_the_website_locales() {
    let _ = app::testing::configure().with_env("WEBSITE_LOCALES", "it").try_create();
}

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
        .with_envs([("WEBSITE_LOCALES", "it"), ("WEBSITE_PRIMARY_LOCALE", "it")])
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

/// French has neither website Labels nor translated paths.
fn three_languages() -> Application {
    app::testing::configure()
        .with_envs([("WEBSITE_LOCALES", "en,it,fr"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

fn selector(paths: [&str; 3]) -> Value {
    let [en, it, fr] = paths;
    json!([
        {"locale": "en", "name": "English", "href": en},
        {"locale": "it", "name": "italiano", "href": it},
        {"locale": "fr", "name": "français", "href": fr}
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
    for locale in ["en", "it", "fr"] {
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
        ("/fr/", selector(["/en/", "/it/", "/fr/"])),
        (
            "/fr/news?page=1",
            selector(["/en/news?page=1", "/it/news?page=1", "/fr/news?page=1"]),
        ),
        (
            "/fr/news/tags/events",
            selector(["/en/news/tags/events", "/it/news/tags/events", "/fr/news/tags/events"]),
        ),
        (
            "/fr/news/opening-fr",
            selector(["/en/news/opening-en", "/it/news/opening-it", "/fr/news/opening-fr"]),
        ),
        (
            "/fr/contacts",
            selector(["/en/contacts", "/it/contatti", "/fr/contacts"]),
        ),
        (
            "/it/contatti",
            selector(["/en/contacts", "/it/contatti", "/fr/contacts"]),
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
    app.get("/fr/about").await.assert_not_found();
    app.get("/fr/contatti").await.assert_not_found();
    app.get("/fr/")
        .await
        .assert_inertia()
        .equals("footer.newsletter.action", "/fr/api/newsletter");

    Ok(())
}

fn refused(locales: &str, primary: &str) {
    let _ = app::testing::configure()
        .with_envs([("WEBSITE_LOCALES", locales), ("WEBSITE_PRIMARY_LOCALE", primary)])
        .try_create();
}

#[test]
#[should_panic(expected = "`xx` is not a language of resources/languages.json")]
fn startup_rejects_an_unlisted_language() {
    refused("en,xx", "en");
}

#[test]
#[should_panic(expected = "lists `fr` more than once")]
fn startup_rejects_a_duplicate_language() {
    refused("fr,en,fr", "en");
}

#[test]
#[should_panic(expected = "`ca-valencia` is longer than the 10 characters")]
fn startup_rejects_a_code_the_database_cannot_store() {
    refused("en,ca-valencia", "en");
}
