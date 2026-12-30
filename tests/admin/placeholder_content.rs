use std::collections::HashSet;

use app::models::{AdminUser, Article, ArticleInput, ArticleTranslation, sent};
use app::testing::with_active_languages;
use laravel::db;
use laravel::model::create;
use laravel::testing::{TestResponse, prelude::*};

const LIST: &str = "/admin-era/list/articles";
const STORE: &str = "/admin-era/list/articles/placeholder-content";
const PASSWORD: &str = "Str0ng!Passw0rd";

fn enabled() -> Application {
    app::testing::configure()
        .with_env("ERACMS_PLACEHOLDER_CONTENT", "true")
        .create()
}

async fn login(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().role(role) { email: "ada@example.com", password: PASSWORD }).await?;
    Ok(app
        .post("/admin-era/login")
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await)
}

async fn offered(app: &Application, login: &TestResponse, list: &str) -> bool {
    let page = app.get(list).with_cookies_from(login).await.assert_inertia();
    page.prop("actions")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .any(|action| action["key"] == "placeholderContent")
}

async fn submit(app: &Application, login: &TestResponse, url: &str, size: &str) -> TestResponse {
    app.post(url)
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .header("Accept", "application/json")
        .form([("size", size)])
        .await
}

async fn assert_empty(app: &Application) {
    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;
}

#[laravel::test]
async fn dummy_item_defaults_to_off_even_for_su(app: Application) -> laravel::Result<()> {
    let login = login(&app, "su").await?;
    assert!(!offered(&app, &login, LIST).await);
    submit(&app, &login, STORE, "medium").await.assert_forbidden();
    assert_empty(&app).await;
    Ok(())
}

#[laravel::test(app = enabled)]
async fn guests_and_regular_page_editors_cannot_generate_items(app: Application) -> laravel::Result<()> {
    app.post(STORE)
        .header("Accept", "application/json")
        .form([("size", "small")])
        .await
        .assert_status(401);
    let login = login(&app, "user").await?;
    assert!(!offered(&app, &login, LIST).await);
    submit(&app, &login, STORE, "small").await.assert_forbidden();
    assert_empty(&app).await;
    Ok(())
}

#[laravel::test(app = enabled)]
async fn examples_and_unknown_sizes_are_rejected_before_writing(app: Application) -> laravel::Result<()> {
    let login = login(&app, "su").await?;
    assert!(!offered(&app, &login, "/admin-era/list/examples").await);
    submit(&app, &login, "/admin-era/list/examples/placeholder-content", "small")
        .await
        .assert_status(405);
    submit(&app, &login, STORE, "huge").await.assert_unprocessable();
    app.assert_database_empty("examples").await;
    assert_empty(&app).await;
    Ok(())
}

