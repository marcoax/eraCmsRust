use std::collections::BTreeMap;
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::{absolute, assert_hreflang};
use app::admin_form::AdminSection;
use app::models::{
    Article, ArticleInput, ArticleTextInput, ArticleTranslation, DOCS, Domain, IMAGES, Media, MediaTranslation, sent,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::validation::Sometimes::Present;
use laravel::{db, storage};

fn about_us() -> ArticleInput {
    ArticleInput {
        is_active: true,
        slug: sent("about-us"),
        title: Some("About us".into()),
        menu_title: sent("Who we are"),
        subtitle: sent("Since 1990"),
        r#abstract: sent("<p>In <em>short</em></p>"),
        description: sent("<p>Our <strong>story</strong></p><script>alert(1)</script>"),
        ..Default::default()
    }
}

fn italian(title: &str, slug: &str) -> Option<BTreeMap<String, ArticleTextInput>> {
    let text = ArticleTextInput {
        title: Present(Some(title.into())),
        slug: Present(Some(slug.into())),
        ..Default::default()
    };
    Some([("it".into(), text)].into())
}

#[laravel::test]
async fn a_published_article_shows_its_page_with_its_sanitized_text(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;
    let site_name = &laravel::config().app.name;

    let response = app.get("/en/about-us").await;
    response
        .assert_head()
        .title(&format!("About us · {site_name}"))
        .missing("robots");
    response
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/en/")
        .missing("parent")
        .scope("article", |article| {
            article
                .equals("title", "About us")
                .equals("menuTitle", "Who we are")
                .equals("subtitle", "Since 1990")
                .missing("abstract")
                .equals("url", absolute("/en/about-us"))
                .equals("description", "<p>Our <strong>story</strong></p>")
        });

    Ok(())
}

#[laravel::test]
async fn the_page_does_not_receive_blank_or_missing_text(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        menu_title: Present(None),
        subtitle: sent("  "),
        r#abstract: Present(None),
        description: sent(" "),
        ..about_us()
    })
    .await?;

    app.get("/en/about-us")
        .await
        .assert_inertia()
        .component("Article")
        .equals("article.title", "About us")
        .missing("article.menuTitle")
        .missing("article.subtitle")
        .missing("article.abstract")
        .missing("article.description");

    Ok(())
}

#[laravel::test]
async fn each_website_locale_shows_the_article_text_in_that_locale(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;

    app.get("/it/chi-siamo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/it/")
        .equals("article.title", "Chi siamo")
        .missing("article.subtitle")
        .missing("article.description");
    app.get("/it/about-us").await.assert_not_found();
    app.get("/en/chi-siamo").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_article_without_text_in_the_website_locale_is_not_found(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    app.get("/en/about-us").await.assert_ok();
    app.get("/it/about-us").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_article_that_is_not_published_is_not_found(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput {
        is_active: false,
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;

    app.get("/en/about-us").await.assert_not_found();
    app.get("/it/chi-siamo").await.assert_not_found();

    article
        .revise(ArticleInput {
            secondary: None,
            ..about_us()
        })
        .await?;

    app.get("/en/about-us")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article");

    Ok(())
}

#[laravel::test]
async fn an_unknown_slug_is_not_found_and_the_home_keeps_its_own_address(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        is_active: true,
        slug: sent("home"),
        title: Some("Welcome".into()),
        ..Default::default()
    })
    .await?;
    Article::compose(about_us()).await?;

    app.get("/en/missing")
        .await
        .assert_not_found()
        .assert_dont_see_html("hreflang=")
        .assert_inertia()
        .component("Error")
        .equals("websiteLocales.0.href", "/en/")
        .equals("websiteLocales.1.href", "/it/");
    app.get("/en/home").await.assert_not_found();
    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Welcome");

    Ok(())
}

#[laravel::test]
async fn the_breadcrumb_passes_through_a_parent_with_a_page_in_the_website_locale(
    app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput {
        secondary: italian("Azienda", "azienda"),
        ..about_us()
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        parent_id: Some(company.id),
        slug: sent("history"),
        title: Some("History".into()),
        secondary: italian("Storia", "storia"),
        ..Default::default()
    })
    .await?;

    for (path, title, url) in [
        ("/en/about-us/history", "About us", "/en/about-us"),
        ("/it/azienda/storia", "Azienda", "/it/azienda"),
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Article")
            .equals("parent.title", title)
            .equals("parent.url", url);
    }

    Ok(())
}

