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
        title: "Welcome to eraCms".into(),
        subtitle: Some("The site is ready".into()),
        description: Some(
            "<p>This is the sample <strong>Home</strong> created by the development seeder.</p>\
             <p>The text comes from the Article with slug <code>home</code>: edit it or unpublish it \
             to see the page change.</p>"
                .into(),
        ),
        ..Default::default()
    })
    .await?;

    Ok(())
}
