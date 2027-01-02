//! The News pages of the website.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::{assert_hreflang, primary_italian, single_website_locale};
use app::admin_list::today;
use app::models::{Article, ArticleInput, News, NewsTranslation, Tag, TagTranslation, sent};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, date};

/// A News with a text in both Website Locales: `name` in English, `it-name` as the Italian slug.
async fn news(name: &str, published_at: Option<Date>) -> laravel::Result<News> {
    let news = create!(News {
        published_at: published_at,
        is_active: true,
    })
    .await?;
    for (locale, title, slug) in [
        ("en", format!("News {name}"), name.to_owned()),
        ("it", format!("Notizia {name}"), format!("it-{name}")),
    ] {
        create!(NewsTranslation {
            news_id: news.id,
            locale: locale,
            title: title,
            slug: slug,
            description: "<p>Text</p>",
        })
        .await?;
    }

    Ok(news)
}

fn day(day: i8) -> Option<Date> {
    Some(date(2020, 1, day))
}

async fn tag(slug: &str) -> laravel::Result<Tag> {
    let tag = create!(Tag {
        slug: Some(slug.to_owned()),
    })
    .await?;
    for (locale, title) in [("en", format!("Tag {slug}")), ("it", format!("Etichetta {slug}"))] {
        create!(TagTranslation {
            tag_id: tag.id,
            locale: locale,
            title: title,
        })
        .await?;
    }

    Ok(tag)
}

fn list_article() -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: sent("news"),
        title: Some("Our news".into()),
        ..Default::default()
    }
}

#[laravel::test]
async fn the_list_features_the_newest_news_and_pages_four_at_a_time(app: Application) -> laravel::Result<()> {
    for n in 1..=5 {
        news(&format!("n{n}"), day(n)).await?;
    }

    app.get("/en/news")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .equals("title", "News")
        .equals("listUrl", "/en/news")
        .equals("featured.href", "/en/news/n5")
        .equals("featured.title", "News n5")
        .equals("featured.date", "05.01.2020")
        .equals("featured.excerpt", "Text")
        .equals("posts.0.href", "/en/news/n4")
        .equals("posts.2.href", "/en/news/n2")
        .missing("posts.3")
        .has("pagination");

    app.get("/en/news?page=2")
        .await
        .assert_inertia()
        .missing("featured")
        .equals("posts.0.href", "/en/news/n1")
        .missing("posts.1");

    Ok(())
}

#[laravel::test]
async fn a_page_beyond_the_last_redirects_to_the_first_of_the_same_list(app: Application) -> laravel::Result<()> {
    let tag = tag("php").await?;
    news("one", day(1)).await?.tags().attach(tag.id).await?;

    app.get("/en/news?page=2")
        .await
        .assert_redirect()
        .assert_header("location", "/en/news");
    app.get("/it/news/tags/php?page=9")
        .await
        .assert_redirect()
        .assert_header("location", "/it/news/tags/php");

    Ok(())
}

