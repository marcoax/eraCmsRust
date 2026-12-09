use laravel::testing::prelude::*;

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
            .equals("websitePrimaryLocale", "en")
            .missing("labels")
            .equals(
                "websiteLocales",
                json!([{"locale": "en", "href": "/en/"}, {"locale": "it", "href": "/it/"}]),
            );
    }

    app.get("/fr/").await.assert_not_found();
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
                {"locale": "en", "href": "/en/missing/page?tab=2"},
                {"locale": "it", "href": "/it/missing/page?tab=2"}
            ]),
        );
}

fn primary_italian() -> Application {
    app::testing::configure()
        .with_env("WEBSITE_PRIMARY_LOCALE", "it")
        .create()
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
        .equals("websitePrimaryLocale", "it")
        .missing("websiteLocales");
    app.get("/it/").await.assert_not_found();
    app.get("/en/").await.assert_not_found();
}
