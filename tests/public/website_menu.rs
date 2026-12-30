use crate::common::login;
use app::models::{Article, ArticleInput, ArticleTextInput, Setting, sent};
use app::seeders;
use laravel::model::update;
use laravel::testing::prelude::*;

/// A Published Article of the main menu, with a text in both Website Locales.
fn page(slug: &str) -> ArticleInput {
    ArticleInput {
        is_active: true,
        top_menu: Some(true),
        slug: sent(slug),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: sent(&format!("{slug} it")),
                    slug: sent(&format!("{slug}-it")),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..ArticleInput::titled(slug)
    }
}

/// The addresses of the main menu and of the Support column on the Home of a Website Locale.
async fn addresses(app: &Application, locale: &str) -> [Vec<String>; 2] {
    let response = app.get(format!("/{locale}/")).await;
    let mut found = [Vec::new(), Vec::new()];
    for (path, found) in ["mainMenu", "footer.supportLinks"].into_iter().zip(&mut found) {
        response
            .assert_inertia()
            .satisfies(path, |entries: Vec<serde_json::Value>| {
                *found = entries
                    .iter()
                    .map(|entry| entry["href"].as_str().unwrap_or_default().to_owned())
                    .collect();
                true
            });
    }
    found
}

#[laravel::test]
async fn the_menu_lists_the_flagged_published_articles_by_sort_then_id(app: Application) -> laravel::Result<()> {
    for (slug, sort) in [("third", 30), ("first", 10), ("second", 10)] {
        Article::compose(ArticleInput {
            sort: Some(sort),
            ..page(slug)
        })
        .await?;
    }
    Article::compose(ArticleInput {
        top_menu: Some(false),
        ..page("off-menu")
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: false,
        ..page("draft")
    })
    .await?;

    let [menu, support] = addresses(&app, "en").await;
    assert_eq!(menu, ["/en/first", "/en/second", "/en/third"]);
    assert!(support.is_empty());

    Ok(())
}

#[laravel::test]
async fn an_article_without_a_text_in_the_locale_is_in_neither_list(app: Application) -> laravel::Result<()> {
    let both = |slug| ArticleInput {
        footer_menu: Some(true),
        ..page(slug)
    };
    Article::compose(both("translated")).await?;
    Article::compose(ArticleInput {
        secondary: None,
        ..both("english-only")
    })
    .await?;

    for (locale, expected) in [
        ("en", vec!["/en/translated", "/en/english-only"]),
        ("it", vec!["/it/translated-it"]),
    ] {
        let [menu, support] = addresses(&app, locale).await;
        assert_eq!(menu, expected);
        assert_eq!(support, expected);
    }

    Ok(())
}

#[laravel::test]
async fn the_support_column_lists_the_published_footer_articles_by_sort(app: Application) -> laravel::Result<()> {
    let footer = |slug, sort| ArticleInput {
        top_menu: Some(false),
        footer_menu: Some(true),
        sort: Some(sort),
        ..page(slug)
    };
    Article::compose(footer("last", 20)).await?;
    Article::compose(footer("first", 10)).await?;
    Article::compose(ArticleInput {
        is_active: false,
        ..footer("draft", 5)
    })
    .await?;

    let [menu, support] = addresses(&app, "en").await;
    assert!(menu.is_empty());
    assert_eq!(support, ["/en/first", "/en/last"]);

    Ok(())
}

#[laravel::test]
async fn an_entry_has_its_parent_and_the_menu_title_before_the_title(app: Application) -> laravel::Result<()> {
    let parent = Article::compose(ArticleInput {
        menu_title: sent("About"),
        ..page("about-us")
    })
    .await?;
    let child = Article::compose(ArticleInput {
        parent_id: Some(parent.id),
        menu_title: sent("  "),
        seo_title: sent("Our team"),
        ..page("team")
    })
    .await?;

    app.get("/en/team")
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "mainMenu",
            json!([
                {"id": parent.id, "parentId": null, "label": "About", "title": "About", "href": "/en/about-us"},
                {"id": child.id, "parentId": parent.id, "label": "team", "title": "Our team", "href": "/en/team"},
            ]),
        )
        .equals("currentArticle", json!({"id": child.id, "parentId": parent.id}));

    Ok(())
}

#[laravel::test]
async fn a_full_url_replaces_the_page_but_not_an_article_id_nor_on_home(app: Application) -> laravel::Result<()> {
    let linked = |slug, link: &str| ArticleInput {
        link: sent(link),
        ..page(slug)
    };
    let home = Article::compose(ArticleInput {
        secondary: None,
        ..linked("home", "https://example.test/home")
    })
    .await?;
    Article::compose(linked("external", "https://example.test/docs")).await?;
    Article::compose(linked("by-id", &home.id.to_string())).await?;

    let [menu, _] = addresses(&app, "en").await;
    assert_eq!(menu, ["/en/", "https://example.test/docs", "/en/by-id"]);
    app.get("/en/")
        .await
        .assert_inertia()
        .equals("currentArticle", json!({"id": home.id}));

    Ok(())
}

#[laravel::test]
async fn admin_pages_do_not_receive_the_menu(app: Application) -> laravel::Result<()> {
    let admin = login(&app, "su").await?;

    app.get("/admin-era")
        .with_cookies_from(&admin)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .missing("mainMenu")
        .missing("menuType");

    Ok(())
}

#[laravel::test]
async fn the_website_uses_the_configured_menu_or_the_default_menu(app: Application) -> laravel::Result<()> {
    Article::compose(page("home")).await?;
    app.get("/en/").await.assert_inertia().equals("menuType", "default");

    seeders::settings().await?;
    let mut setting = Setting::query().filter(Setting::key.eq("MENU_TYPE")).sole().await?;
    assert_eq!(
        (setting.domain.as_str(), setting.value.as_deref()),
        ("website", Some("fullscreen"))
    );
    app.get("/en/").await.assert_inertia().equals("menuType", "fullscreen");

    for (value, expected) in [
        ("slide", "slide"),
        ("default", "default"),
        ("invalid", "default"),
        ("", "default"),
    ] {
        update!(setting { value: value }).await?;
        app.get("/en/").await.assert_inertia().equals("menuType", expected);
    }
    Ok(())
}
