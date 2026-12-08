use app::models::Article;
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_development_seeder_makes_the_home_visible(app: Application) {
    app.seed(seeders::database).await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .has("article.title")
        .has("article.description");
}

#[laravel::test]
async fn running_the_development_seeder_twice_keeps_a_single_home_article(app: Application) -> laravel::Result<()> {
    seeders::database().await?;
    seeders::database().await?;

    let articles = Article::query().count().await?;

    assert_eq!(articles, 1);
    app.get("/").await.assert_inertia().component("Home");

    Ok(())
}
