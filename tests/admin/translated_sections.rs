use crate::common::{authenticated, edit_article, ids, login_in_italian};
use app::models::{
    Article, ArticleTranslation, Category, CategoryTranslation, Domain, DomainTranslation, Example, ExampleTranslation,
    Faq, FaqTranslation, HpSlider, HpSliderTranslation, Metric, MetricTranslation, News, NewsTranslation, Project,
    ProjectTranslation, Tag, TagTranslation, Widget, WidgetTranslation,
};
use app::testing::with_active_languages;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Two records whose titles sort one way in the Primary Locale and the other way in Italian.
macro_rules! crossed_titles {
    ($record:ident, $translation:ident, $owner_key:ident) => {{
        let mut ids = Vec::new();
        for (primary, italian) in [("Zulu", "Alfa"), ("Alpha", "Zeta")] {
            let record = $record::factory().create().await?;
            match record.translation_in("en").await? {
                Some(mut text) => {
                    update!(text { title: primary }).await?;
                }
                None => {
                    create!($translation {
                        $owner_key: record.id,
                        locale: "en",
                        title: primary
                    })
                    .await?;
                }
            }
            create!($translation {
                $owner_key: record.id,
                locale: "it",
                title: italian
            })
            .await?;
            ids.push(record.id);
        }
        (ids[0], ids[1])
    }};
}

async fn assert_primary_titles(app: &Application, session: &TestResponse, section: &str, (zulu, alpha): (u64, u64)) {
    let list = app
        .get(format!("/admin-era/list/{section}?order_by[]=title&order_type[]=asc"))
        .with_cookies_from(session)
        .await;
    assert_eq!(ids(&list), [alpha, zulu], "{section}");
    list.assert_inertia().satisfies("rows", |rows: Vec<Value>| {
        let rows = json!(rows).to_string();
        rows.contains("\"Alpha\"") && rows.contains("\"Zulu\"") && !rows.contains("\"Zeta\"")
    });

    app.get(format!("/admin-era/edit/{section}/{alpha}"))
        .with_cookies_from(session)
        .await
        .assert_inertia()
        .equals("values.title", "Alpha")
        .equals("values.secondary.it.title", "Zeta");
}

#[laravel::test]
async fn every_translated_section_lists_orders_and_edits_by_primary_title(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "su").await?;

    let articles = crossed_titles!(Article, ArticleTranslation, article_id);
    assert_primary_titles(&app, &session, "articles", articles).await;
    let categories = crossed_titles!(Category, CategoryTranslation, category_id);
    assert_primary_titles(&app, &session, "categories", categories).await;
    let domains = crossed_titles!(Domain, DomainTranslation, domain_id);
    assert_primary_titles(&app, &session, "domains", domains).await;
    let examples = crossed_titles!(Example, ExampleTranslation, example_id);
    assert_primary_titles(&app, &session, "examples", examples).await;
    let faqs = crossed_titles!(Faq, FaqTranslation, faq_id);
    assert_primary_titles(&app, &session, "faqs", faqs).await;
    let slides = crossed_titles!(HpSlider, HpSliderTranslation, hp_slider_id);
    assert_primary_titles(&app, &session, "hpsliders", slides).await;
    let metrics = crossed_titles!(Metric, MetricTranslation, metric_id);
    assert_primary_titles(&app, &session, "metrics", metrics).await;
    let news = crossed_titles!(News, NewsTranslation, news_id);
    assert_primary_titles(&app, &session, "news", news).await;
    let projects = crossed_titles!(Project, ProjectTranslation, project_id);
    assert_primary_titles(&app, &session, "projects", projects).await;
    let tags = crossed_titles!(Tag, TagTranslation, tag_id);
    assert_primary_titles(&app, &session, "tags", tags).await;
    let widgets = crossed_titles!(Widget, WidgetTranslation, widget_id);
    assert_primary_titles(&app, &session, "widgets", widgets).await;

    Ok(())
}

#[laravel::test]
async fn the_article_list_names_the_parent_in_the_primary_locale(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "su").await?;
    let (parent, child) = crossed_titles!(Article, ArticleTranslation, article_id);
    let mut article = Article::find_or_fail(child).await?;
    update!(article {
        parent_id: Some(parent)
    })
    .await?;

    let list = app
        .get(format!("/admin-era/list/articles?parent_id={parent}"))
        .with_cookies_from(&session)
        .await;

    assert_eq!(ids(&list), [child]);
    list.assert_inertia().satisfies("rows", |rows: Vec<Value>| {
        let rows = json!(rows).to_string();
        rows.contains("\"Zulu\"") && !rows.contains("\"Alfa\"")
    });
    Ok(())
}

fn three_website_locales() -> Application {
    with_active_languages(app::testing::configure(), &["en", "it", "fr"]).create()
}

#[laravel::test(app = three_website_locales)]
async fn clearing_one_secondary_locale_keeps_the_others(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "su").await?;
    let mut input = json!({
        "title": "Welcome", "sort": 1, "is_active": true,
        "secondary": { "it": { "title": "Benvenuto" }, "fr": { "title": "Bienvenue" } },
    });
    authenticated(app.post("/admin-era/create/articles").json(input.clone()), &session)
        .await
        .assert_redirect();
    let article = Article::query().sole().await?;
    let edit = edit_article(article.id);

    app.get(&edit)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("locales", json!(["en", "fr", "it"]))
        .equals("values.secondary.it.slug", "benvenuto")
        .equals("values.secondary.fr.slug", "bienvenue");

    input["secondary"]["fr"] = json!({ "title": "", "slug": "" });
    authenticated(app.put(&edit).json(input), &session)
        .await
        .assert_redirect();
    assert!(article.translation_in("it").await?.is_some());
    assert!(article.translation_in("fr").await?.is_none());
    Ok(())
}

#[laravel::test]
async fn saving_leaves_the_text_of_a_language_not_a_website_locale_untouched(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "su").await?;
    let mut input = json!({
        "title": "Welcome", "sort": 1, "is_active": true,
        "secondary": { "it": { "title": "Benvenuto" } },
    });
    authenticated(app.post("/admin-era/create/articles").json(input.clone()), &session)
        .await
        .assert_redirect();
    let article = Article::query().sole().await?;
    create!(ArticleTranslation {
        article_id: article.id,
        locale: "de",
        title: "Willkommen"
    })
    .await?;

    input["title"] = json!("Welcome again");
    authenticated(app.put(edit_article(article.id)).json(input), &session)
        .await
        .assert_redirect();

    let kept = article
        .translation_in("de")
        .await?
        .expect("the unconfigured language kept its text");
    assert_eq!(kept.title, "Willkommen");
    Ok(())
}
