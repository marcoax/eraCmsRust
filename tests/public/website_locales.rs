use std::panic::catch_unwind;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::{PASSWORD, authenticated, edit_article, primary_italian};
use app::models::{AdminUser, Article, ArticleInput, News, NewsTranslation, Tag, TagTranslation, sent};
use app::seeders;
use app::testing::{on_empty_database_for_pages, with_active_languages};
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, Request, Response, middleware};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

#[middleware]
async fn report_locale(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    response.with_header("x-request-locale", laravel::lang::locale())
}

fn observing_locale() -> ApplicationBuilder {
    app::testing::configure()
        .with_env("APP_LOCALE", "fr")
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(report_locale);
            });
        })
}

fn multilingual() -> Application {
    observing_locale().create()
}

#[laravel::test(app = multilingual)]
async fn laravel_request_locale_follows_each_public_address(app: Application) {
    for (path, expected) in [
        ("/it/", "it"),
        ("/en/news", "en"),
        ("/it/news/missing", "it"),
        ("/en/missing", "en"),
        ("/it/contatti", "it"),
        ("/it/missing/page", "it"),
        ("/admin-era/missing/page", "fr"),
        ("/unknown/path", "en"),
    ] {
        app.get(path).await.assert_header("x-request-locale", expected);
    }
}

#[laravel::test(app = multilingual)]
async fn laravel_request_locale_matches_only_whole_literal_prefixes(app: Application) {
    for (path, expected) in [
        ("/it//news", "it"),
        ("/it/admin-era/missing", "it"),
        ("/it/api/missing", "it"),
        ("/it/a%00", "it"),
        ("/it%2Fnews", "en"),
        ("/%69t/news", "en"),
        ("/admin-era//missing", "fr"),
        ("/admin-era/missing/", "fr"),
        ("/admin-era/a%00", "fr"),
        ("/admin-era-x/missing", "en"),
        ("/admin-era%2Fmissing", "en"),
        ("/%61dmin-era/missing/page", "en"),
    ] {
        app.get(path)
            .await
            .assert_not_found()
            .assert_header("x-request-locale", expected);
    }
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
async fn missing_website_pages_link_to_each_home_without_alternates(app: Application) {
    app.get("/admin-era/missing/page")
        .await
        .assert_not_found()
        .assert_dont_see_html("rel=\"alternate\"")
        .assert_inertia()
        .missing("websiteLocales");

    app.get("/it/missing/page?page=2&tab=3")
        .await
        .assert_not_found()
        .assert_dont_see_html("hreflang=")
        .assert_inertia()
        .component("Error")
        .equals("websiteLocale", "it")
        .equals(
            "websiteLocales",
            json!([
                {"locale": "en", "name": "English", "href": "/en/"},
                {"locale": "it", "name": "italiano", "href": "/it/"}
            ]),
        );
}

#[laravel::test(app = primary_italian)]
async fn the_root_redirect_uses_the_configured_primary_locale(app: Application) {
    app.get("/").await.assert_found().assert_redirect_to("/it/");
}

fn only_italian() -> Application {
    observing_locale()
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

#[laravel::test(app = only_italian)]
async fn laravel_request_locale_on_unprefixed_pages_excludes_admin_errors(app: Application) {
    for path in ["/", "/news", "/contatti", "/missing", "/missing/page"] {
        app.get(path).await.assert_header("x-request-locale", "it");
    }
    app.get("/admin-era/missing/page")
        .await
        .assert_header("x-request-locale", "fr");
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
    app.get("/missing/page?tab=2")
        .await
        .assert_not_found()
        .assert_dont_see_html("hreflang=")
        .assert_inertia()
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
        ("/ia/?page=1", selector(["/en/", "/it/", "/ia/"])),
        (
            "/ia/news?tracking=x&page=1&sort=y",
            selector(["/en/news?page=1", "/it/news?page=1", "/ia/news?page=1"]),
        ),
        (
            "/ia/news/tags/events",
            selector(["/en/news/tags/events", "/it/news/tags/events", "/ia/news/tags/events"]),
        ),
        (
            "/ia/news/opening-ia?page=1",
            selector(["/en/news/opening-en", "/it/news/opening-it", "/ia/news/opening-ia"]),
        ),
        (
            "/ia/contacts?page=1",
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

#[laravel::test]
async fn tag_links_preserve_the_encoded_segment_and_only_pagination(app: Application) {
    for tag in ["a%2Fb", "a%252Fb", "%6Eews", "a%00", "two%20words"] {
        let response = app.get(format!("/en/news/tags/{tag}?x=3&page=1&lang=en")).await;
        let other = format!("/it/news/tags/{tag}?page=1");
        response
            .assert_ok()
            .assert_inertia()
            .equals("websiteLocales.1.href", other.clone());
        response
            .assert_head()
            .link("alternate", &format!("{}{other}", laravel::config().app.url));
    }
}

#[laravel::test]
async fn news_detail_query_count_is_independent_of_the_number_of_website_locales() -> laravel::Result<()> {
    let directory = tempfile::tempdir().unwrap();
    let database = format!("sqlite://{}?mode=rwc", directory.path().join("news.sqlite").display());
    let app = restarted_on(&database, &["en", "it"], "true");
    app.command("migrate --force").await.assert_successful();
    app.scope(async || {
        let news = create!(News { is_active: true }).await?;
        for (locale, slug) in [("en", "opening"), ("it", "apertura"), ("fr", "ouverture")] {
            create!(NewsTranslation {
                news_id: news.id,
                locale: locale,
                title: "Opening",
                slug: slug,
            })
            .await?;
        }
        Ok::<_, laravel::Error>(())
    })
    .await?;
    let two = detail_queries(&app, false).await;
    let more = restarted_on(&database, &["en", "it", "ia"], "true");
    assert_eq!(two, detail_queries(&more, false).await);
    let four = restarted_on(&database, &["en", "it", "ia", "fr"], "true");
    assert_eq!(two, detail_queries(&four, true).await);
    Ok(())
}

async fn detail_queries(app: &Application, french: bool) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let queries = count.clone();
    app.scope(async move || {
        laravel::db::listen(move |_| {
            queries.fetch_add(1, Ordering::Relaxed);
        });
    })
    .await;
    let response = app.get("/en/news/opening").await;
    let links = response.assert_ok().assert_inertia();
    links.equals("websiteLocales.0.href", "/en/news/opening");
    if french {
        links
            .equals("websiteLocales.1.href", "/fr/news/ouverture")
            .equals("websiteLocales.2.href", "/it/news/apertura")
            .missing("websiteLocales.3");
    } else {
        links
            .equals("websiteLocales.1.href", "/it/news/apertura")
            .missing("websiteLocales.2");
    }
    response.assert_dont_see_html("hreflang=\"ia\"");
    let total = count.load(Ordering::Relaxed);
    assert!(total > 0);
    total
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
