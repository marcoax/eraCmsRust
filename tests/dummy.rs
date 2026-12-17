//! The Dummy profile as an evaluator meets it: on the website, in the admin forms and through the installer.

use std::collections::HashSet;

use app::config::media::{ADMIN, MEDIUM};
use app::models::{AdminUser, Article, ArticleTranslation, Example, ExampleTranslation, Media, Role};
use app::seeders;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestCommand, TestResponse};

const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Lovelace!2026";

fn italian_only() -> Application {
    app::testing::configure()
        .with_envs([("WEBSITE_LOCALES", "it"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

fn local() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "local"),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("BCRYPT_ROUNDS", "4"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("ERACMS_PASSWORD_MIN_LENGTH", "10"),
            ("WEBSITE_LOCALES", "en,it"),
            ("WEBSITE_PRIMARY_LOCALE", "en"),
        ])
        .create()
}

fn install(app: &Application, command: &str, profile: &'static str) -> TestCommand {
    app.command(command)
        .expects_choice("Which profile do you want to install?", profile)
        .expects_question("First name", "Ada")
        .expects_question("Last name", "Lovelace")
        .expects_question("Email", "ada@example.org")
        .expects_password("Password", PASSWORD)
        .expects_password("Confirm password", PASSWORD)
}

async fn log_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().su() { email: "ada@example.org", password: PASSWORD }).await?;
    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.org"), ("password", PASSWORD)])
        .await)
}

async fn assert_every_page_opens(app: &Application) -> laravel::Result<()> {
    for text in ArticleTranslation::query().get().await? {
        let address = text.page_path().expect("a sample page has an address");
        let home = text.slug.as_deref() == Some("home");
        app.get(&address)
            .await
            .assert_ok()
            .assert_dont_see_html("noindex")
            .assert_inertia()
            .component(if home { "Home" } else { "Article" })
            .equals("article.title", &text.title)
            .has("article.description");
    }
    Ok(())
}

#[laravel::test(app = local)]
async fn the_installer_offers_dummy_and_keeps_one_home(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;

    install(&app, "eracms:install", "Dummy").await.assert_successful();

    let roles = Role::query().order_by(Role::level.desc()).get().await?;
    assert_eq!(
        roles.iter().map(|role| role.name.as_str()).collect::<Vec<_>>(),
        ["su", "admin", "user", "Guest"]
    );
    let admin = AdminUser::with_roles().sole().await?;
    assert_eq!(admin.email, "ada@example.org");
    assert_eq!(admin.roles.len(), 1);
    assert!(admin.is_su());
    app.assert_database_empty("users").await;
    let home = ArticleTranslation::query()
        .filter(ArticleTranslation::slug.eq("home") & ArticleTranslation::locale.eq("en"))
        .with(ArticleTranslation::article)
        .sole()
        .await?;
    assert!(home.article.is_active);
    assert_eq!(home.title, "Welcome to eraCms");
    assert_every_page_opens(&app).await
}

#[laravel::test]
async fn force_switches_between_the_profiles(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;

    install(&app, "eracms:install --force", "Dummy")
        .await
        .assert_successful();
    assert!(Article::query().count().await? > 1);
    app.command("eracms:install").await.assert_failed();
    assert!(Example::query().exists().await?);
    install(&app, "eracms:install --force", "Skeleton")
        .await
        .assert_successful();

    assert!(!Article::query().sole().await?.is_active);
    for table in ["examples", "media"] {
        app.assert_database_empty(table).await;
    }
    assert_eq!(AdminUser::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_sample_content_is_connected_on_the_website_and_in_the_admin(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;
    let login = log_in(&app).await?;

    assert_every_page_opens(&app).await?;
    app.get("/it/per-iniziare")
        .await
        .assert_inertia()
        .equals("parent.title", "Il progetto");

    let articles = Article::query().get().await?;
    assert_eq!(ArticleTranslation::query().count().await?, 2 * articles.len() as u64);
    for article in &articles {
        app.get(format!("/admin-era/edit/articles/{}", article.id))
            .with_cookies_from(&login)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Admin/Edit");
    }

    let example = Example::query().sole().await?;
    assert_eq!(ExampleTranslation::query().count().await?, 2);
    let related: HashSet<u64> = example
        .articles()
        .get()
        .await?
        .iter()
        .map(|article| article.id)
        .collect();
    assert_eq!(related.len(), 4);
    assert!(example.article_id.is_some_and(|id| related.contains(&id)));
    let (main, second) = (example.article_id, example.article_2_id);
    app.get(format!("/admin-era/edit/examples/{}", example.id))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("values.article_id", main)
        .equals("values.article_2_id", second)
        .satisfies("values.example_articles", move |ids: Vec<u64>| {
            ids.into_iter().collect::<HashSet<_>>() == related
        });
    Ok(())
}

#[laravel::test(app = italian_only)]
async fn a_single_website_locale_gets_no_text_in_the_other(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;

    let locales: HashSet<String> = ArticleTranslation::query()
        .pluck(ArticleTranslation::locale)
        .await?
        .into_iter()
        .chain(ExampleTranslation::query().pluck(ExampleTranslation::locale).await?)
        .collect();
    assert_eq!(locales, HashSet::from(["it".to_owned()]));
    assert_every_page_opens(&app).await
}

fn media_path(url: &str) -> String {
    url[url.find("/media/").expect("a media address")..].to_owned()
}

#[laravel::test]
async fn sample_media_are_served_and_owned_by_one_content_each(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;
    let login = log_in(&app).await?;

    let mut owners = Vec::new();
    for article in Article::query().get().await? {
        owners.extend([article.image_media_id, article.doc_media_id].into_iter().flatten());
    }
    let example = Example::query().sole().await?;
    owners.extend([example.image_media_id, example.doc_media_id].into_iter().flatten());
    let media = Media::query().get().await?;
    assert_eq!(owners.len(), 4);
    assert_eq!(
        owners.iter().copied().collect::<HashSet<_>>(),
        media.iter().map(|media| media.id).collect()
    );
    assert_eq!(media.len(), 4);

    for media in &media {
        let served = app.get(media_path(&media.url().await?)).await;
        served.assert_ok();
        assert_eq!(served.bytes().len() as u64, media.size);
    }

    let with_image = Article::query()
        .filter(Article::image_media_id.is_not_null())
        .sole()
        .await?;
    // Opening the form makes the variants it shows.
    app.get(format!("/admin-era/edit/articles/{}", with_image.id))
        .with_cookies_from(&login)
        .await
        .assert_ok();
    let image = Media::find_or_fail(with_image.image_media_id.unwrap()).await?;
    for preset in [ADMIN, MEDIUM] {
        let served = app.get(format!("/media/{}", image.variant_path(preset))).await;
        served.assert_ok();
        assert!(image::load_from_memory(served.bytes()).is_ok(), "{}", preset.name);
    }
    Ok(())
}

#[laravel::test]
async fn run_by_name_the_dummy_seeder_never_overwrites_an_edited_site(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    seeders::skeleton().await?;
    let mut home = ArticleTranslation::query()
        .filter(ArticleTranslation::locale.eq("en"))
        .sole()
        .await?;
    update!(home { title: "Our site" }).await?;

    assert!(seeders::dummy().await.is_err());

    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(ArticleTranslation::find_or_fail(home.id).await?.title, "Our site");
    Ok(())
}
