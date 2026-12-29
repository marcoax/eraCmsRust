use laravel::db::seeder;
use laravel::model::create;

use crate::config::website_locales::WebsiteLocales;
use crate::models::{
    Article, ArticleInput, ArticleTextInput, ArticleTranslation, Domain, DomainTranslation, HOME_SLUG,
    IMAGE_CATEGORY_DOMAIN, MEDIA_GALLERY_CATEGORY, Role, Setting, sent,
};

mod countries;
mod dummy;

pub use countries::countries;
pub use dummy::dummy;

/// The default for development: the Skeleton profile. Accounts come from `eracms:create-dev-users`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    refuse_production()?;
    skeleton().await
}

/// Profile data never enters production, not even through `db:seed --force`: every seeder calls this first.
fn refuse_production() -> laravel::Result<()> {
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg("seeders cannot run in production"));
    }

    Ok(())
}

/// The Skeleton profile: the built-in roles, the Countries, the gallery categories, the Settings the website reads and
/// an unpublished Home Article to edit.
#[seeder(without_events)]
pub async fn skeleton() -> laravel::Result<()> {
    refuse_production()?;
    roles().await?;
    countries().await?;
    gallery_categories().await?;
    settings().await?;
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

/// The `imagetype` Domain Values of the PHP dump that a gallery uses: value, title and sort.
const GALLERY_CATEGORIES: [(&str, &str, i32); 2] = [
    ("Header slider", "Header slider", 10),
    (MEDIA_GALLERY_CATEGORY, "Media gallery", 20),
];

/// Fills in the gallery categories only while there are none: an operator can rename every field of one, so nothing
/// would tell a renamed category from a missing one. The Italian titles of the PHP dump are in English too, and one
/// names another category, so the English titles serve every Website Locale.
#[seeder]
pub async fn gallery_categories() -> laravel::Result<()> {
    refuse_production()?;
    if Domain::query()
        .filter(Domain::domain.eq(IMAGE_CATEGORY_DOMAIN))
        .exists()
        .await?
    {
        return Ok(());
    }

    let config = laravel::config();
    for (value, title, sort) in GALLERY_CATEGORIES {
        let category = create!(Domain {
            domain: IMAGE_CATEGORY_DOMAIN,
            value: value,
            sort: sort,
            is_active: true,
        })
        .await?;
        for locale in &config.section::<WebsiteLocales>().locales {
            create!(DomainTranslation {
                domain_id: category.id,
                locale: locale,
                title: title,
            })
            .await?;
        }
    }

    Ok(())
}

/// The Settings the website reads: domain, key, value and description. Add each one with the page that reads it, so
/// that the admin never lists a Setting that does nothing.
const SETTINGS: &[(&str, &str, &str, &str)] = &[
    (
        "website",
        "credits_url",
        "",
        "Address of the Credits link in the footer",
    ),
    (
        "website",
        "widgets:footer_contact",
        "1",
        "Email and phone bar at the bottom of the screen on phones (1 = on)",
    ),
    (
        "website",
        "MENU_TYPE",
        "fullscreen",
        "Website menu (default, slide or fullscreen)",
    ),
    (
        "website",
        "HP_SLIDER_TYPE",
        "ken-burns",
        "Home slider type (swiper or ken-burns)",
    ),
    (
        "website",
        "home:hpslider.sort",
        "sort",
        "Field that orders the Home slides (sort, id, title, created_at or updated_at)",
    ),
    (
        "captcha",
        "captcha_site",
        "",
        "Google reCAPTCHA v3 site key of the website forms (blank = no check)",
    ),
    (
        "captcha",
        "captcha_secret",
        "",
        "Google reCAPTCHA v3 secret key of the website forms",
    ),
    (
        "GMAPS",
        "GMAPS_KEY",
        "",
        "Google Maps browser key. Restrict it to the website and admin referrers; enable Maps JavaScript API and Geocoding API",
    ),
    ("GMAPS", "LAT", "", "Latitude of the marker on the Contacts map"),
    ("GMAPS", "LNG", "", "Longitude of the marker on the Contacts map"),
];

#[seeder]
pub async fn settings() -> laravel::Result<()> {
    refuse_production()?;
    for &(domain, key, value, description) in SETTINGS {
        Setting::first_or_create(
            Setting::key.eq(key),
            create!(Setting {
                domain: domain,
                key: key,
                value: value,
                description: description,
            }),
        )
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
            slug: sent(HOME_SLUG),
            title: sent(HOME_TITLE),
            ..Default::default()
        }),
        _ => None,
    };

    Article::compose(ArticleInput {
        slug: sent(HOME_SLUG),
        secondary,
        ..ArticleInput::titled(HOME_TITLE)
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
