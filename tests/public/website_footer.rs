use crate::common::login;
use app::models::{Article, ArticleInput, ArticleTextInput, Setting, Social, sent};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const COMPANY: [&str; 7] = [
    "ERACMS_COMPANY_LEGAL_NAME",
    "ERACMS_COMPANY_ADDRESS",
    "ERACMS_COMPANY_LOCALITY",
    "ERACMS_COMPANY_VAT",
    "ERACMS_COMPANY_PHONE",
    "ERACMS_COMPANY_FAX",
    "ERACMS_CONTACT_EMAIL",
];

fn without_company_data() -> Application {
    app::testing::configure()
        .with_envs(COMPANY.map(|variable| (variable, "")))
        .create()
}

fn with_company_data() -> Application {
    app::testing::configure()
        .with_envs(COMPANY.map(|variable| (variable, variable)))
        .create()
}

fn page(slug: &str, italian_slug: &str) -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: sent(slug),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: sent("Titolo"),
                    slug: sent(italian_slug),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..ArticleInput::titled("Title")
    }
}

#[laravel::test(app = without_company_data)]
async fn the_footer_leaves_out_the_parts_without_content(app: Application) -> laravel::Result<()> {
    Article::compose(page("about-us", "chi-siamo")).await?;
    create!(Social::factory() { is_active: false, link: "https://example.test/inactive" }).await?;
    create!(Social::factory() { is_active: true, link: None::<String> }).await?;
    create!(Setting::factory() { key: "credits_url", value: "" }).await?;

    app.get("/en/about-us")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/en/")
        .equals("footer.year", laravel::now().year())
        .equals("footer.version", laravel::VERSION)
        .equals("footer.company", json!({}))
        .equals("footer.socials", json!([]))
        .equals("footer.hasContactBar", false)
        .missing("footer.privacyUrl")
        .missing("footer.cookieUrl")
        .missing("footer.creditsUrl");

    Ok(())
}

#[laravel::test(app = with_company_data)]
async fn the_footer_shows_the_company_the_active_socials_and_the_settings(app: Application) -> laravel::Result<()> {
    create!(Social::factory() { title: "Email", icon: "square,envelope", link: "info@example.test", sort: 2, is_active: true })
        .await?;
    create!(Social::factory() { title: "GitHub", icon: "github", link: "https://example.test/@github", sort: 1, is_active: true })
        .await?;
    create!(Setting::factory() { key: "credits_url", value: "https://example.test/credits" }).await?;
    create!(Setting::factory() { key: "widgets:footer_contact", value: "1" }).await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .equals(
            "footer.company",
            json!({
                "legalName": "ERACMS_COMPANY_LEGAL_NAME",
                "address": "ERACMS_COMPANY_ADDRESS",
                "locality": "ERACMS_COMPANY_LOCALITY",
                "vat": "ERACMS_COMPANY_VAT",
                "phone": "ERACMS_COMPANY_PHONE",
                "fax": "ERACMS_COMPANY_FAX",
                "email": "ERACMS_CONTACT_EMAIL",
            }),
        )
        .equals(
            "footer.socials",
            json!([
                {"title": "GitHub", "icon": "github", "href": "https://example.test/@github", "opensInNewTab": true},
                {"title": "Email", "icon": "square,envelope", "href": "mailto:info@example.test", "opensInNewTab": false},
            ]),
        )
        .equals("footer.creditsUrl", "https://example.test/credits")
        .equals("footer.hasContactBar", true);

    Ok(())
}

#[laravel::test]
async fn the_contact_bar_stays_off_when_its_setting_is_zero(app: Application) -> laravel::Result<()> {
    create!(Setting::factory() { key: "widgets:footer_contact", value: "0" }).await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .equals("footer.hasContactBar", false);

    Ok(())
}

#[laravel::test]
async fn the_legal_links_follow_the_language_and_the_publication(app: Application) -> laravel::Result<()> {
    Article::compose(page("privacy", "informativa-privacy")).await?;
    Article::compose(ArticleInput {
        is_active: false,
        ..page("cookie-policy", "cookie")
    })
    .await?;

    for (locale, privacy) in [("en", "/en/privacy"), ("it", "/it/informativa-privacy")] {
        app.get(format!("/{locale}/"))
            .await
            .assert_inertia()
            .equals("footer.privacyUrl", privacy)
            .missing("footer.cookieUrl");
    }

    Ok(())
}

#[laravel::test]
async fn admin_pages_do_not_receive_the_footer(app: Application) -> laravel::Result<()> {
    let admin = login(&app, "su").await?;

    app.get("/admin-era")
        .with_cookies_from(&admin)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .missing("footer")
        .missing("homeUrl");

    Ok(())
}

#[laravel::test]
async fn a_blank_title_removes_the_links_to_that_language_alone(app: Application) -> laravel::Result<()> {
    let parent = Article::compose(ArticleInput {
        top_menu: Some(true),
        footer_menu: Some(true),
        ..page("privacy", "riservatezza")
    })
    .await?;
    Article::compose(ArticleInput {
        parent_id: Some(parent.id),
        top_menu: Some(false),
        ..page("child", "figlio")
    })
    .await?;
    let linked = app.get("/it/figlio").await;
    linked
        .assert_ok()
        .assert_inertia()
        .equals("footer.privacyUrl", "/it/riservatezza")
        .has("mainMenu.0")
        .has("footer.supportLinks.0")
        .has("parent");

    let mut text = parent.translation_in("en").await?.unwrap();
    update!(text { title: " \t" }).await?;
    app.get("/it/figlio")
        .await
        .assert_inertia()
        .equals("footer.privacyUrl", "/it/riservatezza")
        .has("mainMenu.0")
        .has("footer.supportLinks.0")
        .has("parent");
    app.get("/en/child")
        .await
        .assert_ok()
        .assert_inertia()
        .missing("footer.privacyUrl")
        .missing("mainMenu.0")
        .missing("footer.supportLinks.0")
        .missing("parent");
    Ok(())
}
