//! The Dummy profile as an evaluator meets it: on the website, in the admin forms and through the installer.

use std::collections::HashSet;

use crate::common::{environment_of, installable, primary_italian};
use app::config::media::{ADMIN, MEDIUM};
use app::models::{
    AdminUser, AdminUserBuilder, Article, ArticleTranslation, Category, CategoryTranslation, Domain, Example,
    ExampleTranslation, Faq, FaqTranslation, HasTranslations, HpSlider, HpSliderTranslation, Media, Metric,
    MetricTranslation, News, NewsTranslation, Product, Project, ProjectTranslation, Role, Setting, Social, Tag,
    TagTranslation, Widget, WidgetTranslation,
};
use app::seeders;
use app::testing::with_active_languages;
use laravel::db::{self, AssertSqlSafe};
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestCommand, TestResponse};
use serde_json::Value;

const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Lovelace!2026";

fn italian_only() -> Application {
    app::testing::configure()
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

/// A language without sample texts of its own, as the Primary Locale.
fn interlingua_first() -> Application {
    with_active_languages(app::testing::configure(), &["en", "ia", "it"])
        .with_env("WEBSITE_PRIMARY_LOCALE", "ia")
        .create()
}

fn interlingua_only() -> Application {
    with_active_languages(app::testing::configure(), &["en", "ia", "it"])
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "ia")])
        .create()
}

fn english_only() -> Application {
    app::testing::configure()
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "en")])
        .create()
}

fn local() -> Application {
    let environment = environment_of("local");
    installable(
        app::testing::on_empty_database_for_pages("local"),
        &[(".env", &environment)],
        &[],
    )
    .create()
}

fn local_in_interlingua() -> Application {
    let environment = environment_of("local");
    let builder = with_active_languages(app::testing::on_empty_database_for_pages("local"), &["en", "ia", "it"])
        .with_env("WEBSITE_PRIMARY_LOCALE", "ia");
    installable(builder, &[(".env", &environment)], &[]).create()
}

fn install(app: &Application, command: &str, profile: &'static str) -> TestCommand {
    app.command(command)
        .expects_choice("Which profile do you want to install?", profile)
        .expects_confirmation("Turn on the newsletter subscription?", true)
        .expects_confirmation("Turn on the contact form?", true)
        .expects_question("Admin Path", "admin-era")
        .expects_question("Server port", "")
        .expects_question("Application name", "")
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
        let address = text.page_path().await?.expect("a sample page has an address");
        app.get(&address)
            .await
            .assert_ok()
            .assert_dont_see_html("noindex")
            .assert_inertia()
            .component(match text.slug.as_deref() {
                Some("home") => "Home",
                Some("contacts" | "contatti") => "Contacts",
                Some("news") => "News/Index",
                _ => "Article",
            })
            .equals(
                match text.slug.as_deref() {
                    Some("contacts" | "contatti" | "news") => "title",
                    _ => "article.title",
                },
                &text.title,
            );
    }
    Ok(())
}

#[laravel::test(app = local)]
async fn the_installer_offers_dummy_and_keeps_one_home(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;

    install(&app, "eracms:install", "Dummy").await.assert_successful();

    assert_eq!(Setting::filled("LAT").await?.as_deref(), Some("45.612310"));
    assert_eq!(Setting::filled("LNG").await?.as_deref(), Some("9.694187"));

    let roles = Role::query().order_by(Role::level.desc()).get().await?;
    assert_eq!(
        roles.iter().map(|role| role.name.as_str()).collect::<Vec<_>>(),
        ["su", "admin", "user", "Guest"]
    );
    let admin = AdminUser::query().with_roles().sole().await?;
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
    assert_eq!(home.title, "Welcome to eraCmsRust");
    assert_every_page_opens(&app).await
}

fn reinstallable() -> Application {
    let environment = environment_of("testing");
    installable(app::testing::configure(), &[(".env", &environment)], &[]).create()
}

