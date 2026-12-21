use app::models::{Article, ArticleInput, ArticleTextInput};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::validation::Sometimes::Present;

fn about_us() -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: Some("about-us".into()),
        title: "About us".into(),
        menu_title: Some("Who we are".into()),
        subtitle: Some("Since 1990".into()),
        r#abstract: Some("<p>In <em>short</em></p>".into()),
        description: Some("<p>Our <strong>story</strong></p><script>alert(1)</script>".into()),
        ..Default::default()
    }
}

fn italian(title: &str, slug: &str) -> Option<ArticleTextInput> {
    Some(ArticleTextInput {
        title: Present(Some(title.into())),
        slug: Present(Some(slug.into())),
        ..Default::default()
    })
}

#[laravel::test]
async fn a_published_article_shows_its_page_with_its_sanitized_text(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;
    let site_name = &laravel::config().app.name;

    let response = app.get("/en/about-us").await;
    response
        .assert_head()
        .title(&format!("About us · {site_name}"))
        .missing("robots");
    response
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/en/")
        .missing("parent")
        .scope("article", |article| {
            article
                .equals("title", "About us")
                .equals("menuTitle", "Who we are")
                .equals("subtitle", "Since 1990")
                .equals("abstract", "<p>In <em>short</em></p>")
                .equals("description", "<p>Our <strong>story</strong></p>")
        });

    Ok(())
}

#[laravel::test]
async fn the_page_does_not_receive_blank_or_missing_text(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        menu_title: None,
        subtitle: Some("  ".into()),
        r#abstract: None,
        description: Some(" ".into()),
        ..about_us()
    })
    .await?;

    app.get("/en/about-us")
        .await
        .assert_inertia()
        .component("Article")
        .equals("article.title", "About us")
        .missing("article.menuTitle")
        .missing("article.subtitle")
        .missing("article.abstract")
        .missing("article.description");

    Ok(())
}

#[laravel::test]
async fn each_website_locale_shows_the_article_text_in_that_locale(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;

    app.get("/it/chi-siamo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/it/")
        .equals("article.title", "Chi siamo")
        .missing("article.subtitle")
        .missing("article.description");
    app.get("/it/about-us").await.assert_not_found();
    app.get("/en/chi-siamo").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_article_without_text_in_the_website_locale_is_not_found(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    app.get("/en/about-us").await.assert_ok();
    app.get("/it/about-us").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_article_that_is_not_published_is_not_found(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput {
        is_active: false,
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;

    app.get("/en/about-us").await.assert_not_found();
    app.get("/it/chi-siamo").await.assert_not_found();

    article
        .revise(ArticleInput {
            secondary: None,
            ..about_us()
        })
        .await?;

    app.get("/en/about-us")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article");

    Ok(())
}

#[laravel::test]
async fn an_unknown_slug_is_not_found_and_the_home_keeps_its_own_address(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        is_active: true,
        slug: Some("home".into()),
        title: "Welcome".into(),
        ..Default::default()
    })
    .await?;
    Article::compose(about_us()).await?;

    app.get("/en/missing")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .missing("websiteLocales");
    app.get("/en/home").await.assert_not_found();
    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Welcome");

    Ok(())
}

#[laravel::test]
async fn the_breadcrumb_passes_through_a_parent_with_a_page_in_the_website_locale(
    app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput {
        secondary: italian("Azienda", "azienda"),
        ..about_us()
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        parent_id: Some(company.id),
        slug: Some("history".into()),
        title: "History".into(),
        secondary: italian("Storia", "storia"),
        ..Default::default()
    })
    .await?;

    for (path, title, url) in [
        ("/en/history", "About us", "/en/about-us"),
        ("/it/storia", "Azienda", "/it/azienda"),
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Article")
            .equals("parent.title", title)
            .equals("parent.url", url);
    }

    Ok(())
}

#[laravel::test]
async fn the_breadcrumb_skips_a_parent_without_a_page(app: Application) -> laravel::Result<()> {
    let hidden = Article::compose(ArticleInput {
        is_active: false,
        ..about_us()
    })
    .await?;
    let home = Article::compose(ArticleInput {
        is_active: true,
        slug: Some("home".into()),
        title: "Welcome".into(),
        ..Default::default()
    })
    .await?;
    for (parent, slug) in [(hidden.id, "under-hidden"), (home.id, "under-home")] {
        Article::compose(ArticleInput {
            is_active: true,
            parent_id: Some(parent),
            slug: Some(slug.into()),
            title: slug.into(),
            ..Default::default()
        })
        .await?;
    }

    for path in ["/en/under-hidden", "/en/under-home"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Article")
            .missing("parent");
    }

    Ok(())
}

