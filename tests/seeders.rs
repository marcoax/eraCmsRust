use app::models::{Article, ArticleTranslation};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_development_seeder_makes_both_website_locale_homes_visible(app: Application) {
    app.seed(seeders::database).await;

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .scope("article", |article| {
            article
                .equals("title", "Welcome to eraCms")
                .equals("subtitle", "The site is ready")
                .equals(
                    "description",
                    "<p>This is the sample <strong>Home</strong> created by the development seeder.</p>\
                     <p>The text comes from the Article with slug <code>home</code>: edit it or unpublish it \
                     to see the page change.</p>",
                )
        });

    app.get("/it/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Benvenuti in eraCms")
        .equals("article.subtitle", "Il sito è pronto");
}

#[laravel::test]
async fn running_the_development_seeder_twice_keeps_a_single_home_article(app: Application) -> laravel::Result<()> {
    // `app.seed` skips a seeder that already ran in the test, so only direct calls run it twice...
    seeders::database().await?;
    seeders::database().await?;

    let articles = Article::query().count().await?;

    assert_eq!(articles, 1);
    app.assert_database_count("article_translations", 2).await;
    app.get("/en/").await.assert_inertia().component("Home");

    Ok(())
}

fn italian_only() -> Application {
    app::testing::configure()
        .with_envs([("WEBSITE_LOCALES", "it"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

#[laravel::test(app = italian_only)]
async fn the_development_seeder_uses_the_only_configured_website_locale(app: Application) -> laravel::Result<()> {
    app.seed(seeders::home_article).await;
    let text = ArticleTranslation::query().first_or_fail().await?;
    assert_eq!(text.locale, "it");
    app.assert_database_count("article_translations", 1).await;
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Benvenuti in eraCms");
    Ok(())
}
