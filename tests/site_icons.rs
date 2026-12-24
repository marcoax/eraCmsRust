mod common;

use app::models::{Article, ArticleInput, sent};
use common::single_website_locale;
use laravel::testing::prelude::*;

const FAVICON: &str = r#"<link rel="icon" href="/favicon.ico""#;
const MANIFEST: &str = "/website/others/manifest.json";

async fn publish(slug: &str) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        is_active: true,
        slug: sent(slug),
        title: Some("Benvenuti".into()),
        ..Default::default()
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn website_pages_link_the_app_icons_and_the_manifest(app: Application) {
    for path in ["/en/", "/en/missing"] {
        app.get(path)
            .await
            .assert_see_html(FAVICON)
            .assert_see_html(&format!(r#"<link rel="manifest" href="{MANIFEST}">"#))
            .assert_see_html(
                r#"<link rel="apple-touch-icon-precomposed" href="/website/images/icons/icon-192x192.png">"#,
            )
            .assert_see_html(r#"<meta name="mobile-web-app-capable" content="yes">"#);
    }
}

#[laravel::test]
async fn admin_pages_link_only_the_favicon(app: Application) {
    let response = app.get("/admin-era/login").await;

    response
        .assert_ok()
        .assert_see_html(FAVICON)
        .assert_dont_see_html(MANIFEST);
    response.assert_head().missing("og:image");
}

#[laravel::test]
async fn every_icon_of_the_manifest_is_served(app: Application) {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../public/website/others/manifest.json")).expect("a JSON manifest");
    let icons = manifest["icons"].as_array().expect("a list of icons");
    assert!(!icons.is_empty());

    app.get(MANIFEST).await.assert_ok();
    for icon in icons {
        app.get(icon["src"].as_str().expect("an icon address"))
            .await
            .assert_ok();
    }
}

#[laravel::test]
async fn home_and_article_pages_share_the_default_social_image(app: Application) -> laravel::Result<()> {
    publish("home").await?;
    publish("about-us").await?;
    let image = format!("{}/website/images/logo-share.jpg", laravel::config().app.url);

    for path in ["/en/", "/en/about-us"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_head()
            .meta("og:image", &image)
            .meta("twitter:image", &image);
    }
    app.get("/website/images/logo-share.jpg").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn robots_txt_allows_everything_without_naming_the_admin_path(app: Application) {
    assert_robots_txt_allows_everything(&app).await;
}

#[laravel::test(app = single_website_locale)]
async fn robots_txt_comes_before_the_articles_of_a_single_website_locale(app: Application) {
    assert_robots_txt_allows_everything(&app).await;
}

/// The whole file is compared, so a line naming the Admin Path fails too.
async fn assert_robots_txt_allows_everything(app: &Application) {
    let response = app.get("/robots.txt").await;

    response.assert_ok();
    assert_eq!(response.text(), "User-agent: *\nDisallow:\n");
}
