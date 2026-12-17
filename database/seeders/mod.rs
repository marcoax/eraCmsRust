use laravel::db::seeder;
use laravel::model::create;

use crate::config::website_locales::WebsiteLocales;
use crate::models::{AdminUser, Article, ArticleInput, ArticleTextInput, ArticleTranslation, HOME_SLUG, Role, User};

mod dummy;

pub use dummy::dummy;

/// The default for development: the Skeleton profile and the development accounts.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    refuse_production()?;
    skeleton().await?;

    User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        }),
    )
    .await?;

    admin_user().await?;

    Ok(())
}

/// Profile data never enters production, not even through `db:seed --force`: every seeder calls this first.
fn refuse_production() -> laravel::Result<()> {
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg("seeders cannot run in production"));
    }

    Ok(())
}

/// The Skeleton profile: the built-in roles and an unpublished Home Article to edit.
#[seeder(without_events)]
pub async fn skeleton() -> laravel::Result<()> {
    refuse_production()?;
    roles().await?;
    home_article().await?;

    Ok(())
}

/// The built-in roles of the eraCms PHP `db/era_install.sql`, whose `admin` description is misspelled there.
#[seeder]
pub async fn roles() -> laravel::Result<()> {
    refuse_production()?;
    for (name, display_name, description, level) in [
        (Role::SU, "super user", "can do all", 10),
        (Role::ADMIN, "admin", "admin user", 8),
        (Role::USER, "user", "user role", 2),
        (Role::GUEST, "guest", "guest user", 1),
    ] {
        Role::first_or_create(
            Role::name.eq(name),
            create!(Role {
                name,
                display_name: display_name,
                description: description,
                level: level,
            }),
        )
        .await?;
    }

    Ok(())
}

/// The `su` and `admin` Admin Users agents and developers log in to the admin with. Their password is public, so only
/// a local environment gets them.
#[seeder]
pub async fn admin_user() -> laravel::Result<()> {
    refuse_production()?;
    if !laravel::config().app.env.is_local() {
        return Ok(());
    }
    if !AdminUser::query()
        .filter(AdminUser::email.eq("admin@example.com"))
        .exists()
        .await?
    {
        create!(AdminUser::factory().su() {
            first_name: "Admin",
            last_name: "eraCms",
            email: "admin@example.com",
        })
        .await?;
    }
    if !AdminUser::query()
        .filter(AdminUser::email.eq("operator@example.com"))
        .exists()
        .await?
    {
        create!(AdminUser::factory().role(Role::ADMIN) {
            first_name: "Operator",
            last_name: "eraCms",
            email: "operator@example.com",
        })
        .await?;
    }

    Ok(())
}

/// The same title in every Website Locale, as in eraCms PHP.
const HOME_TITLE: &str = "Home";

#[seeder(without_events)]
pub async fn home_article() -> laravel::Result<()> {
    refuse_production()?;
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    if home_text_exists(&locales.primary).await? {
        return Ok(());
    }
    let secondary = match locales.secondary() {
        Some(locale) if !home_text_exists(locale).await? => Some(ArticleTextInput {
            slug: Some(HOME_SLUG.into()),
            title: Some(HOME_TITLE.into()),
            ..Default::default()
        }),
        _ => None,
    };

    Article::compose(ArticleInput {
        slug: Some(HOME_SLUG.into()),
        title: HOME_TITLE.into(),
        secondary,
        ..Default::default()
    })
    .await?;

    Ok(())
}

async fn home_text_exists(locale: &str) -> laravel::Result<bool> {
    ArticleTranslation::query()
        .filter(ArticleTranslation::locale.eq(locale) & ArticleTranslation::slug.eq(HOME_SLUG))
        .exists()
        .await
}