#[laravel::test(app = reinstallable)]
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
    for table in [
        "examples",
        "media",
        "socials",
        "metrics",
        "tags",
        "widgets",
        "widget_translations",
        "faqs",
        "faq_translations",
        "hp_sliders",
        "hp_slider_translations",
        "categories",
        "category_translations",
        "projects",
        "project_translations",
        "project_tag",
        "products",
        "product_translations",
        "news",
        "news_translations",
        "news_tag",
    ] {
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
    app.get("/it/azienda/per-iniziare")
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

    let getting_started = ArticleTranslation::query()
        .filter(ArticleTranslation::slug.eq("getting-started"))
        .sole()
        .await?;
    let example = Example::query().sole().await?;
    assert_eq!(example.article_2_id, Some(getting_started.article_id));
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
    let (image, document) = (example.image_media_id, example.doc_media_id);
    assert!(image.is_some() && document.is_some());
    app.get(format!("/admin-era/edit/examples/{}", example.id))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("values.article_id", main)
        .equals("values.article_2_id", second)
        .equals("values.image_media_id", image)
        .equals("values.doc_media_id", document)
        .satisfies("values.example_articles", move |ids: Vec<u64>| {
            ids.into_iter().collect::<HashSet<_>>() == related
        });

    let socials = Social::query().order_by(Social::sort).get().await?;
    assert_eq!(
        socials
            .iter()
            .map(|social| (social.icon.as_deref(), social.is_active))
            .collect::<Vec<_>>(),
        [
            (Some("facebook"), false),
            (Some("twitter"), false),
            (Some("github"), true),
            (Some("github-alt"), true)
        ]
    );
    app.get("/admin-era/list/socials")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .has_count("rows", 4);

    let metrics = Metric::query().order_by(Metric::sort).get().await?;
    assert_eq!(
        metrics
            .iter()
            .map(|metric| (metric.value, metric.unit.as_deref()))
            .collect::<Vec<_>>(),
        [(100, Some("+")), (0, Some(".5")), (1, Some(".99"))]
    );
    app.get("/admin-era/list/metrics")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .has_count("rows", 3)
        .equals("rows.0.cells.1.value", "websites built with eraCmsRust");
    let italian = MetricTranslation::query()
        .filter(MetricTranslation::locale.eq("it") & MetricTranslation::metric_id.eq(metrics[0].id))
        .sole()
        .await?;
    assert_eq!(italian.title, "siti realizzati con eraCmsRust");

    let tags = Tag::query().with(Tag::translations).order_by(Tag::id).get().await?;
    let title = |tag: &Tag, locale: &str| {
        tag.translations
            .iter()
            .find(|text| text.locale == locale)
            .map(|text| text.title.clone())
            .unwrap_or_default()
    };
    assert_eq!(
        tags.iter()
            .map(|tag| (tag.slug.clone().unwrap_or_default(), title(tag, "en"), title(tag, "it")))
            .collect::<Vec<_>>(),
        [
            ("tag", "Tag", "Tag"),
            ("php", "PHP", "Php"),
            ("artisan", "Artisan", "Artisan"),
            ("e-commerce", "E-commerce", "E-commerce"),
            ("eracms", "eraCmsRust", "eraCmsRust"),
        ]
        .map(|(slug, en, it)| (slug.to_owned(), en.to_owned(), it.to_owned()))
    );

    let widgets = Widget::query()
        .with(Widget::translations)
        .order_by(Widget::sort)
        .get()
        .await?;
    assert_eq!(
        widgets
            .iter()
            .map(|widget| (
                widget.code.as_deref(),
                widget.is_active,
                widget.is_one_time,
                widget.sort
            ))
            .collect::<Vec<_>>(),
        [(Some("modal-promo"), true, true, Some(10))]
    );
    let promo = &widgets[0];
    assert_eq!(
        promo.date_start.map(|date| date.to_string()),
        Some("2026-08-14".to_owned())
    );
    assert_eq!(
        promo.date_end.map(|date| date.to_string()),
        Some("2026-08-14".to_owned())
    );
    let title = |widget: &Widget, locale: &str| {
        widget
            .translations
            .iter()
            .find(|text| text.locale == locale)
            .map(|text| text.title.clone())
            .unwrap_or_default()
    };
    assert_eq!(title(promo, "en"), "Welcome to the eraCmsRust demo");
    assert_eq!(title(promo, "it"), "Benvenuto nella demo di eraCmsRust");
    assert_eq!(WidgetTranslation::query().count().await?, 2);
    app.get("/admin-era/list/widgets")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .has_count("rows", 1)
        .equals("rows.0.label", "Welcome to the eraCmsRust demo");

    let faqs = Faq::query().with(Faq::translations).order_by(Faq::sort).get().await?;
    assert_eq!(
        faqs.iter().map(|faq| (faq.is_active, faq.sort)).collect::<Vec<_>>(),
        [(true, Some(10)), (true, Some(20))]
    );
    let title = |faq: &Faq, locale: &str| {
        faq.translations
            .iter()
            .find(|text| text.locale == locale)
            .map(|text| text.title.clone())
            .unwrap_or_default()
    };
    assert_eq!(title(&faqs[0], "en"), "What is eraCmsRust used for?");
    assert_eq!(title(&faqs[0], "it"), "A cosa serve eraCmsRust?");
    assert_eq!(title(&faqs[1], "en"), "What do I need to install eraCmsRust?");
    assert_eq!(
        title(&faqs[1], "it"),
        "Quali sono i requisiti per installare eraCmsRust?"
    );
    assert_eq!(FaqTranslation::query().count().await?, 4);

    let slides = HpSlider::query()
        .with(HpSlider::translations)
        .order_by(HpSlider::sort)
        .get()
        .await?;
    let expected = [
        (
            10,
            (
                "eraCmsRust, the open-source CMS for Laravel for Rust",
                "About eraCmsRust",
                "company",
            ),
            (
                "eraCmsRust, il CMS open source per Laravel for Rust",
                "Il progetto",
                "azienda",
            ),
        ),
        (
            20,
            ("Up and running in minutes", "Installation Guide", "installation-guide"),
            (
                "Pronto in pochi minuti",
                "Guida all’installazione",
                "guida-installazione",
            ),
        ),
        (
            30,
            ("News in every language", "Read the news", "news"),
            ("News in ogni lingua", "Leggi le news", "news"),
        ),
    ];
    assert_eq!(slides.len(), expected.len());
    for (slide, (sort, en, it)) in slides.iter().zip(expected) {
        assert_eq!((slide.is_active, slide.sort), (true, Some(sort)));
        assert!(slide.image_media_id.is_some());
        assert_eq!(slide.translations.len(), 2);
        for (locale, (title, button, slug)) in [("en", en), ("it", it)] {
            let text = slide
                .translations
                .iter()
                .find(|text| text.locale == locale)
                .expect("a text in each Website Locale");
            assert_eq!((text.title.as_str(), text.btn_title.as_deref()), (title, Some(button)));
            let page: u64 = text.link.as_deref().expect("a link").parse().expect("a page id");
            let linked = ArticleTranslation::query()
                .filter(ArticleTranslation::article_id.eq(page))
                .filter(ArticleTranslation::locale.eq(locale))
                .sole()
                .await?;
            assert_eq!(linked.slug.as_deref(), Some(slug));
        }
    }

    let news = News::query()
        .with((News::translations, News::tags))
        .order_by(News::published_at)
        .get()
        .await?;
    assert_eq!(
        news.iter()
            .map(|news| {
                let text = |locale: &str| {
                    news.translations
                        .iter()
                        .find(|text| text.locale == locale)
                        .map(|text| text.title.clone())
                        .unwrap_or_default()
                };
                let mut tags: Vec<_> = news.tags.iter().filter_map(|tag| tag.slug.clone()).collect();
                tags.sort();
                assert!(news.image_media_id.is_some() && news.video.is_none());
                (
                    news.published_at.map(|date| date.to_string()).unwrap_or_default(),
                    text("en"),
                    text("it"),
                    tags.join(" "),
                )
            })
            .collect::<Vec<_>>(),
        [
            (
                "2026-11-10",
                "How the eraCmsRust homepage is built",
                "Come è costruita la Home di eraCmsRust",
                "",
            ),
            (
                "2026-11-20",
                "One page, two languages",
                "Una pagina in italiano e inglese",
                "artisan php",
            ),
            (
                "2026-12-01",
                "The media library: images and documents",
                "La libreria media: immagini e documenti",
                "artisan php tag",
            ),
        ]
        .map(|(date, en, it, tags)| (date.to_owned(), en.to_owned(), it.to_owned(), tags.to_owned()))
    );
    assert_sample_projects().await?;
    assert_sample_products().await
}

