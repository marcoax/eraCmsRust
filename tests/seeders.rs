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
        .scope("article", |article| {
            article
                .equals("title", "Benvenuti in eraCms")
                .equals("subtitle", "Il sito è pronto")
                .equals(
                    "description",
                    "<p>Questa è la <strong>Home</strong> di esempio creata dal seeder di sviluppo.</p>\
                     <p>Il testo arriva dall'Article con slug <code>home</code>: modificalo o toglilo dalla \
                     pubblicazione per vedere la pagina cambiare.</p>",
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
    app.get("/").await.assert_inertia().component("Home");

    Ok(())
}
