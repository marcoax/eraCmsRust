use app::models::{Article, ArticleInput};
use laravel::testing::prelude::*;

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