async fn assert_sample_categories() -> laravel::Result<()> {
    assert_eq!(CategoryTranslation::query().count().await?, 10);
    let categories = Category::query()
        .with(Category::translations)
        .order_by(Category::sort)
        .get()
        .await?;
    let shown: Vec<_> = categories
        .iter()
        .map(|category| {
            let text = |locale: &str| category.translations.iter().find(|text| text.locale == locale).unwrap();
            assert_eq!(category.parent_id, None);
            assert_eq!(category.image_media_id.is_some(), category.is_active);
            assert_eq!(text("en").description.is_some(), category.is_active);
            assert_eq!(text("it").description.is_some(), category.is_active);
            (
                category.sort.unwrap(),
                category.is_active,
                text("en").slug.as_deref().unwrap(),
                text("it").slug.as_deref().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (10, true, "website-kits", "kit-siti"),
            (20, true, "portfolio-kits", "kit-portfolio"),
            (30, true, "catalogue-kits", "kit-catalogo"),
            (40, false, "course", "corso"),
            (50, false, "update", "aggiornamento"),
        ]
    );
    Ok(())
}

async fn assert_sample_products() -> laravel::Result<()> {
    let products = Product::query()
        .with((Product::translations, Product::category.with(Category::translation)))
        .order_by(Product::sort)
        .get()
        .await?;
    let shown: Vec<_> = products
        .iter()
        .map(|product| {
            assert!(product.is_active && product.image_media_id.is_some());
            for (locale, subtitle) in [("en", "Demo product"), ("it", "Prodotto dimostrativo")] {
                let text = product.translations.iter().find(|text| text.locale == locale).unwrap();
                let summary = text.seo_description.as_deref().unwrap();
                assert_eq!(text.subtitle.as_deref(), Some(subtitle));
                assert_eq!(text.seo_title.as_deref(), Some(text.title.as_str()));
                assert_eq!(text.description.as_deref(), Some(format!("<p>{summary}</p>").as_str()));
                assert!(
                    text.permalink
                        .as_deref()
                        .unwrap()
                        .ends_with(text.slug.as_deref().unwrap())
                );
            }
            json!([
                product.code,
                product.category.as_ref().map(HasTranslations::primary_title),
                product.price,
                product.full_price,
                product.quantity,
                product.quantity_step,
                product.min_quantity,
                product.max_quantity,
                product.on_sale
            ])
        })
        .collect();
    assert_eq!(
        shown,
        [
            json!(["PRDC", "Catalogue kits", "30.00", null, 1, 2, 2, 100, true]),
            json!(["PRDA", "Website kits", "10.00", "15.00", 1, 1, 1, null, true]),
            json!(["PRDB", "Portfolio kits", "20.00", null, 2, 1, 1, 100, false]),
        ]
    );
    Ok(())
}

async fn assert_sample_projects() -> laravel::Result<()> {
    assert_sample_categories().await?;
    let projects = Project::query()
        .with((
            Project::translations,
            Project::tags,
            Project::category.with(Category::translation),
        ))
        .order_by(Project::sort)
        .get()
        .await?;
    let shown: Vec<_> = projects
        .iter()
        .map(|project| {
            let text = |locale: &str| project.translations.iter().find(|text| text.locale == locale).unwrap();
            let mut tags: Vec<_> = project.tags.iter().filter_map(|tag| tag.slug.as_deref()).collect();
            tags.sort();
            assert!(project.is_active);
            assert_eq!(text("en").subtitle.as_deref(), Some("Fictional project"));
            assert_eq!(text("it").subtitle.as_deref(), Some("Progetto immaginario"));
            for locale in ["en", "it"] {
                let (permalink, slug) = (text(locale).permalink.as_deref(), text(locale).slug.as_deref());
                assert!(permalink.unwrap().ends_with(&format!("/{}", slug.unwrap())));
            }
            assert!(project.video.is_none());
            (
                project.sort.unwrap(),
                project.category.as_ref().map_or("", HasTranslations::primary_title),
                text("en").title.as_str(),
                text("it").title.as_str(),
                tags.join(" "),
                project.image_media_id.is_some(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (
                10,
                "Website kits",
                "Fruit farm website",
                "Sito di un’azienda agricola",
                "artisan e-commerce php tag",
                true
            ),
            (
                20,
                "",
                "Cheese shop catalogue",
                "Catalogo di un caseificio",
                "php tag",
                true
            ),
            (
                30,
                "",
                "Mountain hut portfolio",
                "Portfolio di un rifugio",
                "e-commerce",
                true
            ),
            (
                40,
                "",
                "Local news site",
                "Sito di notizie locali",
                "e-commerce php",
                false
            ),
            (
                50,
                "Portfolio kits",
                "Delicatessen website",
                "Sito di una gastronomia",
                "e-commerce php",
                true
            ),
        ]
        .map(|(sort, category, en, it, tags, image)| (sort, category, en, it, tags.to_owned(), image))
    );
    Ok(())
}

type Links = &'static [(&'static str, &'static str)];

const ENGLISH_MENU: Links = &[
    ("Home", "/en/"),
    ("About eraCmsRust", "/en/company"),
    ("Getting started", "/en/company/getting-started"),
    ("Page with an image", "/en/company/page-with-image"),
    ("Page with a document", "/en/company/page-with-document"),
    ("News", "/en/news"),
    ("Contacts", "/en/contacts"),
    ("Installation Guide", INSTALLATION_GUIDE_URL),
];
const ITALIAN_MENU: Links = &[
    ("Home", "/it/"),
    ("Il progetto", "/it/azienda"),
    ("Per iniziare", "/it/azienda/per-iniziare"),
    ("Pagina con immagine", "/it/azienda/pagina-con-immagine"),
    ("Pagina con documento", "/it/azienda/pagina-con-documento"),
    ("News", "/it/news"),
    ("Contatti", "/it/contatti"),
    ("Guida all’installazione", INSTALLATION_GUIDE_URL),
];
const INSTALLATION_GUIDE_URL: &str = "https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md";

/// The menu, the policies of the footer and every part of the Home, the banner leading to Contacts.
async fn assert_home_and_menus(app: &Application, home: &str, menu: Links, contacts: &str) {
    let entries = move |entries: Vec<Value>| {
        entries
            .iter()
            .map(|entry| (entry["label"].as_str().unwrap(), entry["href"].as_str().unwrap()))
            .eq(menu.iter().copied())
    };
    let prefix = home.trim_end_matches('/');

    app.get(home)
        .await
        .assert_inertia()
        .satisfies("mainMenu", entries)
        .equals("footer.supportLinks.0.label", "Cookie Policy")
        .has_count("footer.supportLinks", 1)
        .equals("footer.cookieUrl", format!("{prefix}/cookie-policy"))
        .equals("footer.privacyUrl", format!("{prefix}/privacy"))
        .has("article.description")
        .has_count("slider.slides", 3)
        .has_count("metrics", 3)
        .has("about.image")
        .has("about.button.href")
        .has_count("news", 3)
        .has("banner.image")
        .equals("banner.button.href", contacts);
}

#[laravel::test]
async fn the_menu_and_the_home_are_complete_in_both_locales(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;

    assert_home_and_menus(&app, "/en", ENGLISH_MENU, "/en/contacts").await;
    assert_home_and_menus(&app, "/it", ITALIAN_MENU, "/it/contatti").await;
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn the_menu_and_the_home_are_complete_with_italian_first(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;

    app.get("/").await.assert_redirect_to("/it/");
    assert_home_and_menus(&app, "/en", ENGLISH_MENU, "/en/contacts").await;
    assert_home_and_menus(&app, "/it", ITALIAN_MENU, "/it/contatti").await;
    Ok(())
}

#[laravel::test(app = english_only)]
async fn the_menu_and_the_home_are_complete_in_english_only(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;

    assert_home_and_menus(&app, "/", english_menu_under(""), "/contacts").await;
    Ok(())
}

fn english_menu_under(prefix: &str) -> Links {
    let menu: Vec<_> = ENGLISH_MENU
        .iter()
        .map(|(label, href)| match href.strip_prefix("/en") {
            Some(path) => (*label, &*format!("{prefix}{path}").leak()),
            None => (*label, *href),
        })
        .collect();
    menu.leak()
}

#[laravel::test(app = interlingua_first)]
async fn a_language_without_sample_texts_gets_the_english_ones(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;

    app.get("/").await.assert_redirect_to("/ia/");
    assert_home_and_menus(&app, "/ia", english_menu_under("/ia"), "/ia/contacts").await;
    assert_home_and_menus(&app, "/it", ITALIAN_MENU, "/it/contatti").await;
    assert_every_page_opens(&app).await
}

#[laravel::test(app = local_in_interlingua)]
async fn the_installer_completes_dummy_in_a_language_without_sample_texts(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;

    install(&app, "eracms:install", "Dummy").await.assert_successful();

    assert_home_and_menus(&app, "/ia", english_menu_under("/ia"), "/ia/contacts").await;
    assert_every_page_opens(&app).await
}

#[laravel::test(app = interlingua_only)]
async fn the_only_website_locale_can_be_one_without_sample_texts(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::dummy).await;

    assert_home_and_menus(&app, "/", english_menu_under(""), "/contacts").await;
    assert_every_page_opens(&app).await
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
        .chain(MetricTranslation::query().pluck(MetricTranslation::locale).await?)
        .chain(TagTranslation::query().pluck(TagTranslation::locale).await?)
        .chain(WidgetTranslation::query().pluck(WidgetTranslation::locale).await?)
        .chain(FaqTranslation::query().pluck(FaqTranslation::locale).await?)
        .chain(HpSliderTranslation::query().pluck(HpSliderTranslation::locale).await?)
        .chain(CategoryTranslation::query().pluck(CategoryTranslation::locale).await?)
        .chain(ProjectTranslation::query().pluck(ProjectTranslation::locale).await?)
        .chain(NewsTranslation::query().pluck(NewsTranslation::locale).await?)
        .collect();
    assert_eq!(locales, HashSet::from(["it".to_owned()]));
    let menu: Vec<_> = ITALIAN_MENU
        .iter()
        .map(|(label, href)| (*label, href.strip_prefix("/it").unwrap_or(href)))
        .collect();
    assert_home_and_menus(&app, "/", menu.leak(), "/contatti").await;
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
    let (gallery, media): (Vec<_>, Vec<_>) = Media::query()
        .get()
        .await?
        .into_iter()
        .partition(|media| media.owner_section.is_some());
    assert_eq!(gallery.len(), 5);
    owners.extend(
        HpSlider::query()
            .pluck(HpSlider::image_media_id)
            .await?
            .into_iter()
            .flatten(),
    );
    owners.extend(News::query().pluck(News::image_media_id).await?.into_iter().flatten());
    owners.extend(
        Category::query()
            .pluck(Category::image_media_id)
            .await?
            .into_iter()
            .flatten(),
    );
    owners.extend(
        Project::query()
            .pluck(Project::image_media_id)
            .await?
            .into_iter()
            .flatten(),
    );
    owners.extend(
        Product::query()
            .pluck(Product::image_media_id)
            .await?
            .into_iter()
            .flatten(),
    );
    assert_eq!(owners.len(), 22);
    assert_eq!(
        owners.iter().copied().collect::<HashSet<_>>(),
        media.iter().map(|media| media.id).collect()
    );
    assert_eq!(media.len(), 22);

    for media in media.iter().chain(&gallery) {
        let served = app.get(media_path(&media.url().await?)).await;
        served.assert_ok();
        assert_eq!(served.bytes().len() as u64, media.size);
    }

    let with_image = ArticleTranslation::query()
        .filter(ArticleTranslation::slug.eq("page-with-image"))
        .with(ArticleTranslation::article)
        .sole()
        .await?
        .article;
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
async fn dummy_fills_in_the_home_that_skeleton_made(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::skeleton).await;
    let skeleton_home = Article::query().sole().await?;

    app.command("db:seed dummy").await.assert_successful();

    let homes = ArticleTranslation::query()
        .filter(ArticleTranslation::slug.eq("home"))
        .order_by(ArticleTranslation::locale)
        .get()
        .await?;
    assert_eq!(
        homes
            .iter()
            .map(|text| (text.locale.as_str(), text.title.as_str(), text.article_id))
            .collect::<Vec<_>>(),
        [
            ("en", "Welcome to eraCmsRust", skeleton_home.id),
            ("it", "Benvenuti in eraCmsRust", skeleton_home.id),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn dummy_uses_the_gallery_categories_that_skeleton_made(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    app.seed(seeders::skeleton).await;

    app.command("db:seed dummy").await.assert_successful();

    app.assert_database_count("domains", 2).await;
    app.assert_database_count("domain_translations", 4).await;
    app.assert_database_count("countries", 247).await;
    let media_gallery = Domain::query().filter(Domain::value.eq("media gallery")).sole().await?;
    let categories = Media::query().pluck(Media::media_category_id).await?;
    assert_eq!(categories.into_iter().flatten().collect::<Vec<_>>(), [media_gallery.id]);
    Ok(())
}

#[laravel::test]
async fn run_by_name_dummy_refuses_domain_values_an_operator_changed(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    for edit in [
        "UPDATE domains SET domain = 'template' WHERE sort = 20",
        "UPDATE domains SET value = 'photos' WHERE sort = 20",
        "UPDATE domains SET sort = 30 WHERE sort = 20",
        "UPDATE domains SET is_active = false WHERE sort = 20",
        "UPDATE domain_translations SET title = 'Foto' WHERE locale = 'it'",
        "DELETE FROM domain_translations WHERE locale = 'it'",
        "DELETE FROM domains WHERE sort = 20",
        "INSERT INTO domains (domain, value, created_at, updated_at)
         VALUES ('template', 'products', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    ] {
        seeders::home_article().await?;
        seeders::gallery_categories().await?;
        db::default_connection()?.query(AssertSqlSafe(edit)).statement().await?;

        assert_dummy_refused(&app).await;

        Domain::query().delete().await?;
    }
    Ok(())
}

async fn assert_dummy_refused(app: &Application) {
    app.command("db:seed dummy")
        .await
        .assert_failed()
        .assert_error_output_contains("untouched Skeleton");
    for table in [
        "examples",
        "media",
        "socials",
        "metrics",
        "tags",
        "widgets",
        "widget_translations",
        "faqs",
        "faq_translations",
        "hp_sliders",
        "hp_slider_translations",
        "categories",
        "category_translations",
        "projects",
        "project_translations",
        "project_tag",
        "products",
        "product_translations",
        "news",
        "news_translations",
        "news_tag",
    ] {
        app.assert_database_empty(table).await;
    }
}

async fn stored_home() -> laravel::Result<(Value, Value)> {
    let article = Article::query().sole().await?;
    let texts = ArticleTranslation::query()
        .order_by(ArticleTranslation::id)
        .get()
        .await?;
    Ok((serde_json::to_value(article)?, serde_json::to_value(texts)?))
}

#[laravel::test]
async fn run_by_name_dummy_keeps_a_home_edited_in_any_field(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    let article_edits = [
        "color = '#3b486c'",
        "link = 'https://example.org'",
        "video = 'https://example.org/video'",
        "template_id = 1",
        "is_active = true",
    ]
    .map(|edit| format!("UPDATE articles SET {edit}"));
    let text_edits = [
        "title = 'Our site'",
        "slug = 'our-site'",
        "menu_title = 'Start'",
        "subtitle = 'Since 1843'",
        "abstract = '<p>Ours</p>'",
        "description = '<p>Ours</p>'",
        "seo_title = 'Our site'",
        "seo_description = 'All about us'",
        "seo_no_index = true",
    ]
    .iter()
    .flat_map(|edit| {
        ["en", "it"].map(|locale| format!("UPDATE article_translations SET {edit} WHERE locale = '{locale}'"))
    });

    for edit in article_edits.into_iter().chain(text_edits) {
        seeders::home_article().await?;
        db::default_connection()?
            .query(AssertSqlSafe(edit.clone()))
            .update()
            .await?;
        let edited = stored_home().await?;

        assert_dummy_refused(&app).await;

        assert_eq!(stored_home().await?, edited, "{edit}");
        Article::query().delete().await?;
    }
    Ok(())
}

#[laravel::test]
async fn run_by_name_a_refused_dummy_writes_no_skeleton_record(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    let page = Article::factory().create().await?;

    assert_dummy_refused(&app).await;

    for table in ["roles", "countries", "domains"] {
        app.assert_database_empty(table).await;
    }
    assert_eq!(Article::query().sole().await?.id, page.id);
    app.assert_database_count("article_translations", 1).await;
    Ok(())
}

#[laravel::test]
async fn dummy_fills_only_the_blank_map_coordinates_and_no_key(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    seeders::settings().await?;
    let value = async |key: &str| {
        let setting = Setting::query().filter(Setting::key.eq(key)).sole().await?;
        laravel::Result::<Option<String>>::Ok(setting.value)
    };
    let mut latitude = Setting::query().filter(Setting::key.eq("LAT")).sole().await?;
    update!(latitude { value: "1.5" }).await?;

    app.seed(seeders::dummy).await;

    assert_eq!(value("LAT").await?.as_deref(), Some("1.5"));
    assert_eq!(value("LNG").await?.as_deref(), Some("9.694187"));
    assert_eq!(value("GMAPS_KEY").await?.as_deref(), Some(""));
    Ok(())
}