#[laravel::test]
async fn only_visible_news_are_listed_newest_first_and_have_a_page(app: Application) -> laravel::Result<()> {
    news("older", Some(today()?.checked_sub(5.days())?)).await?;
    news("today", Some(today()?)).await?;
    // Undated: it sorts by its creation date, which is now.
    news("undated", None).await?;
    news("future", Some(today()?.checked_add(1.day())?)).await?;
    let mut inactive = news("inactive", day(1)).await?;
    update!(inactive { is_active: false }).await?;
    for (name, title) in [
        ("untitled", Some("")),
        ("whitespace", Some(" \t\n\u{3000}")),
        ("untranslated", None),
    ] {
        let news = news(name, day(1)).await?;
        let mut text = news.translation_in("en").await?.unwrap();
        match title {
            Some(title) => update!(text { title: title }).await?,
            None => {
                // The Primary Locale text refuses its own deletion through the hooks.
                NewsTranslation::query()
                    .filter(NewsTranslation::id.eq(text.id))
                    .delete()
                    .await?;
            }
        }
    }

    app.get("/en/news")
        .await
        .assert_inertia()
        .equals("featured.href", "/en/news/undated")
        .equals("posts.0.href", "/en/news/today")
        .equals("posts.1.href", "/en/news/older")
        .missing("posts.2")
        .missing("pagination");

    for slug in [
        "future",
        "inactive",
        "untitled",
        "whitespace",
        "untranslated",
        "unknown",
        "a%00",
        "a%2Fb",
        "older/more",
    ] {
        app.get(format!("/en/news/{slug}")).await.assert_not_found();
    }
    app.get("/en/news/older").await.assert_ok();
    // Without an English text, the Italian one still has its page.
    app.get("/it/news/it-untranslated").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn ties_are_listed_by_id_descending(app: Application) -> laravel::Result<()> {
    news("first", day(1)).await?;
    news("second", day(1)).await?;

    app.get("/en/news")
        .await
        .assert_inertia()
        .equals("featured.href", "/en/news/second")
        .equals("posts.0.href", "/en/news/first");

    Ok(())
}

#[laravel::test]
async fn a_tag_page_lists_exactly_its_tag_and_the_filter_leaves_out_unused_ones(
    app: Application,
) -> laravel::Result<()> {
    let php = tag("php").await?;
    let php8 = tag("php-8").await?;
    let unused = tag("unused").await?;
    news("old", day(1)).await?.tags().attach(php.id).await?;
    news("new", day(2)).await?.tags().attach(php8.id).await?;
    news("hidden", Some(today()?.checked_add(1.day())?))
        .await?
        .tags()
        .attach(unused.id)
        .await?;

    app.get("/it/news/tags/php")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .equals("tag", "php")
        .equals("featured.href", "/it/news/it-old")
        .equals("featured.tag", "Etichetta php")
        .missing("posts.0")
        .equals("tags.0.href", "/it/news/tags/php")
        .equals("tags.1.href", "/it/news/tags/php-8")
        .missing("tags.2");

    for slug in ["unused", "unknown", "a%00", "a%2Fb"] {
        app.get(format!("/en/news/tags/{slug}"))
            .await
            .assert_ok()
            .assert_inertia()
            .missing("featured")
            .missing("posts.0");
    }
    for path in ["/en/news/tags", "/en/news/tags/php/more", "/en/news//php"] {
        app.get(path).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_pagination_keeps_the_tag(app: Application) -> laravel::Result<()> {
    let tag = tag("php").await?;
    for n in 1..=5 {
        news(&format!("n{n}"), day(n)).await?.tags().attach(tag.id).await?;
    }

    app.get("/en/news/tags/php")
        .await
        .assert_inertia()
        .equals("pagination.2.url", "/en/news/tags/php?page=2");

    Ok(())
}

#[laravel::test]
async fn the_detail_draws_its_parts_and_nothing_for_those_without_content(app: Application) -> laravel::Result<()> {
    let tag = tag("php").await?;
    let mut full = news("full", day(3)).await?;
    update!(full {
        video: Some("3LXr89pMU2Q".to_owned())
    })
    .await?;
    full.tags().attach(tag.id).await?;
    let mut text = full.translation_in("en").await?.unwrap();
    update!(text {
        subtitle: Some("At last".to_owned())
    })
    .await?;
    let mut bare = news("bare", None).await?.translation_in("en").await?.unwrap();
    update!(bare { description: None }).await?;

    app.get("/en/news/full")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Show")
        .equals("listTitle", "News")
        .equals("news.title", "News full")
        .equals("news.subtitle", "At last")
        .equals("news.date", "03.01.2020")
        .equals("news.video", "3LXr89pMU2Q")
        .equals("news.description", "<p>Text</p>")
        .equals("news.tags.0.href", "/en/news/tags/php")
        .equals("latest.0.href", "/en/news/bare")
        .equals("latest.1.href", "/en/news/full")
        .has("news.url");

    app.get("/en/news/bare")
        .await
        .assert_inertia()
        .missing("news.date")
        .missing("news.subtitle")
        .missing("news.description")
        .missing("news.video")
        .missing("news.image")
        .missing("news.document")
        .missing("news.tags.0");

    Ok(())
}

#[laravel::test]
async fn the_detail_lists_only_the_six_latest_news(app: Application) -> laravel::Result<()> {
    for n in 1..=7 {
        news(&format!("n{n}"), day(n)).await?;
    }

    app.get("/en/news/n1")
        .await
        .assert_inertia()
        .equals("latest.0.href", "/en/news/n7")
        .equals("latest.5.href", "/en/news/n2")
        .missing("latest.6");

    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn news_hreflang_is_reciprocal_for_translated_slugs_and_pagination(app: Application) -> laravel::Result<()> {
    for number in 1..=5 {
        news(&format!("opening-{number}"), day(number)).await?;
    }

    for path in ["/en/news/opening-1?tracking=x", "/it/news/it-opening-1"] {
        let response = app.get(path).await;
        assert_hreflang(
            response.assert_ok(),
            &[
                ("en", "/en/news/opening-1"),
                ("it", "/it/news/it-opening-1"),
                ("x-default", "/it/news/it-opening-1"),
            ],
        );
    }

    for path in ["/en/news?tracking=x&page=2", "/it/news?page=2&sort=y"] {
        let response = app.get(path).await;
        assert_hreflang(
            response.assert_ok(),
            &[
                ("en", "/en/news?page=2"),
                ("it", "/it/news?page=2"),
                ("x-default", "/it/news?page=2"),
            ],
        );
    }
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn news_without_primary_locale_text_has_no_x_default(app: Application) -> laravel::Result<()> {
    let news = create!(News { is_active: true }).await?;
    for (locale, title, slug) in [("en", "Opening", "opening"), ("it", "", "apertura")] {
        create!(NewsTranslation {
            news_id: news.id,
            locale: locale,
            title: title,
            slug: slug,
        })
        .await?;
    }
    let response = app.get("/en/news/opening").await;
    assert_hreflang(response.assert_ok(), &[("en", "/en/news/opening")]);
    response.assert_inertia().equals(
        "websiteLocales",
        json!([
            {"locale": "en", "name": "English", "href": "/en/news/opening"}
        ]),
    );
    app.get("/it/news/apertura")
        .await
        .assert_not_found()
        .assert_dont_see_html("hreflang=");
    Ok(())
}

#[laravel::test]
async fn the_language_selector_leads_to_the_same_news_where_it_is_visible(app: Application) -> laravel::Result<()> {
    news("both", day(1)).await?;
    let mut text = news("english", day(1)).await?.translation_in("it").await?.unwrap();
    update!(text { title: "" }).await?;

    let mut unslugged = news("unslugged", day(1)).await?.translation_in("it").await?.unwrap();
    update!(unslugged { slug: None }).await?;

    let response = app.get("/en/news/both?page=1").await;
    response
        .assert_inertia()
        .equals("websiteLocales.0.href", "/en/news/both")
        .equals("websiteLocales.1.href", "/it/news/it-both");
    response
        .assert_head()
        .link("alternate", &format!("{}/it/news/it-both", laravel::config().app.url));

    for slug in ["english", "unslugged"] {
        let path = format!("/en/news/{slug}");
        let response = app.get(&path).await;
        assert_hreflang(&response, &[("en", &path), ("x-default", &path)]);
        response
            .assert_ok()
            .assert_inertia()
            .equals("websiteLocales.0.href", path)
            .missing("websiteLocales.1");
        app.get(format!("/it/news/it-{slug}"))
            .await
            .assert_not_found()
            .assert_dont_see_html("hreflang=")
            .assert_inertia()
            .equals("websiteLocales.0.href", "/en/")
            .equals("websiteLocales.1.href", "/it/");
    }
    app.get("/en/news?page=1")
        .await
        .assert_inertia()
        .equals("websiteLocales.1.href", "/it/news?page=1");

    Ok(())
}

#[laravel::test]
async fn the_news_pages_win_over_an_article_named_news_that_titles_the_list(app: Application) -> laravel::Result<()> {
    let article = Article::compose(list_article()).await?;
    news("one", day(1)).await?;

    app.get("/en/news")
        .await
        .assert_inertia()
        .component("News/Index")
        .equals("title", "Our news")
        .equals("currentArticle.id", article.id);
    app.get("/en/news/one")
        .await
        .assert_inertia()
        .equals("currentArticle.id", article.id)
        .equals("listTitle", "Our news");
    assert_eq!(
        article
            .translation_in("en")
            .await?
            .unwrap()
            .page_path()
            .await?
            .as_deref(),
        Some("/en/news")
    );

    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_one_website_locale_the_news_pages_have_no_prefix(app: Application) -> laravel::Result<()> {
    Article::compose(list_article()).await?;
    let tag = tag("php").await?;
    news("one", day(1)).await?.tags().attach(tag.id).await?;

    app.get("/news")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .equals("title", "Our news")
        .equals("featured.href", "/news/one")
        .missing("websiteLocales");
    app.get("/news/one").await.assert_inertia().component("News/Show");
    app.get("/news/tags/php")
        .await
        .assert_inertia()
        .equals("featured.href", "/news/one");
    app.get("/news/unknown").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn news_publication_agrees_in_both_directions_and_for_tags(_app: Application) -> laravel::Result<()> {
    use app::models::{NewsBuilder, NewsTranslationBuilder, SlugBuilder, TranslationBuilder, TranslationQuery};

    let tag = tag("hidden").await?;
    let blank = news("blank", None).await?;
    blank.tags().attach(tag.id).await?;
    let mut text = blank.translation_in("it").await?.unwrap();
    update!(text { title: " \t\n" }).await?;
    assert!(!Tag::with_visible_news("it")?.exists().await?);
    assert!(Tag::with_visible_news("en")?.exists().await?);

    let mut inactive = news("inactive", None).await?;
    update!(inactive { is_active: false }).await?;
    news("future", Some(today()?.checked_add(1.day())?)).await?;
    news("today", Some(today()?)).await?;
    news("undated", None).await?;
    for (name, expected) in [
        ("inactive", false),
        ("future", false),
        ("today", true),
        ("undated", true),
        ("blank", false),
    ] {
        let found = NewsTranslation::query()
            .for_locale("it")
            .by_slug(&format!("it-{name}"))
            .published()?
            .first()
            .await?;
        assert_eq!(found.is_some(), expected, "{name}");
    }
    assert_eq!(News::query().published("it")?.count().await?, 2);
    let mut unslugged = blank.translation_in("en").await?.unwrap();
    update!(unslugged { slug: None }).await?;
    let loaded = News::query()
        .published("en")?
        .with_locale("en")
        .find_or_fail(blank.id)
        .await?;
    assert!(loaded.localized_translation.as_ref().unwrap().page_path().is_none());
    Ok(())
}

/// The SELECTs on this table alone while `path` is requested.
async fn reads_of(app: &Application, path: &str, table: &str) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let counter = count.clone();
    let from = format!("from {table} ");
    db::listen(move |query| {
        let sql = format!("{} ", query.sql.to_lowercase().replace('"', ""));
        // The first `from` is the table read, a later one belongs to a subquery.
        if sql.find(" from ").is_some_and(|at| sql[at + 1..].starts_with(&from)) {
            counter.fetch_add(1, Ordering::Relaxed);
        }
    });
    app.get(path).await.assert_ok();
    count.load(Ordering::Relaxed)
}

#[laravel::test]
async fn the_list_reads_the_texts_once_for_one_or_many_news(app: Application) -> laravel::Result<()> {
    news("one", day(1)).await?;
    assert_eq!(reads_of(&app, "/en/news", "news_translations").await, 1);
    for n in 2..=4 {
        news(&format!("n{n}"), day(n)).await?;
    }
    assert_eq!(reads_of(&app, "/en/news", "news_translations").await, 1);
    Ok(())
}

#[laravel::test]
async fn a_detail_page_reads_its_texts_once(app: Application) -> laravel::Result<()> {
    news("one", day(1)).await?;
    // One read for the News itself, one for the latest News beside it.
    assert_eq!(reads_of(&app, "/en/news/one", "news_translations").await, 2);
    Ok(())
}
