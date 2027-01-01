//! The parts of the Home: slider, metrics, About, latest News and final banner.

use crate::common::primary_italian;
use app::models::{
    Article, ArticleInput, ArticleTextInput, HpSlider, HpSliderTranslation, Metric, MetricTranslation, News,
    NewsTranslation, Setting, sent,
};
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::validation::Sometimes::Present;
use serde_json::json;

/// A Published Article with a text in both Website Locales, English and Italian, under these slugs.
fn published(slug: &str, secondary_slug: &str) -> ArticleInput {
    published_with("it", slug, secondary_slug)
}

fn published_with(secondary_locale: &str, slug: &str, secondary_slug: &str) -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: sent(slug),
        title: Some(format!("Title {slug}")),
        secondary: Some(
            [(
                secondary_locale.into(),
                ArticleTextInput {
                    slug: Present(Some(secondary_slug.into())),
                    title: Present(Some(format!("Title {secondary_slug}"))),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    }
}

async fn home() -> laravel::Result<Article> {
    Article::compose(published("home", "home")).await
}

/// A slide titled `name` in English, and `it name` in Italian when asked.
async fn slide(name: &str, sort: i32, link: Option<String>, italian: bool) -> laravel::Result<HpSlider> {
    let slider = create!(HpSlider {
        sort: Some(sort),
        is_active: true,
    })
    .await?;
    let mut texts = vec![("en", name.to_owned())];
    if italian {
        texts.push(("it", format!("it {name}")));
    }
    for (locale, title) in texts {
        create!(HpSliderTranslation {
            hp_slider_id: slider.id,
            locale: locale,
            title: title,
            link: link.clone(),
            btn_title: Some("Go".to_owned()),
        })
        .await?;
    }

    Ok(slider)
}

async fn set(key: &str, value: &str) -> laravel::Result<()> {
    let mut setting = Setting::query().filter(Setting::key.eq(key)).sole().await?;
    update!(setting { value: value }).await?;
    Ok(())
}

async fn titles(app: &Application) -> Vec<String> {
    let response = app.get("/en/").await;
    response.assert_ok();
    let inertia = response.assert_inertia();
    let slides = inertia.prop("slider.slides").expect("slider.slides");
    slides
        .as_array()
        .expect("slides")
        .iter()
        .map(|slide| slide["title"].as_str().expect("title").to_owned())
        .collect()
}

#[laravel::test]
async fn a_skeleton_home_once_published_shows_only_the_introduction(app: Application) -> laravel::Result<()> {
    seeders::skeleton().await?;
    let mut article = Article::query().sole().await?;
    update!(article { is_active: true }).await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .component("Home")
        .has("article.title")
        .missing("slider")
        .missing("metrics")
        .missing("about")
        .missing("news")
        .missing("banner");

    Ok(())
}

#[laravel::test]
async fn skeleton_defaults_to_ken_burns_and_manual_slide_order(_app: Application) -> laravel::Result<()> {
    seeders::settings().await?;

    for (key, value) in [("HP_SLIDER_TYPE", "ken-burns"), ("home:hpslider.sort", "sort")] {
        let setting = Setting::query().filter(Setting::key.eq(key)).sole().await?;
        assert_eq!(
            (setting.domain.as_str(), setting.value.as_deref()),
            ("website", Some(value))
        );
    }
    Ok(())
}

#[laravel::test]
async fn the_slider_settings_pick_the_type_and_the_order(app: Application) -> laravel::Result<()> {
    seeders::settings().await?;
    home().await?;
    slide("b", 1, None, true).await?;
    slide("a", 2, None, true).await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .equals("slider.type", "ken-burns");
    assert_eq!(titles(&app).await, ["b", "a"]);

    set("HP_SLIDER_TYPE", "swiper").await?;
    set("home:hpslider.sort", "title").await?;
    app.get("/en/").await.assert_inertia().equals("slider.type", "swiper");
    assert_eq!(titles(&app).await, ["a", "b"]);

    for invalid in ["nonsense", ""] {
        set("HP_SLIDER_TYPE", invalid).await?;
        set("home:hpslider.sort", invalid).await?;
        app.get("/en/")
            .await
            .assert_inertia()
            .equals("slider.type", "ken-burns");
        assert_eq!(titles(&app).await, ["b", "a"]);
    }
    Ok(())
}

#[laravel::test]
async fn the_slider_leaves_out_inactive_and_untranslated_slides(app: Application) -> laravel::Result<()> {
    home().await?;
    slide("english only", 1, None, false).await?;
    slide("both", 2, None, true).await?;
    let mut inactive = slide("inactive", 3, None, true).await?;
    update!(inactive { is_active: false }).await?;

    assert_eq!(titles(&app).await, ["english only", "both"]);
    let italian = app.get("/it/").await;
    let inertia = italian.assert_inertia();
    let slides = inertia.prop("slider.slides").expect("slider.slides");
    assert_eq!(slides.as_array().map(Vec::len), Some(1));
    assert_eq!(slides[0]["title"], "it both");
    Ok(())
}

#[laravel::test]
async fn a_slide_button_needs_a_link_that_resolves(app: Application) -> laravel::Result<()> {
    home().await?;
    let page = Article::compose(published("page", "pagina")).await?;
    let draft = Article::compose(ArticleInput {
        is_active: false,
        ..published("draft", "bozza")
    })
    .await?;
    let links = [
        Some("https://example.com/x".to_owned()),
        Some(page.id.to_string()),
        Some(draft.id.to_string()),
        Some("999999".to_owned()),
        None,
    ];
    for (sort, link) in (1..).zip(links) {
        slide(&format!("s{sort}"), sort, link, true).await?;
    }

    let response = app.get("/it/").await;
    let inertia = response.assert_inertia();
    let slides = inertia.prop("slider.slides").expect("slider.slides");
    assert_eq!(
        slides[0]["button"],
        json!({ "href": "https://example.com/x", "label": "Go" })
    );
    assert_eq!(slides[1]["button"]["href"], "/it/pagina");
    for slide in 2..5 {
        assert_eq!(slides[slide]["button"], json!(null));
    }
    Ok(())
}

#[laravel::test]
async fn the_slider_links_the_video_of_the_home_article(app: Application) -> laravel::Result<()> {
    let mut article = home().await?;
    slide("s", 1, None, true).await?;
    app.get("/en/").await.assert_inertia().missing("slider.videoUrl");

    update!(article {
        video: Some("intro.mp4".to_owned())
    })
    .await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .equals("slider.videoUrl", "/media/video/intro.mp4");
    Ok(())
}

#[laravel::test]
async fn the_metrics_are_the_active_ones_titled_in_the_locale_by_position(app: Application) -> laravel::Result<()> {
    home().await?;
    for (title, sort, is_active, italian) in [
        ("second", 2, true, true),
        ("first", 1, true, false),
        ("off", 0, false, true),
    ] {
        let metric = create!(Metric {
            value: 10 + sort,
            unit: Some("%".to_owned()),
            sort: Some(sort),
            is_active: is_active,
        })
        .await?;
        for locale in if italian { &["en", "it"][..] } else { &["en"][..] } {
            create!(MetricTranslation {
                metric_id: metric.id,
                locale: *locale,
                title: title,
            })
            .await?;
        }
    }

    let english = app.get("/en/").await;
    let inertia = english.assert_inertia();
    let metrics = inertia.prop("metrics").expect("metrics");
    assert_eq!(metrics.as_array().map(Vec::len), Some(2));
    assert_eq!(
        (&metrics[0]["title"], &metrics[0]["value"]),
        (&json!("first"), &json!(11))
    );
    assert_eq!(
        (&metrics[1]["title"], &metrics[1]["unit"]),
        (&json!("second"), &json!("%"))
    );
    let italian = app.get("/it/").await;
    assert_eq!(
        italian
            .assert_inertia()
            .prop("metrics")
            .expect("metrics")
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    Ok(())
}

#[laravel::test]
async fn about_leads_to_its_page_and_needs_a_published_text_in_the_locale(app: Application) -> laravel::Result<()> {
    home().await?;
    app.get("/en/").await.assert_inertia().missing("about");

    let mut about = Article::compose(ArticleInput {
        menu_title: sent("Who we are"),
        subtitle: sent("The project"),
        ..published("company", "azienda")
    })
    .await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .equals("about.title", "Title company")
        .equals("about.subtitle", "The project")
        .equals("about.button", json!({ "href": "/en/company", "label": "Who we are" }));
    app.get("/it/")
        .await
        .assert_inertia()
        .equals("about.button", json!({ "href": "/it/azienda", "label": null }));

    update!(about { is_active: false }).await?;
    app.get("/en/").await.assert_inertia().missing("about");
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn with_an_italian_primary_locale_about_is_found_as_azienda(app: Application) -> laravel::Result<()> {
    Article::compose(published_with("en", "home", "home")).await?;
    Article::compose(published_with("en", "azienda", "company")).await?;

    app.get("/en/")
        .await
        .assert_inertia()
        .equals("about.button.href", "/en/company");
    Ok(())
}

#[laravel::test]
async fn about_without_an_italian_text_is_absent_from_the_italian_home(app: Application) -> laravel::Result<()> {
    home().await?;
    Article::compose(ArticleInput {
        secondary: None,
        ..published("company", "azienda")
    })
    .await?;
    Article::compose(ArticleInput {
        secondary: None,
        ..published("call-to-action-banner", "banner")
    })
    .await?;

    app.get("/en/").await.assert_inertia().has("about").has("banner");
    app.get("/it/")
        .await
        .assert_inertia()
        .missing("about")
        .missing("banner");
    Ok(())
}

#[laravel::test]
async fn the_banner_button_follows_the_article_link(app: Application) -> laravel::Result<()> {
    home().await?;
    app.get("/en/").await.assert_inertia().missing("banner");
    let mut banner = Article::compose(published("call-to-action-banner", "banner")).await?;
    app.get("/en/")
        .await
        .assert_inertia()
        .equals("banner.button", json!(null));

    let page = Article::compose(published("page", "pagina")).await?;
    update!(banner {
        link: Some(page.id.to_string())
    })
    .await?;
    app.get("/it/")
        .await
        .assert_inertia()
        .equals("banner.title", "Title banner")
        .equals("banner.button.href", "/it/pagina");

    update!(banner { is_active: false }).await?;
    app.get("/en/").await.assert_inertia().missing("banner");
    Ok(())
}

#[laravel::test]
async fn the_home_shows_the_three_latest_visible_news(app: Application) -> laravel::Result<()> {
    home().await?;
    app.get("/en/").await.assert_inertia().missing("news");
    let day = |day| Some(date(2020, 1, day));
    let future: Option<Date> = Some(date(2999, 1, 1));
    for (name, published_at, is_active, locale) in [
        ("oldest", day(1), true, "en"),
        ("third", day(2), true, "en"),
        ("second", day(3), true, "en"),
        ("first", day(4), true, "en"),
        ("off", day(5), false, "en"),
        ("future", future, true, "en"),
        ("italian", day(6), true, "it"),
    ] {
        let news = create!(News {
            published_at: published_at,
            is_active: is_active,
        })
        .await?;
        create!(NewsTranslation {
            news_id: news.id,
            locale: locale,
            title: name,
            slug: name,
        })
        .await?;
    }

    let response = app.get("/en/").await;
    let inertia = response.assert_inertia();
    let news = inertia.prop("news").expect("news");
    let hrefs: Vec<_> = news
        .as_array()
        .expect("news")
        .iter()
        .map(|card| &card["href"])
        .collect();
    assert_eq!(hrefs, ["/en/news/first", "/en/news/second", "/en/news/third"]);
    Ok(())
}

#[laravel::test]
async fn about_and_banner_follow_the_title_of_the_requested_language(app: Application) -> laravel::Result<()> {
    home().await?;
    for (slug, italian) in [("company", "azienda"), ("call-to-action-banner", "invito")] {
        let article = Article::compose(published(slug, italian)).await?;
        let mut text = article.translation_in("en").await?.unwrap();
        update!(text { title: " " }).await?;
    }

    app.get("/it/")
        .await
        .assert_inertia()
        .equals("about.title", "Title azienda")
        .equals("banner.title", "Title invito");
    app.get("/en/")
        .await
        .assert_inertia()
        .missing("about")
        .missing("banner");
    Ok(())
}