#[laravel::test]
async fn the_breadcrumb_skips_a_parent_without_a_page(app: Application) -> laravel::Result<()> {
    let hidden = Article::compose(ArticleInput {
        is_active: false,
        ..about_us()
    })
    .await?;
    let home = Article::compose(ArticleInput {
        is_active: true,
        slug: sent("home"),
        title: Some("Welcome".into()),
        ..Default::default()
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        parent_id: Some(hidden.id),
        slug: sent("under-hidden"),
        title: Some("Under hidden".into()),
        ..Default::default()
    })
    .await?;
    create!(Article {
        is_active: true,
        parent_id: Some(home.id),
        translation: ArticleTranslation {
            locale: "en",
            title: "Under home",
            slug: Some("under-home".to_owned()),
        },
    })
    .await?;

    app.get("/en/about-us/under-hidden")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .missing("parent");
    app.get("/en/under-hidden").await.assert_not_found();
    for path in ["/en/under-home", "/en/home/under-home"] {
        app.get(path).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_breadcrumb_skips_a_published_parent_without_text_in_the_website_locale(
    app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(about_us()).await?;
    Article::compose(ArticleInput {
        is_active: true,
        parent_id: Some(company.id),
        slug: sent("history"),
        title: Some("History".into()),
        secondary: italian("Storia", "storia"),
        ..Default::default()
    })
    .await?;

    app.get("/it/storia").await.assert_not_found();
    app.get("/it/azienda/storia").await.assert_not_found();
    app.get("/en/history").await.assert_not_found();
    app.get("/en/about-us/history")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("parent.url", "/en/about-us");

    Ok(())
}

#[laravel::test]
async fn the_language_links_lead_to_the_same_article_in_each_website_locale(app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput {
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        slug: sent("chi-siamo"),
        title: Some("Another page".into()),
        ..Default::default()
    })
    .await?;
    let links = json!([
        {"locale": "en", "name": "English", "href": "/en/about-us"},
        {"locale": "it", "name": "italiano", "href": "/it/chi-siamo"}
    ]);

    for path in ["/en/about-us", "/it/chi-siamo"] {
        let response = app.get(path).await;
        assert_hreflang(
            &response,
            &[
                ("en", "/en/about-us"),
                ("it", "/it/chi-siamo"),
                ("x-default", "/en/about-us"),
            ],
        );
        response
            .assert_ok()
            .assert_inertia()
            .component("Article")
            .equals("websiteLocales", links.clone());
    }

    let mut italian = article.translation_in("it").await?.unwrap();
    update!(italian { slug: None }).await?;
    let response = app.get("/en/about-us").await;
    assert_hreflang(&response, &[("en", "/en/about-us"), ("x-default", "/en/about-us")]);
    response
        .assert_ok()
        .assert_inertia()
        .equals("websiteLocales.0.href", "/en/about-us")
        .missing("websiteLocales.1");

    Ok(())
}

#[laravel::test]
async fn the_language_links_leave_out_a_website_locale_without_the_article_page(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    let response = app.get("/en/about-us?tab=2").await;
    assert_hreflang(&response, &[("en", "/en/about-us"), ("x-default", "/en/about-us")]);
    response.assert_ok().assert_inertia().equals(
        "websiteLocales",
        json!([{"locale": "en", "name": "English", "href": "/en/about-us"}]),
    );

    Ok(())
}

fn only_italian() -> Application {
    app::testing::configure()
        .with_envs([("ERACMS_LANG_ENABLED", "false"), ("WEBSITE_PRIMARY_LOCALE", "it")])
        .create()
}

#[laravel::test(app = only_italian)]
async fn a_single_website_locale_serves_the_page_without_a_locale_prefix(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        slug: sent("chi-siamo"),
        title: Some("Chi siamo".into()),
        ..about_us()
    })
    .await?;

    app.get("/chi-siamo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("homeUrl", "/")
        .equals("article.title", "Chi siamo");
    app.get("/it/chi-siamo").await.assert_not_found();
    app.get("/home").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn a_single_website_locale_keeps_serving_the_public_files(app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        slug: sent("chi-siamo"),
        title: Some("Chi siamo".into()),
        ..about_us()
    })
    .await?;

    app.get("/favicon.ico").await.assert_ok();
    app.get("/chi-siamo/storia").await.assert_not_found();
    app.get("/chi-siamo").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_percent_encoded_address_leads_to_the_article_page(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    app.get("/en/%61bout-us")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "About us");
    app.get("/en/about%2Fus").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_a_percent_encoded_address_leads_to_the_article_page(
    app: Application,
) -> laravel::Result<()> {
    Article::compose(ArticleInput {
        slug: sent("chi-siamo"),
        title: Some("Chi siamo".into()),
        ..about_us()
    })
    .await?;

    app.get("/chi-%73iamo")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "Chi siamo");
    app.get("/%68ome").await.assert_not_found();
    app.get("/chi%2Fsiamo").await.assert_not_found();
    app.get("/%FF").await.assert_not_found();
    app.get("//chi-%73iamo").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_a_slash_in_the_encoded_address_is_no_page(
    app: Application,
) -> laravel::Result<()> {
    let article = Article::compose(about_us()).await?;
    let mut text = article.translation_in("it").await?.unwrap();
    update!(text { slug: "chi/siamo" }).await?;

    app.get("/chi%2Fsiamo").await.assert_not_found();

    Ok(())
}

