use app::models::{Article, ArticleInput};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn home_text() -> ArticleInput {
    ArticleInput {
        slug: Some("home".into()),
        title: "Benvenuti".into(),
        subtitle: Some("Il sito di prova".into()),
        description: Some("<p>Un testo <strong>formattato</strong>.</p>".into()),
        ..Default::default()
    }
}

async fn published_article(text: ArticleInput) -> laravel::Result<Article> {
    let mut article = Article::factory().create().await?;

    article
        .revise(ArticleInput {
            is_active: true,
            ..text
        })
        .await?;

    Ok(article)
}

#[laravel::test]
async fn the_home_shows_the_published_home_article(app: Application) -> laravel::Result<()> {
    published_article(home_text()).await?;

    app.get("/")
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
    for subtitle in [None, Some("  ".to_string())] {
        let mut article = published_article(home_text()).await?;
        article
            .revise(ArticleInput {
                is_active: true,
                subtitle,
                ..home_text()
            })
            .await?;

        app.get("/")
            .await
            .assert_inertia()
            .component("Home")
            .has("article.title")
            .missing("article.subtitle");

        article.delete().await?;
    }

    Ok(())
}

#[laravel::test]
async fn the_home_tab_title_is_the_article_title_followed_by_the_site_name(app: Application) -> laravel::Result<()> {
    published_article(home_text()).await?;
    let site_name = &laravel::config().app.name;

    app.get("/")
        .await
        .assert_head()
        .title(&format!("Benvenuti · {site_name}"));

    Ok(())
}

#[laravel::test]
async fn without_a_home_article_the_address_shows_coming_soon(app: Application) -> laravel::Result<()> {
    let site_name = laravel::config().app.name.clone();
    app.travel_to("2031-06-15T12:00:00Z".parse::<Timestamp>()?);

    app.get("/")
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
    app.get("/").await.assert_head().meta("robots", "noindex");

    published_article(home_text()).await?;

    app.get("/").await.assert_head().missing("robots");

    Ok(())
}

#[laravel::test]
async fn an_unpublished_home_article_shows_coming_soon(app: Application) -> laravel::Result<()> {
    let mut article = Article::factory().create().await?;
    article.revise(home_text()).await?;

    app.get("/").await.assert_ok().assert_inertia().component("ComingSoon");

    Ok(())
}

#[laravel::test]
async fn a_published_article_with_another_slug_is_not_the_home(app: Application) -> laravel::Result<()> {
    published_article(ArticleInput {
        slug: Some("chi-siamo".into()),
        ..home_text()
    })
    .await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ComingSoon")
        .missing("article");

    Ok(())
}

#[laravel::test]
async fn publishing_the_home_article_replaces_coming_soon_at_the_same_address(app: Application) -> laravel::Result<()> {
    let mut article = Article::factory().create().await?;
    article.revise(home_text()).await?;

    app.get("/").await.assert_inertia().component("ComingSoon");

    article
        .revise(ArticleInput {
            is_active: true,
            ..home_text()
        })
        .await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Benvenuti");

    Ok(())
}

#[laravel::test]
async fn the_home_exposes_only_the_fields_it_shows(app: Application) -> laravel::Result<()> {
    published_article(ArticleInput {
        menu_title: Some("Inizio".into()),
        r#abstract: Some("<p>In breve</p>".into()),
        color: Some("#1e90ff".into()),
        link: Some("https://example.com".into()),
        video: Some("https://example.com/video".into()),
        ..home_text()
    })
    .await?;

    app.get("/").await.assert_inertia().scope("article", |article| {
        article.has("title").has("subtitle").has("description")
    });

    Ok(())
}

#[laravel::test]
async fn an_address_that_does_not_exist_is_not_found(app: Application) -> laravel::Result<()> {
    published_article(home_text()).await?;

    app.get("/home").await.assert_not_found();
    app.get("/chi-siamo").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_home_does_not_receive_a_description_the_article_lacks(app: Application) -> laravel::Result<()> {
    published_article(ArticleInput {
        description: None,
        ..home_text()
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .missing("article.description");

    Ok(())
}
