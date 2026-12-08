use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Article, ArticleInput, ArticleTranslation, HOME_SLUG, User, WEBSITE_LOCALE};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        }),
    )
    .await?;

    home_article().await?;

    Ok(())
}

#[seeder(without_events)]
pub async fn home_article() -> laravel::Result<()> {
    let already_written = ArticleTranslation::query()
        .filter(ArticleTranslation::locale.eq(WEBSITE_LOCALE) & ArticleTranslation::slug.eq(HOME_SLUG))
        .exists()
        .await?;

    if already_written {
        return Ok(());
    }

    Article::compose(ArticleInput {
        is_active: true,
        slug: Some(HOME_SLUG.into()),
        title: "Benvenuti in eraCms".into(),
        subtitle: Some("Il sito è pronto".into()),
        description: Some(
            "<p>Questa è la <strong>Home</strong> di esempio creata dal seeder di sviluppo.</p>\
             <p>Il testo arriva dall'Article con slug <code>home</code>: modificalo o toglilo dalla pubblicazione \
             per vedere la pagina cambiare.</p>"
                .into(),
        ),
        ..Default::default()
    })
    .await?;

    Ok(())
}