/// An Article saved before reserved slugs were refused, its stored slug an address another route owns.
async fn saved_with_the_reserved_slug_up(locale: &str) -> laravel::Result<()> {
    let article = Article::compose(about_us()).await?;
    let mut text = article.translation_in(locale).await?.unwrap();
    update!(text { slug: "up" }).await?;

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_an_encoded_reserved_slug_is_no_page(app: Application) -> laravel::Result<()> {
    saved_with_the_reserved_slug_up("it").await?;

    app.get("/%75p").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn with_several_website_locales_a_stored_reserved_slug_keeps_its_page(app: Application) -> laravel::Result<()> {
    saved_with_the_reserved_slug_up("en").await?;

    app.get("/en/%75p")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "About us");

    Ok(())
}

#[laravel::test]
async fn a_nul_in_the_encoded_address_is_no_page(app: Application) -> laravel::Result<()> {
    app.get("/en/a%00b").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = only_italian)]
async fn with_a_single_website_locale_a_nul_in_the_encoded_address_is_no_page(app: Application) -> laravel::Result<()> {
    app.get("/a%00b").await.assert_not_found();

    Ok(())
}

/// A Gallery Media of the Article, with its English texts when `title` is given.
async fn gallery_media(
    record: u64,
    collection: &str,
    name: &str,
    title: Option<&str>,
    category: Option<u64>,
    sort: i32,
) -> laravel::Result<Media> {
    let media = create!(Media {
        collection_name: collection,
        disk: "public",
        file_name: format!("{collection}/articles/{name}"),
        file_ext: name.rsplit('.').next().unwrap_or_default(),
        size: 1_u64,
        original_name: name,
        owner_section: Article::SECTION,
        owner_id: record,
        media_category_id: category,
        sort: sort,
        is_active: true,
    })
    .await?;
    if let Some(title) = title {
        create!(MediaTranslation {
            media_id: media.id,
            locale: "en",
            title: title,
            alt: "Alt"
        })
        .await?;
    }
    if collection == IMAGES {
        let mut jpeg = Cursor::new(Vec::new());
        image::RgbImage::new(8, 8).write_to(&mut jpeg, image::ImageFormat::Jpeg)?;
        storage::disk("public")?
            .put(&media.file_name, jpeg.into_inner())
            .await?;
    }

    Ok(media)
}

