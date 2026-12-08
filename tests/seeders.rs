use app::models::Article;
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_development_seeder_makes_the_home_visible(app: Application) {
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
}

#[laravel::test]
async fn running_the_development_seeder_twice_keeps_a_single_home_article(app: Application) -> laravel::Result<()> {
    // `app.seed` skips a seeder that already ran in the test, so only direct calls run it twice...
    seeders::database().await?;
    seeders::database().await?;

    let articles = Article::query().count().await?;

    assert_eq!(articles, 1);
    app.get("/en/").await.assert_inertia().component("Home");

    Ok(())
}