#[laravel::test]
async fn the_breadcrumb_skips_a_published_parent_without_text_in_the_website_locale(
    app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(about_us()).await?;
    Article::compose(ArticleInput {
        is_active: true,
        parent_id: Some(company.id),
        slug: Some("history".into()),
        title: "History".into(),
        secondary: italian("Storia", "storia"),
        ..Default::default()
    })
    .await?;

    app.get("/it/storia")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .missing("parent");
    app.get("/en/history")
        .await
        .assert_inertia()
        .equals("parent.url", "/en/about-us");

    Ok(())
}

#[laravel::test]
async fn the_language_links_lead_to_the_same_article_in_each_website_locale(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        slug: Some("chi-siamo".into()),
        title: "Another page".into(),
        ..Default::default()
    })
    .await?;
    let origin = &laravel::config().app.url;
    let links = json!([
        {"locale": "en", "href": "/en/about-us"},
        {"locale": "it", "href": "/it/chi-siamo"}
    ]);

    for (path, other) in [("/en/about-us", "/it/chi-siamo"), ("/it/chi-siamo", "/en/about-us")] {
        let response = app.get(path).await;
        response.assert_head().link("alternate", &format!("{origin}{other}"));
        response
            .assert_ok()
            .assert_inertia()
            .component("Article")
            .equals("websiteLocales", links.clone());
    }

    Ok(())
}

#[laravel::test]
async fn the_language_links_leave_out_a_website_locale_without_the_article_page(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    let response = app.get("/en/about-us?tab=2").await;
    response.assert_dont_see_html("rel=\"alternate\"");
    response
        .assert_ok()
        .assert_inertia()
        .equals("websiteLocales", json!([{"locale": "en", "href": "/en/about-us"}]));

    Ok(())
}

fn only_italian() -> Application {
    app::testing::configure()
        .with_envs([("WEBSITE_LOCALES", "it"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

#[laravel::test(app = only_italian)]
async fn a_single_website_locale_serves_the_page_without_a_locale_prefix(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        slug: Some("chi-siamo".into()),
        title: "Chi siamo".into(),
        ..about_us()
    })
    .await?;

    app.get("/chi-siamo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/")
        .equals("article.title", "Chi siamo");
    app.get("/it/chi-siamo").await.assert_not_found();
    app.get("/home").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn a_single_website_locale_keeps_serving_the_public_files(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        slug: Some("chi-siamo".into()),
        title: "Chi siamo".into(),
        ..about_us()
    })
    .await?;

    app.get("/favicon.ico").await.assert_ok();
    app.get("/chi-siamo/storia").await.assert_not_found();
    app.get("/chi-siamo").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_percent_encoded_address_leads_to_the_article_page(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    app.get("/en/%61bout-us")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "About us");
    app.get("/en/about%2Fus").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_a_percent_encoded_address_leads_to_the_article_page(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        slug: Some("chi-siamo".into()),
        title: "Chi siamo".into(),
        ..about_us()
    })
    .await?;

    app.get("/chi-%73iamo")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "Chi siamo");
    app.get("/%68ome").await.assert_not_found();
    app.get("/chi%2Fsiamo").await.assert_not_found();
    app.get("/%FF").await.assert_not_found();
    app.get("//chi-%73iamo").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_a_slash_in_the_encoded_address_is_no_page(
    app: Application,
) -> laravel::Result<()> {
    let article = Article::compose(about_us()).await?;
    let mut text = article.translation_in("it").await?.unwrap();
    update!(text { slug: "chi/siamo" }).await?;

    app.get("/chi%2Fsiamo").await.assert_not_found();

    Ok(())
}

/// An Article saved before reserved slugs were refused, its stored slug an address another route owns.
async fn saved_with_the_reserved_slug_up(locale: &str) -> laravel::Result<()> {
    let article = Article::compose(about_us()).await?;
    let mut text = article.translation_in(locale).await?.unwrap();
    update!(text { slug: "up" }).await?;

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_an_encoded_reserved_slug_is_no_page(app: Application) -> laravel::Result<()> {
    saved_with_the_reserved_slug_up("it").await?;

    app.get("/%75p").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn with_several_website_locales_a_stored_reserved_slug_keeps_its_page(app: Application) -> laravel::Result<()> {
    saved_with_the_reserved_slug_up("en").await?;

    app.get("/en/%75p")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "About us");

    Ok(())
}

#[laravel::test]
async fn a_nul_in_the_encoded_address_is_no_page(app: Application) -> laravel::Result<()> {
    app.get("/en/a%00b").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_a_nul_in_the_encoded_address_is_no_page(app: Application) -> laravel::Result<()> {
    app.get("/a%00b").await.assert_not_found();

    Ok(())
}