/// Makes the media an upload of a form field, outside the gallery.
async fn detach(media: Media) -> laravel::Result<()> {
    let id = media.id;
    db::query!("UPDATE media SET owner_section = NULL, owner_id = NULL WHERE id = {id}")
        .update()
        .await?;

    Ok(())
}

async fn category() -> laravel::Result<u64> {
    Ok(
        create!(Domain::factory() { domain: "imagetype", value: "media gallery", is_active: true })
            .await?
            .id,
    )
}

#[laravel::test]
async fn parts_without_content_are_not_sent(app: Application) -> laravel::Result<()> {
    Article::compose(about_us()).await?;

    app.get("/en/about-us")
        .await
        .assert_inertia()
        .equals("article.url", absolute("/en/about-us"))
        .missing("article.video")
        .missing("article.carousel")
        .missing("article.image")
        .missing("article.document")
        .missing("article.documents")
        .missing("article.gallery");

    Ok(())
}

#[laravel::test]
async fn the_side_column_has_the_video_else_the_carousel_else_the_image(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let mut article = Article::compose(about_us()).await?;
    let image = gallery_media(article.id, IMAGES, "own.jpg", None, None, 10).await?;
    let id = article.id;
    let image_id = image.id;
    detach(image).await?;
    update!(article {
        image_media_id: image_id
    })
    .await?;

    app.get("/en/about-us")
        .await
        .assert_inertia()
        .has("article.image")
        .missing("article.carousel");

    gallery_media(id, IMAGES, "second.jpg", Some("Second"), None, 20).await?;
    gallery_media(id, IMAGES, "first.jpg", None, None, 10).await?;
    let mut hidden = gallery_media(id, IMAGES, "hidden.jpg", None, None, 30).await?;
    update!(hidden { is_active: false }).await?;
    let response = app.get("/en/about-us").await;
    let page = response.assert_inertia();
    page.missing("article.image")
        .equals("article.carousel.0.alt", "")
        .equals("article.carousel.1.alt", "Alt")
        .missing("article.carousel.2")
        .missing("article.gallery");

    update!(article { video: "dQw4w9WgXcQ" }).await?;
    app.get("/en/about-us")
        .await
        .assert_inertia()
        .equals("article.video", "dQw4w9WgXcQ")
        .missing("article.carousel")
        .missing("article.image");

    Ok(())
}

#[laravel::test]
async fn the_grid_holds_the_active_images_of_the_media_gallery_category(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let id = Article::compose(about_us()).await?.id;
    let category = category().await?;
    gallery_media(id, IMAGES, "in.jpg", Some("In the grid"), Some(category), 10).await?;
    gallery_media(id, IMAGES, "out.jpg", Some("Elsewhere"), None, 20).await?;
    let mut hidden = gallery_media(id, IMAGES, "hidden.jpg", Some("Hidden"), Some(category), 30).await?;
    update!(hidden { is_active: false }).await?;

    app.get("/en/about-us")
        .await
        .assert_inertia()
        .equals("article.gallery.0.title", "In the grid")
        .missing("article.gallery.1")
        .has("article.carousel.1");

    Ok(())
}