#[laravel::test(app = enabled)]
async fn each_request_saves_one_unpublished_article_in_both_languages(app: Application) -> laravel::Result<()> {
    let login = login(&app, "admin").await?;
    assert!(offered(&app, &login, LIST).await);
    let mut titles = HashSet::new();
    let mut slugs = HashSet::new();
    for (size, words) in [("small", 25), ("medium", 80), ("large", 200)] {
        let response = submit(&app, &login, STORE, size).await;
        response.assert_ok();
        let id = response.json().as_u64().unwrap();
        let article = Article::find_or_fail(id).await?;
        assert!(!article.is_active);
        assert!(article.parent_id.is_none() && article.template_id.is_none());
        assert!(article.image_media_id.is_none() && article.doc_media_id.is_none());
        for locale in ["en", "it"] {
            let text = ArticleTranslation::query()
                .filter(ArticleTranslation::article_id.eq(id) & ArticleTranslation::locale.eq(locale))
                .first_or_fail()
                .await?;
            for field in [&text.title, text.subtitle.as_ref().unwrap()] {
                assert!(field.starts_with("Lorem ipsum ") && field.chars().count() <= 80);
            }
            for (field, count) in [(text.description.unwrap(), words), (text.r#abstract.unwrap(), 25)] {
                let paragraphs: Vec<_> = field.strip_prefix("<p>").unwrap().split("</p><p>").collect();
                assert!(paragraphs[0].starts_with("Lorem ipsum ") && field.ends_with(".</p>"));
                assert!(
                    paragraphs
                        .iter()
                        .all(|paragraph| paragraph.trim_end_matches("</p>").ends_with('.'))
                );
                assert_eq!(
                    paragraphs
                        .iter()
                        .map(|paragraph| paragraph.split_whitespace().count())
                        .sum::<usize>(),
                    count
                );
            }
            assert!(titles.insert((locale, text.title)));
            assert!(slugs.insert((locale, text.slug.unwrap())));
        }
    }
    assert_ne!(
        titles
            .iter()
            .filter(|(locale, _)| *locale == "en")
            .map(|(_, title)| title)
            .collect::<HashSet<_>>(),
        titles
            .iter()
            .filter(|(locale, _)| *locale == "it")
            .map(|(_, title)| title)
            .collect::<HashSet<_>>(),
    );
    app.assert_database_count("articles", 3).await;
    app.assert_database_count("article_translations", 6).await;
    Ok(())
}

fn fallback_pool() -> Application {
    app::testing::configure()
        .with_envs([
            ("ERACMS_PLACEHOLDER_CONTENT", "true"),
            ("ERACMS_PLACEHOLDER_DIRECTORY", "tests/fixtures/placeholder-content"),
            ("APP_LOCALE", "it"),
            ("APP_FALLBACK_LOCALE", "en"),
            ("WEBSITE_PRIMARY_LOCALE", "it"),
        ])
        .create()
}

#[laravel::test(app = fallback_pool)]
async fn missing_italian_pool_uses_fallback_and_slug_suffixes_are_local(app: Application) -> laravel::Result<()> {
    let login = login(&app, "su").await?;
    Article::compose(ArticleInput {
        title: Some("Existing".into()),
        slug: sent("lorem-ipsum-harbour"),
        ..Default::default()
    })
    .await?;
    for _ in 0..3 {
        submit(&app, &login, STORE, "small").await.assert_ok();
    }
    for (locale, slug) in [("it", "lorem-ipsum-harbour-2"), ("en", "lorem-ipsum-harbour")] {
        let texts = ArticleTranslation::query()
            .filter(ArticleTranslation::locale.eq(locale))
            .filter(ArticleTranslation::title.contains("Lorem ipsum"))
            .order_by(ArticleTranslation::article_id)
            .get()
            .await?;
        assert_eq!(texts[0].slug.as_deref(), Some(slug));
        assert!(texts[1].title.chars().count() <= 80 && texts[1].title.ends_with(" città"));
        assert_eq!(texts[2].title, "Lorem ipsum Harbour 2");
    }
    Ok(())
}

fn missing_pools() -> Application {
    app::testing::configure()
        .with_envs([
            ("ERACMS_PLACEHOLDER_CONTENT", "true"),
            ("ERACMS_PLACEHOLDER_DIRECTORY", "tests/fixtures/absent"),
        ])
        .create()
}

#[laravel::test(app = missing_pools)]
async fn no_usable_pool_reports_the_error_and_saves_nothing(app: Application) -> laravel::Result<()> {
    let login = login(&app, "admin").await?;
    submit(&app, &login, STORE, "small")
        .await
        .assert_unprocessable()
        .assert_json_path("errors.pool.0", "placeholderContent.noPool");
    assert_empty(&app).await;
    Ok(())
}

#[laravel::test(app = enabled)]
async fn failed_secondary_insert_rolls_back_only_the_current_item(app: Application) -> laravel::Result<()> {
    let login = login(&app, "su").await?;
    assert!(offered(&app, &login, LIST).await);
    let first = submit(&app, &login, STORE, "medium").await;
    first.assert_ok();
    db::query!("CREATE UNIQUE INDEX one_italian_text ON article_translations(locale) WHERE locale = 'it'")
        .statement()
        .await?;
    submit(&app, &login, STORE, "medium").await.assert_unprocessable();
    app.assert_database_count("articles", 1).await;
    app.assert_database_count("article_translations", 2).await;
    assert_eq!(
        ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(first.json().as_u64().unwrap()))
            .count()
            .await?,
        2
    );
    Ok(())
}

fn only_italian() -> Application {
    app::testing::configure()
        .with_envs([
            ("ERACMS_PLACEHOLDER_CONTENT", "true"),
            ("ERACMS_PLACEHOLDER_DIRECTORY", "tests/fixtures/placeholder-content"),
            ("ERACMS_LANG_ENABLED", "false"),
            ("WEBSITE_PRIMARY_LOCALE", "it"),
            ("APP_LOCALE", "en"),
            ("APP_FALLBACK_LOCALE", "it"),
        ])
        .create()
}

#[laravel::test(app = only_italian)]
async fn application_pool_supplies_the_only_configured_locale(app: Application) -> laravel::Result<()> {
    let login = login(&app, "admin").await?;
    submit(&app, &login, STORE, "medium").await.assert_ok();
    app.assert_database_count("article_translations", 1).await;
    let text = ArticleTranslation::query().first_or_fail().await?;
    assert_eq!(text.locale, "it");
    assert_eq!(text.title, "Lorem ipsum Harbour");
    Ok(())
}

fn three_website_locales() -> Application {
    with_active_languages(app::testing::configure(), &["en", "it", "fr"])
        .with_env("ERACMS_PLACEHOLDER_CONTENT", "true")
        .create()
}

#[laravel::test(app = three_website_locales)]
async fn placeholder_content_fills_every_website_locale(app: Application) -> laravel::Result<()> {
    let login = login(&app, "su").await?;
    submit(&app, &login, STORE, "small").await.assert_ok();
    app.assert_database_count("articles", 1).await;
    app.assert_database_count("article_translations", 3).await;
    let fr = ArticleTranslation::query()
        .filter(ArticleTranslation::locale.eq("fr"))
        .first_or_fail()
        .await?;
    assert_eq!(fr.locale, "fr");
    assert!(fr.title.starts_with("Lorem ipsum"), "{}", fr.title);
    Ok(())
}
