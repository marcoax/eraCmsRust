use app::models::{Article, Country, Domain, DomainTranslation, Role, Setting};
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_role_seeder_creates_the_four_built_in_roles(_app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let roles = Role::query().order_by(Role::level.desc()).get().await?;
    let held: Vec<_> = roles.iter().map(|role| (role.name.as_str(), role.level)).collect();
    assert_eq!(
        held,
        [
            ("su", Some(10)),
            ("admin", Some(8)),
            ("user", Some(2)),
            ("Guest", Some(1))
        ]
    );
    Ok(())
}

#[laravel::test]
async fn seeding_the_roles_again_keeps_what_an_operator_changed(_app: Application) -> laravel::Result<()> {
    let mut admin = create!(Role::factory() { name: Role::ADMIN, level: 4 }).await?;
    update!(admin {
        display_name: "Operator",
        description: None
    })
    .await?;

    seeders::roles().await?;
    seeders::roles().await?;

    assert_eq!(Role::query().count().await?, 4);
    let admin = Role::find_or_fail(admin.id).await?;
    assert_eq!(admin.display_name.as_deref(), Some("Operator"));
    assert_eq!((admin.description, admin.level), (None, Some(4)));
    Ok(())
}

fn italian_only() -> Application {
    app::testing::configure()
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

#[laravel::test]
async fn the_country_seeder_creates_active_countries_with_eu_membership_and_vat_rates(
    app: Application,
) -> laravel::Result<()> {
    seeders::countries().await?;

    app.assert_database_count("countries", 247).await;
    assert_eq!(Country::query().filter(Country::eu.eq(true)).count().await?, 27);
    assert!(!Country::query().filter(Country::is_active.eq(false)).exists().await?);
    for (iso_code, name, eu, vat) in [("IT", "Italy", true, "23.0"), ("CH", "Switzerland", false, "0.0")] {
        let country = Country::query().filter(Country::iso_code.eq(iso_code)).sole().await?;
        assert_eq!((country.name.as_str(), country.eu), (name, eu));
        assert_eq!(country.vat.to_string(), vat);
    }
    Ok(())
}

#[laravel::test]
async fn seeding_the_countries_again_keeps_what_an_operator_changed(app: Application) -> laravel::Result<()> {
    seeders::countries().await?;
    let mut italy = Country::query().filter(Country::iso_code.eq("IT")).sole().await?;
    update!(italy {
        name: "Italia",
        vat: "22.0".parse::<laravel::numeric::Decimal>()?,
        is_active: false
    })
    .await?;
    let mut france = Country::query().filter(Country::iso_code.eq("FR")).sole().await?;
    update!(france { iso_code: "FRA" }).await?;
    Country::query().filter(Country::iso_code.eq("DE")).delete().await?;

    seeders::countries().await?;

    app.assert_database_count("countries", 247).await;
    let italy = Country::find_or_fail(italy.id).await?;
    assert_eq!((italy.name.as_str(), italy.is_active), ("Italia", false));
    assert_eq!(italy.vat.to_string(), "22.0");
    assert_eq!(Country::find_or_fail(france.id).await?.iso_code, "FRA");
    assert!(Country::query().filter(Country::iso_code.eq("DE")).exists().await?);
    Ok(())
}

/// Domain, value, sort and Published state of every Domain Value, then its titles by locale.
async fn categories() -> laravel::Result<Vec<(String, String, i32, bool, Vec<(String, String)>)>> {
    let mut held = Vec::new();
    for domain in Domain::query().order_by(Domain::sort).get().await? {
        let titles = DomainTranslation::query()
            .filter(DomainTranslation::domain_id.eq(domain.id))
            .order_by(DomainTranslation::locale)
            .get()
            .await?
            .into_iter()
            .map(|text| (text.locale, text.title))
            .collect();
        held.push((domain.domain, domain.value, domain.sort, domain.is_active, titles));
    }
    Ok(held)
}

fn category(
    value: &str,
    title: &str,
    sort: i32,
    locales: &[&str],
) -> (String, String, i32, bool, Vec<(String, String)>) {
    let titles = locales
        .iter()
        .map(|locale| ((*locale).to_owned(), title.to_owned()))
        .collect();
    ("imagetype".to_owned(), value.to_owned(), sort, true, titles)
}

#[laravel::test]
async fn the_gallery_categories_have_a_title_in_each_website_locale(_app: Application) -> laravel::Result<()> {
    seeders::gallery_categories().await?;

    assert_eq!(
        categories().await?,
        [
            category("Header slider", "Header slider", 10, &["en", "it"]),
            category("media gallery", "Media gallery", 20, &["en", "it"]),
        ]
    );
    Ok(())
}

#[laravel::test(app = italian_only)]
async fn the_gallery_categories_get_no_title_in_a_locale_the_website_lacks(_app: Application) -> laravel::Result<()> {
    seeders::gallery_categories().await?;

    assert_eq!(
        categories().await?,
        [
            category("Header slider", "Header slider", 10, &["it"]),
            category("media gallery", "Media gallery", 20, &["it"]),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn seeding_the_gallery_categories_again_keeps_what_an_operator_changed(_app: Application) -> laravel::Result<()> {
    seeders::gallery_categories().await?;
    let mut gallery = Domain::query().filter(Domain::value.eq("media gallery")).sole().await?;
    update!(gallery {
        value: "photos",
        sort: 5,
        is_active: false
    })
    .await?;
    let mut title = DomainTranslation::query()
        .filter(DomainTranslation::domain_id.eq(gallery.id) & DomainTranslation::locale.eq("it"))
        .sole()
        .await?;
    update!(title { title: "Foto" }).await?;
    let edited = categories().await?;

    seeders::gallery_categories().await?;

    assert_eq!(categories().await?, edited);
    assert_eq!(edited.len(), 2);
    Ok(())
}

#[laravel::test]
async fn the_settings_of_the_contacts_page_start_blank(_app: Application) -> laravel::Result<()> {
    seeders::settings().await?;

    for (domain, key) in [
        ("captcha", "captcha_site"),
        ("captcha", "captcha_secret"),
        ("GMAPS", "GMAPS_KEY"),
        ("GMAPS", "LAT"),
        ("GMAPS", "LNG"),
    ] {
        let setting = Setting::query().filter(Setting::key.eq(key)).sole().await?;
        assert_eq!((setting.domain.as_str(), setting.value.as_deref()), (domain, Some("")));
    }
    Ok(())
}

#[laravel::test]
async fn the_footer_starts_with_the_contact_bar_and_no_credits_url(app: Application) -> laravel::Result<()> {
    seeders::settings().await?;

    app.assert_database_count("settings", 10).await;
    for (key, value) in [("credits_url", ""), ("widgets:footer_contact", "1")] {
        let setting = Setting::query().filter(Setting::key.eq(key)).sole().await?;
        assert_eq!(
            (setting.domain.as_str(), setting.value.as_deref()),
            ("website", Some(value))
        );
    }
    app.get("/en/")
        .await
        .assert_inertia()
        .equals("footer.hasContactBar", true)
        .missing("footer.creditsUrl");
    Ok(())
}

#[laravel::test]
async fn seeding_the_settings_again_keeps_what_an_operator_changed(app: Application) -> laravel::Result<()> {
    seeders::settings().await?;
    let mut bar = Setting::query()
        .filter(Setting::key.eq("widgets:footer_contact"))
        .sole()
        .await?;
    update!(bar { value: "0" }).await?;
    Setting::query().filter(Setting::key.eq("credits_url")).delete().await?;

    seeders::settings().await?;

    app.assert_database_count("settings", 10).await;
    assert_eq!(Setting::find_or_fail(bar.id).await?.value.as_deref(), Some("0"));
    Ok(())
}

#[laravel::test]
async fn the_development_seeder_leaves_one_unpublished_home_however_often_it_runs(
    app: Application,
) -> laravel::Result<()> {
    // `app.seed` skips a seeder that already ran in the test, so only direct calls run it twice...
    seeders::database().await?;
    seeders::database().await?;

    assert!(!Article::query().sole().await?.is_active);
    app.assert_database_count("article_translations", 2).await;
    app.assert_database_count("roles", 4).await;
    app.assert_database_count("countries", 247).await;
    app.assert_database_count("domains", 2).await;
    app.assert_database_count("domain_translations", 4).await;
    app.get("/en/").await.assert_inertia().component("ComingSoon");

    Ok(())
}
