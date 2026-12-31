//! The head metadata that website pages take from the SEO fields of an Article or News.

use app::models::{Article, ArticleInput, ArticleTextInput, News, NewsTranslation, Tag, sent};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::validation::Sometimes::Present;

/// A Published Article with the same text in both Website Locales.
fn article(slug: &str) -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: sent(slug),
        title: Some("About us".into()),
        description: sent("<p>Our <strong>story</strong></p><p>Fish &amp; chips</p>"),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Chi siamo".into())),
                    slug: Present(Some(if slug == "home" {
                        slug.into()
                    } else {
                        format!("it-{slug}")
                    })),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    }
}

fn with_seo(slug: &str) -> ArticleInput {
    ArticleInput {
        seo_title: sent("Search title"),
        seo_description: sent("Search description"),
        ..article(slug)
    }
}

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

fn site(title: &str) -> String {
    format!("{title} · {}", laravel::config().app.name)
}

#[laravel::test]
async fn the_seo_title_and_description_win_over_the_content(app: Application) -> laravel::Result<()> {
    Article::compose(with_seo("home")).await?;
    Article::compose(with_seo("about-us")).await?;

    for path in ["/en/", "/en/about-us"] {
        app.get(path)
            .await
            .assert_head()
            .title(&site("Search title"))
            .meta("description", "Search description")
            .missing("robots");
    }

    Ok(())
}

#[laravel::test]
async fn empty_seo_fields_fall_back_to_the_title_and_the_plain_description(app: Application) -> laravel::Result<()> {
    let blank = |slug| ArticleInput {
        seo_title: sent(" "),
        seo_description: sent(""),
        ..article(slug)
    };
    Article::compose(blank("home")).await?;
    Article::compose(blank("about-us")).await?;

    for path in ["/en/", "/en/about-us"] {
        app.get(path)
            .await
            .assert_head()
            .title(&site("About us"))
            .meta("description", "Our story Fish & chips");
    }

    Ok(())
}

#[laravel::test]
async fn a_long_description_is_cut_at_160_characters(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        description: sent(&format!("<p>{}</p>", "è".repeat(200))),
        ..article("about-us")
    })
    .await?;

    app.get("/en/about-us")
        .await
        .assert_head()
        .meta("description", &format!("{}...", "è".repeat(160)));

    Ok(())
}

#[laravel::test]
async fn without_any_description_the_page_has_no_meta_description(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        description: sent("<p> </p>"),
        ..article("about-us")
    })
    .await?;

    app.get("/en/about-us").await.assert_head().missing("description");

    Ok(())
}

#[laravel::test]
async fn the_search_engine_exclusion_applies_to_its_own_website_locale(app: Application) -> laravel::Result<()> {
    for slug in ["home", "about-us"] {
        Article::compose(ArticleInput {
            seo_no_index: Present(true),
            ..article(slug)
        })
        .await?;
    }

    for (excluded, indexed) in [("/en/", "/it/"), ("/en/about-us", "/it/it-about-us")] {
        app.get(excluded).await.assert_head().meta("robots", "noindex");
        app.get(indexed).await.assert_head().missing("robots");
    }

    Ok(())
}

#[laravel::test]
async fn the_canonical_url_keeps_only_the_page_of_the_query(app: Application) -> laravel::Result<()> {
    Article::compose(article("home")).await?;
    Article::compose(article("about-us")).await?;

    for (path, canonical) in [
        ("/en/", "/en"),
        ("/en/about-us", "/en/about-us"),
        ("/en/about-us/", "/en/about-us"),
        ("/en/about-us?utm_source=mail&homepage=2", "/en/about-us"),
        ("/en/about-us?page=2&utm_source=mail", "/en/about-us?page=2"),
    ] {
        app.get(path).await.assert_head().link("canonical", &url(canonical));
    }

    Ok(())
}

#[laravel::test]
async fn the_contacts_page_and_the_news_list_use_their_article(app: Application) -> laravel::Result<()> {
    Article::compose(with_seo("contacts")).await?;
    Article::compose(with_seo("news")).await?;

    for path in ["/en/contacts", "/en/news"] {
        app.get(path)
            .await
            .assert_head()
            .title(&site("Search title"))
            .meta("description", "Search description")
            .link("canonical", &url(path));
    }

    Ok(())
}

#[laravel::test]
async fn the_canonical_url_of_a_paginated_news_list_drops_other_parameters(app: Application) -> laravel::Result<()> {
    Article::compose(article("news")).await?;
    let tag = create!(Tag { slug: "alpha/beta" }).await?;
    for number in 1..=5 {
        let news = create!(News { is_active: true }).await?;
        create!(NewsTranslation {
            news_id: news.id,
            locale: "en",
            title: format!("Opening {number}"),
            slug: format!("opening-{number}"),
        })
        .await?;
        news.tags().attach(tag.id).await?;
    }

    for path in ["/en/news", "/en/news/tags/alpha%2Fbeta"] {
        app.get(format!("{path}?utm_source=mail&page=2&sort=title"))
            .await
            .assert_ok()
            .assert_head()
            .link("canonical", &url(&format!("{path}?page=2")));
    }

    Ok(())
}

#[laravel::test]
async fn a_news_page_takes_its_metadata_from_the_news(app: Application) -> laravel::Result<()> {
    let news = create!(News { is_active: true }).await?;
    create!(NewsTranslation {
        news_id: news.id,
        locale: "en",
        title: "Opening",
        slug: "opening",
        description: "<p>We are <em>open</em></p>",
    })
    .await?;
    create!(NewsTranslation {
        news_id: news.id,
        locale: "it",
        title: "Apertura",
        slug: "apertura",
        seo_title: "Titolo per la ricerca",
        seo_description: "Descrizione per la ricerca",
        seo_no_index: true,
    })
    .await?;

    app.get("/en/news/opening")
        .await
        .assert_head()
        .title(&site("Opening"))
        .meta("description", "We are open")
        .link("canonical", &url("/en/news/opening"))
        .missing("robots");
    app.get("/it/news/apertura")
        .await
        .assert_head()
        .title(&site("Titolo per la ricerca"))
        .meta("description", "Descrizione per la ricerca")
        .meta("robots", "noindex");

    Ok(())
}
