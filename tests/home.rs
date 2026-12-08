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