#[laravel::test]
async fn the_documents_of_the_article_can_be_downloaded(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let mut article = Article::compose(ArticleInput {
        secondary: italian("Chi siamo", "chi-siamo"),
        ..about_us()
    })
    .await?;
    let id = article.id;
    let single = gallery_media(id, DOCS, "single.pdf", None, None, 0).await?;
    let single_id = single.id;
    detach(single).await?;
    update!(article {
        doc_media_id: single_id
    })
    .await?;
    gallery_media(id, DOCS, "brochure.pdf", Some("Brochure"), None, 10).await?;
    let mut italian_only = gallery_media(id, DOCS, "listino.pdf", None, None, 20).await?;
    update!(italian_only { lang: "it" }).await?;
    let mut hidden = gallery_media(id, DOCS, "hidden.pdf", None, None, 30).await?;
    update!(hidden { is_active: false }).await?;

    let response = app.get("/en/about-us").await;
    let page = response.assert_inertia();
    page.has("article.document")
        .equals("article.documents.0.title", "Brochure")
        .equals("article.documents.0.extension", "pdf")
        .missing("article.documents.1");

    app.get("/it/chi-siamo")
        .await
        .assert_inertia()
        .equals("article.documents.0.title", "brochure.pdf")
        .equals("article.documents.1.title", "listino.pdf");

    Ok(())
}

#[laravel::test]
async fn a_blank_translation_has_no_page_or_language_link(app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput {
        secondary: italian("Azienda", "azienda"),
        ..about_us()
    })
    .await?;
    let mut text = article.translation_in("it").await?.unwrap();
    update!(text { title: " \t\n\u{3000}" }).await?;
    app.get("/it/azienda").await.assert_not_found();
    let page = app.get("/en/about-us").await;
    page.assert_ok().assert_inertia().missing("websiteLocales.1");
    assert_hreflang(&page, &[("en", "/en/about-us"), ("x-default", "/en/about-us")]);
    Ok(())
}

fn nested(parent: Option<&Article>, slug: &str, italian_slug: &str) -> ArticleInput {
    ArticleInput {
        is_active: true,
        parent_id: parent.map(|parent| parent.id),
        slug: sent(slug),
        secondary: italian(italian_slug, italian_slug),
        ..ArticleInput::titled(slug)
    }
}

