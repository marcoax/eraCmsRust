use app::models::{Article, ArticleInput, ArticleTextInput, sent};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes::Present;

fn home_text() -> ArticleInput {
    ArticleInput {
        slug: sent("home"),
        title: Some("Benvenuti".into()),
        subtitle: sent("Il sito di prova"),
        description: sent("<p>Un testo <strong>formattato</strong>.</p>"),
        ..Default::default()
    }
}

fn published(text: ArticleInput) -> ArticleInput {
    ArticleInput {
        is_active: true,
        ..text
    }
}

#[laravel::test]
async fn the_home_shows_the_published_home_article(app: Application) -> laravel::Result<()> {
    Article::compose(published(home_text())).await?;

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .scope("article", |article| {
            article
                .equals("title", "Benvenuti")
                .equals("subtitle", "Il sito di prova")
                .equals("description", "<p>Un testo <strong>formattato</strong>.</p>")
        });

    Ok(())
}

#[laravel::test]
async fn the_home_does_not_receive_a_subtitle_the_article_lacks(app: Application) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        subtitle: Present(None),
        ..home_text()
    }))
    .await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .component("Home")
        .has("article.title")
        .missing("article.subtitle");

    Ok(())
}

#[laravel::test]
async fn the_home_does_not_receive_a_blank_subtitle(app: Application) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        subtitle: sent("  "),
        ..home_text()
    }))
    .await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .component("Home")
        .has("article.title")
        .missing("article.subtitle");

    Ok(())
}

#[laravel::test]
async fn the_home_tab_title_is_the_article_title_followed_by_the_site_name(app: Application) -> laravel::Result<()> {
    Article::compose(published(home_text())).await?;
    let site_name = &laravel::config().app.name;

    app.get("/en/")
        .await
        .assert_head()
        .title(&format!("Benvenuti · {site_name}"));

    Ok(())
}

#[laravel::test]
async fn without_a_home_article_the_address_shows_coming_soon(app: Application) -> laravel::Result<()> {
    let site_name = laravel::config().app.name.clone();
    app.travel_to("2031-06-15T12:00:00Z".parse::<Timestamp>()?);

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ComingSoon")
        .equals("name", site_name)
        .equals("year", 2031)
        .missing("article");

    Ok(())
}

#[laravel::test]
async fn coming_soon_asks_search_engines_not_to_index_and_the_home_does_not(app: Application) -> laravel::Result<()> {
    app.get("/en/").await.assert_head().meta("robots", "noindex");

    Article::compose(published(home_text())).await?;

    app.get("/en/").await.assert_head().missing("robots");

    Ok(())
}

#[laravel::test]
async fn an_unpublished_home_article_shows_coming_soon(app: Application) -> laravel::Result<()> {
    Article::compose(home_text()).await?;

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ComingSoon");

    Ok(())
}

#[laravel::test]
async fn a_published_article_with_another_slug_is_not_the_home(app: Application) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        slug: sent("chi-siamo"),
        ..home_text()
    }))
    .await?;

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ComingSoon")
        .missing("article");

    Ok(())
}

#[laravel::test]
async fn publishing_the_home_article_replaces_coming_soon_at_the_same_address(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(home_text()).await?;

    app.get("/en/").await.assert_inertia().component("ComingSoon");

    article.revise(published(home_text())).await?;

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Benvenuti");

    Ok(())
}

#[laravel::test]
async fn the_home_receives_no_article_field_beyond_title_subtitle_and_description(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        menu_title: sent("Inizio"),
        r#abstract: sent("<p>In breve</p>"),
        color: sent("#1e90ff"),
        link: sent("https://example.com"),
        video: sent("https://example.com/video"),
        ..home_text()
    }))
    .await?;

    // A scope fails on any prop left unasserted, so naming these three is what rules out the others...
    app.get("/en/").await.assert_inertia().scope("article", |article| {
        article.has("title").has("subtitle").has("description")
    });

    Ok(())
}

#[laravel::test]
async fn an_address_that_does_not_exist_is_not_found(app: Application) -> laravel::Result<()> {
    Article::compose(published(home_text())).await?;

    app.get("/home").await.assert_not_found();
    app.get("/chi-siamo").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_home_does_not_receive_a_description_the_article_lacks(app: Application) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        description: Present(None),
        ..home_text()
    }))
    .await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .component("Home")
        .missing("article.description");

    Ok(())
}

#[laravel::test]
async fn the_home_does_not_receive_a_blank_description(app: Application) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        description: sent("  "),
        ..home_text()
    }))
    .await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .component("Home")
        .missing("article.description");

    Ok(())
}

#[laravel::test]
async fn each_home_uses_the_published_article_with_home_slug_in_its_website_locale(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(published(ArticleInput {
        title: Some("Welcome".into()),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Altra pagina".into())),
                    slug: Present(Some("altra-pagina".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..home_text()
    }))
    .await?;
    Article::compose(published(ArticleInput {
        slug: sent("another-page"),
        title: Some("Another page".into()),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Benvenuti".into())),
                    slug: Present(Some("home".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    }))
    .await?;

    for (path, title) in [("/en/", "Welcome"), ("/it/", "Benvenuti")] {
        let response = app.get(path).await;
        response.assert_head().missing("robots");
        response
            .assert_ok()
            .assert_inertia()
            .component("Home")
            .equals("article.title", title);
    }
    Ok(())
}

#[laravel::test]
async fn the_secondary_home_never_falls_back_to_primary_content(app: Application) -> laravel::Result<()> {
    Article::compose(published(home_text())).await?;
    assert_coming_soon_without_primary_fallback(&app).await;

    let secondary_home = |is_active, slug: &str| ArticleInput {
        is_active,
        title: Some("Another page".into()),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Testo secondario".into())),
                    slug: Present(Some(slug.into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    };
    let mut secondary = Article::compose(secondary_home(false, "home")).await?;
    assert_coming_soon_without_primary_fallback(&app).await;
    assert!(secondary.revise(secondary_home(true, "altra-pagina")).await.is_err());
    assert_coming_soon_without_primary_fallback(&app).await;
    secondary.revise(secondary_home(true, "home")).await?;

    app.get("/it/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Testo secondario");
    app.get("/en/").await.assert_ok().assert_inertia().component("Home");
    Ok(())
}

async fn assert_coming_soon_without_primary_fallback(app: &Application) {
    let response = app.get("/it/").await;
    response.assert_head().meta("robots", "noindex");
    response
        .assert_ok()
        .assert_inertia()
        .component("ComingSoon")
        .missing("article");
}
