use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::login;
use app::http::website_menu::{MainMenuPolicy, Untranslated, main_menu_with};
use app::models::{Article, ArticleInput, ArticleTextInput, Setting, sent};
use app::seeders;
use laravel::db;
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

    app.get("/en/about-us/team")
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "mainMenu",
            json!([
                {"id": parent.id, "parentId": null, "label": "About", "title": "About", "href": "/en/about-us"},
                {"id": child.id, "parentId": parent.id, "label": "team", "title": "Our team", "href": "/en/about-us/team"},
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

/// The main menu in Italian under `policy`, each entry as its id, parent and address.
async fn italian_menu(policy: MainMenuPolicy) -> laravel::Result<Vec<(u64, Option<u64>, Option<String>)>> {
    let entries = serde_json::to_value(main_menu_with("it", policy).await?)?;
    Ok(entries
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| {
            (
                entry["id"].as_u64().expect("an id"),
                entry["parentId"].as_u64(),
                entry["href"].as_str().map(str::to_owned),
            )
        })
        .collect())
}

async fn under(parent: &Article, slug: &str) -> laravel::Result<Article> {
    Article::compose(ArticleInput {
        parent_id: Some(parent.id),
        ..page(slug)
    })
    .await
}

fn linked(article: &Article, parent: Option<&Article>, slug: &str) -> (u64, Option<u64>, Option<String>) {
    (
        article.id,
        parent.map(|parent| parent.id),
        Some(format!("/it/{slug}-it")),
    )
}

#[laravel::test]
async fn an_inactive_parent_takes_its_branch_unless_its_children_are_promoted(app: Application) -> laravel::Result<()> {
    let hidden = Article::compose(ArticleInput {
        is_active: false,
        ..page("hidden")
    })
    .await?;
    let child = Article::compose(ArticleInput {
        parent_id: Some(hidden.id),
        footer_menu: Some(true),
        ..page("child")
    })
    .await?;
    under(&child, "grandchild").await?;

    assert_eq!(italian_menu(MainMenuPolicy::default()).await?, []);
    let promoting = MainMenuPolicy {
        promote_inactive: true,
        ..Default::default()
    };
    // The grandchild stays a third level Article, promotion or not.
    assert_eq!(
        italian_menu(promoting).await?,
        [linked(&child, None, "hidden-it/child")]
    );

    let [menu, support] = addresses(&app, "it").await;
    assert!(menu.is_empty());
    assert_eq!(support, ["/it/hidden-it/child-it"]);
    app.get("/it/hidden-it/child-it").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_untranslated_parent_is_skipped_promoted_past_or_shown_as_a_label(_app: Application) -> laravel::Result<()> {
    let untranslated = Article::compose(ArticleInput {
        secondary: None,
        ..page("english")
    })
    .await?;
    let child = under(&untranslated, "child").await?;
    under(&child, "grandchild").await?;
    let with = |untranslated| MainMenuPolicy {
        untranslated,
        ..Default::default()
    };

    assert_eq!(italian_menu(MainMenuPolicy::default()).await?, []);
    assert_eq!(italian_menu(with(Untranslated::PromoteChildren)).await?, []);
    assert_eq!(
        italian_menu(with(Untranslated::GroupingLabel)).await?,
        [(untranslated.id, None, None)]
    );
    let label = serde_json::to_value(main_menu_with("it", with(Untranslated::GroupingLabel)).await?)?;
    assert_eq!(label[0]["label"], format!("Senza titolo #{}", untranslated.id));
    assert_eq!(label.as_array().expect("a list").len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_rule_that_leaves_the_branch_out_wins_over_one_that_promotes(_app: Application) -> laravel::Result<()> {
    for (slug, top_menu, is_active) in [("off-menu", false, false), ("inactive", true, false)] {
        let parent = Article::compose(ArticleInput {
            top_menu: Some(top_menu),
            is_active,
            secondary: None,
            ..page(slug)
        })
        .await?;
        under(&parent, &format!("{slug}-child")).await?;
    }

    // The inactive parent is untranslated too, and that rule still skips.
    let promoting_inactive = MainMenuPolicy {
        promote_inactive: true,
        ..Default::default()
    };
    assert_eq!(italian_menu(promoting_inactive).await?, []);

    let labelling = MainMenuPolicy {
        untranslated: Untranslated::GroupingLabel,
        ..Default::default()
    };
    assert_eq!(italian_menu(labelling).await?, []);

    Ok(())
}

#[laravel::test]
async fn a_stored_cycle_stays_out_of_the_main_menu_and_is_not_repaired(_app: Application) -> laravel::Result<()> {
    let sound = Article::compose(page("sound")).await?;
    let first = Article::compose(page("first")).await?;
    let second = under(&first, "second").await?;
    let mut closing = Article::find_or_fail(first.id).await?;
    update!(closing {
        parent_id: Some(second.id)
    })
    .await?;

    assert_eq!(
        italian_menu(MainMenuPolicy::default()).await?,
        [linked(&sound, None, "sound")]
    );
    assert_eq!(Article::find_or_fail(first.id).await?.parent_id, Some(second.id));

    Ok(())
}

#[laravel::test]
async fn the_menu_links_each_article_to_the_address_its_page_has(app: Application) -> laravel::Result<()> {
    let item = |parent: Option<&Article>, slug: &str| ArticleInput {
        parent_id: parent.map(|parent| parent.id),
        top_menu: Some(true),
        ..page(slug)
    };
    let news = Article::compose(item(None, "news")).await?;
    Article::compose(item(Some(&news), "archive")).await?;
    let company = Article::compose(item(None, "company")).await?;
    let history = Article::compose(item(Some(&company), "history")).await?;
    Article::compose(item(Some(&history), "origins")).await?;
    Article::compose(item(None, "services")).await?;
    let covered = Article::compose(item(Some(&news), "events")).await?;
    Article::compose(item(Some(&covered), "fairs")).await?;

    let queries = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&queries);
    db::listen(move |_| {
        seen.fetch_add(1, Ordering::Relaxed);
    });
    let entries = serde_json::to_value(main_menu_with("en", MainMenuPolicy::default()).await?)?;
    let first = queries.swap(0, Ordering::Relaxed);

    let mut links: Vec<&str> = entries
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["href"].as_str())
        .collect();
    links.sort_unstable();
    assert_eq!(
        links,
        ["/en/company", "/en/company/history", "/en/news", "/en/services"]
    );

    Article::compose(item(Some(&history), "people")).await?;
    Article::compose(item(Some(&company), "offices")).await?;
    queries.store(0, Ordering::Relaxed);
    main_menu_with("en", MainMenuPolicy::default()).await?;
    assert_eq!(queries.load(Ordering::Relaxed), first);

    let listed = |parent: &Article, slug: &str| ArticleInput {
        parent_id: Some(parent.id),
        footer_menu: Some(true),
        top_menu: Some(false),
        ..page(slug)
    };
    let covered = Article::compose(listed(&news, "talks")).await?;
    Article::compose(listed(&covered, "shows")).await?;
    app.get("/en/company")
        .await
        .assert_inertia()
        .satisfies("footer.supportLinks", |entries: Vec<serde_json::Value>| {
            entries.len() == 1 && entries[0]["href"] == "/en/news/talks/shows"
        });

    Ok(())
}