#[laravel::test]
async fn a_nested_article_answers_only_at_its_full_path_in_each_locale(app: Application) -> laravel::Result<()> {
    let company = Article::compose(nested(None, "company", "azienda")).await?;
    let history = Article::compose(nested(Some(&company), "history", "storia")).await?;
    Article::compose(nested(Some(&history), "origins", "origini")).await?;
    Article::compose(nested(None, "services", "servizi")).await?;

    for path in [
        "/en/company",
        "/en/company/history",
        "/en/company/history/origins",
        "/it/azienda/storia/origini",
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("article.url", absolute(path));
    }
    assert_hreflang(
        &app.get("/en/company/history/origins").await,
        &[
            ("en", "/en/company/history/origins"),
            ("it", "/it/azienda/storia/origini"),
            ("x-default", "/en/company/history/origins"),
        ],
    );
    for path in [
        "/en/history",
        "/en/origins",
        "/en/services/history",
        "/en/company/origins",
        "/en/history/origins",
        "/en/company//history",
        "/en/company%2Fhistory",
        "/en/company/history%2Forigins",
        "/en/company/hist%00ory",
        "/en/company/storia",
        "/it/azienda/history",
        "/company/history",
    ] {
        app.get(path).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test(app = crate::common::single_website_locale)]
async fn a_single_website_locale_resolves_nested_paths_with_reserved_words_below_the_root(
    app: Application,
) -> laravel::Result<()> {
    let parent = |parent: Option<&Article>, slug: &str| ArticleInput {
        is_active: true,
        parent_id: parent.map(|parent| parent.id),
        slug: sent(slug),
        ..ArticleInput::titled(slug)
    };
    let company = Article::compose(parent(None, "company")).await?;
    let admin = Article::compose(parent(Some(&company), "api")).await?;
    Article::compose(parent(Some(&admin), "guide")).await?;

    for path in ["/company", "/company/api", "/company/api/guide", "/company/%61pi"] {
        app.get(path).await.assert_ok().assert_inertia().component("Article");
    }
    for path in ["/api", "/%61pi", "/company/guide", "/company//api"] {
        app.get(path).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn renaming_an_ancestor_moves_the_addresses_of_its_descendants(app: Application) -> laravel::Result<()> {
    let mut company = Article::compose(nested(None, "company", "azienda")).await?;
    Article::compose(nested(Some(&company), "history", "storia")).await?;

    company
        .revise(ArticleInput {
            slug: sent("firm"),
            ..ArticleInput::titled("company")
        })
        .await?;

    app.get("/en/firm/history").await.assert_ok();
    app.get("/en/company/history").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_inactive_translated_ancestor_leaves_its_descendant_reachable(app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput {
        is_active: false,
        ..nested(None, "company", "azienda")
    })
    .await?;
    Article::compose(nested(Some(&company), "history", "storia")).await?;

    app.get("/en/company").await.assert_not_found();
    app.get("/en/company/history")
        .await
        .assert_ok()
        .assert_inertia()
        .missing("parent");

    Ok(())
}

#[laravel::test]
async fn an_ancestor_without_a_translation_blocks_the_path_in_that_locale_only(
    app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput {
        secondary: None,
        ..nested(None, "company", "azienda")
    })
    .await?;
    let history = Article::compose(nested(Some(&company), "history", "storia")).await?;

    app.get("/en/company/history").await.assert_ok();
    app.get("/it/storia").await.assert_not_found();
    app.get("/it/company/storia").await.assert_not_found();
    let text = ArticleTranslation::resolve_primary_path("it", "company/history").await?;
    assert_eq!(text.map(|text| text.article_id), Some(history.id));
    assert!(
        ArticleTranslation::resolve_primary_path("it", "history")
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn the_home_and_its_children_have_no_page_below_the_root(app: Application) -> laravel::Result<()> {
    let home = Article::compose(nested(None, "home", "home")).await?;
    // The form refuses Home as a parent: this child is one saved before it did.
    let child = Article::compose(nested(None, "team", "squadra")).await?;
    db::table("articles")
        .filter(db::col("id").eq(child.id))
        .update(db::values! { parent_id: home.id })
        .await?;
    db::table("article_translations")
        .filter(db::col("article_id").eq(child.id))
        .update(db::values! { parent_id: home.id })
        .await?;

    app.get("/en/").await.assert_ok();
    for path in ["/en/home", "/en/home/team", "/en/team"] {
        app.get(path).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn an_article_an_application_route_hides_has_no_address_and_its_child_keeps_its_own(
    app: Application,
) -> laravel::Result<()> {
    let news = Article::compose(nested(None, "news", "notizie")).await?;
    let hidden = Article::compose(nested(Some(&news), "archive", "archivio")).await?;
    let below = Article::compose(nested(Some(&hidden), "year", "anno")).await?;

    let address = |article: Article| async move {
        let text = ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(article.id) & ArticleTranslation::locale.eq("en"))
            .first()
            .await?;
        match text {
            Some(text) => text.page_path().await,
            None => Ok(None),
        }
    };

    assert_eq!(address(news).await?, Some("/en/news".into()));
    assert_eq!(address(hidden).await?, None);
    assert_eq!(address(below).await?, Some("/en/news/archive/year".into()));
    app.get("/en/news/archive/year").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn resolving_a_path_looks_up_one_translation_per_segment(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(nested(None, "company", "azienda")).await?;
    let history = Article::compose(nested(Some(&company), "history", "storia")).await?;
    Article::compose(nested(Some(&history), "origins", "origini")).await?;
    let queries = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&queries);
    db::listen(move |_| {
        seen.fetch_add(1, Ordering::Relaxed);
    });

    for (path, segments) in [("company", 1), ("company/history", 2), ("company/history/origins", 3)] {
        queries.store(0, Ordering::Relaxed);
        assert!(ArticleTranslation::resolve_path("en", path).await?.is_some());
        assert_eq!(queries.load(Ordering::Relaxed), segments, "{path}");
    }

    Ok(())
}
