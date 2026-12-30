use crate::common::{PDF, absolute, article, authenticated, edit_article, login, send, upload_media};
use app::config::media::{ADMIN, MEDIUM};
use app::models::{Article, Domain, DomainTranslation, Media, MediaTranslation, News, NewsTranslation, Role, Social};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn jpg(name: &str) -> Attachment {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(64, 48)
        .write_to(&mut bytes, image::ImageFormat::Jpeg)
        .expect("a JPEG encodes");
    Attachment::from_data(bytes.into_inner(), name.to_owned())
}

fn pdf(name: &str) -> Attachment {
    Attachment::from_data(PDF.to_vec(), name.to_owned())
}

fn gallery(section: &str, record: u64) -> String {
    format!("/admin-era/edit/{section}/{record}/gallery")
}

fn record(id: u64) -> String {
    format!("/admin-era/list/articles/{id}")
}

async fn new_news() -> laravel::Result<News> {
    let news = create!(News {}).await?;
    create!(NewsTranslation {
        news_id: news.id,
        locale: "en",
        title: "Fiera"
    })
    .await?;
    Ok(news)
}

async fn new_article(title: &str) -> laravel::Result<u64> {
    Ok(Article::compose(article(title, 10)).await?.id)
}

fn ids_of(response: &TestResponse, list: &str) -> Vec<u64> {
    response.assert_ok();
    response.json()[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_u64().unwrap())
        .collect()
}

/// Uploads and returns the new media: the list's last one, ids growing and no position given.
async fn added(app: &Application, session: &TestResponse, url: &str, file: Attachment, list: &str) -> u64 {
    *ids_of(&send(app, session, url, file).await, list)
        .last()
        .expect("the new media")
}

#[laravel::test]
async fn the_tab_is_on_the_saved_records_of_enabled_sections_only(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::SU).await?;
    let id = new_article("Lakes").await?;

    let create = app.get("/admin-era/create/articles").with_cookies_from(&session).await;
    assert_eq!(create.assert_inertia().prop("gallery"), Some(&Value::Null));

    let page = app.get(edit_article(id)).with_cookies_from(&session).await;
    let tab = page.assert_inertia().prop("gallery").unwrap().clone();
    assert_eq!(tab["uploadUrl"], absolute(&gallery("articles", id)));
    assert_eq!(tab["categories"], json!([]));
    assert_eq!(tab["canPublish"], true);
    assert_eq!(tab["lists"], json!({"images": [], "documents": []}));
    assert!(tab["extensions"].as_array().unwrap().contains(&json!("pdf")));

    let news = new_news().await?;
    let page = app
        .get(format!("/admin-era/edit/news/{}", news.id))
        .with_cookies_from(&session)
        .await;
    let tab = page.assert_inertia().prop("gallery").unwrap().clone();
    assert_eq!(tab["documentsOrderUrl"], Value::Null);
    assert_eq!(tab["categories"], Value::Null);

    // A section without the flags has neither the tab nor its routes.
    let social = Social::factory().create().await?;
    let page = app
        .get(format!("/admin-era/edit/socials/{}", social.id))
        .with_cookies_from(&session)
        .await;
    assert_eq!(page.assert_inertia().prop("gallery"), Some(&Value::Null));
    send(&app, &session, &gallery("socials", social.id), jpg("a.jpg"))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn an_upload_is_published_unplaced_and_titled_after_its_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let category = create!(Domain {
        domain: "imagetype",
        value: "",
        sort: 10,
        is_active: true
    })
    .await?;

    let response = authenticated(app.post(gallery("articles", id)), &session)
        .header("Accept", "application/json")
        .form([("category", category.id.to_string())])
        .attach("file", jpg("Blue Lake.jpg"))
        .await;
    response.assert_ok();

    let item = response.json()["images"][0].clone();
    assert_eq!(item["title"], item["fileName"]);
    assert_eq!(item["published"], true);
    assert_eq!(item["categoryId"], category.id);
    let media = Media::find_or_fail(item["id"].as_u64().unwrap()).await?;
    assert_eq!(
        (media.owner_section.as_deref(), media.owner_id),
        (Some("articles"), Some(id))
    );
    assert_eq!(media.sort, None);
    assert_eq!(MediaTranslation::query().count().await?, 1);
    assert!(disk.exists(media.file_name.as_str()).await?);

    let documents = send(&app, &session, &gallery("articles", id), pdf("plan.pdf")).await;
    assert_eq!(ids_of(&documents, "documents").len(), 1);
    Ok(())
}

#[laravel::test]
async fn refused_files_and_categories_store_nothing(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let news = new_news().await?;

    let text = Attachment::from_data(b"notes".to_vec(), "notes.txt");
    send(&app, &session, &gallery("articles", id), text)
        .await
        .assert_invalid(&["file"]);
    let mut heavy = PDF.to_vec();
    heavy.resize(2049 * 1024, b' ');
    send(
        &app,
        &session,
        &gallery("articles", id),
        Attachment::from_data(heavy, "big.pdf"),
    )
    .await
    .assert_invalid(&["file"]);
    // News lists images alone.
    send(&app, &session, &gallery("news", news.id), pdf("plan.pdf"))
        .await
        .assert_invalid(&["file"]);
    let other = create!(Domain {
        domain: "another",
        value: "",
        sort: 10,
        is_active: true
    })
    .await?;
    authenticated(app.post(gallery("articles", id)), &session)
        .header("Accept", "application/json")
        .form([("category", other.id.to_string())])
        .attach("file", jpg("a.jpg"))
        .await
        .assert_invalid(&["category"]);

    assert_eq!(Media::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn the_order_is_saved_in_steps_of_ten(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let url = gallery("articles", id);
    let first = added(&app, &session, &url, jpg("a.jpg"), "images").await;
    let second = added(&app, &session, &url, jpg("b.jpg"), "images").await;
    let document = added(&app, &session, &url, pdf("c.pdf"), "documents").await;
    let order = format!("{url}/order/images");

    // A media of the other list makes the whole order not found.
    authenticated(app.put(&order), &session)
        .json(json!({"media": [second, document]}))
        .await
        .assert_not_found();
    assert_eq!(Media::find_or_fail(second).await?.sort, None);

    let response = authenticated(app.put(&order), &session)
        .json(json!({"media": [second, first]}))
        .await;
    assert_eq!(ids_of(&response, "images"), [second, first]);
    assert_eq!(Media::find_or_fail(second).await?.sort, Some(10));
    assert_eq!(Media::find_or_fail(first).await?.sort, Some(20));
    Ok(())
}

#[laravel::test]
async fn publication_is_for_su_and_admin(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let admin = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let url = gallery("articles", id);
    let image = added(&app, &admin, &url, jpg("a.jpg"), "images").await;
    let item = format!("{url}/{image}");
    let hidden = json!({"is_active": false});

    for role in [Role::SU, Role::ADMIN] {
        let session = login(&app, role).await?;
        let mut media = Media::find_or_fail(image).await?;
        update!(media { is_active: true }).await?;
        authenticated(app.patch(&item), &session)
            .json(&hidden)
            .await
            .assert_ok();
        assert!(!Media::find_or_fail(image).await?.is_active);
    }

    // Another role that can edit the record still manages the files, but not their publication.
    let user = login(&app, Role::USER).await?;
    let response = authenticated(app.patch(&item), &user)
        .json(json!({"is_active": true}))
        .await;
    assert!(response.status().is_client_error() || response.status().is_redirection());
    assert!(!Media::find_or_fail(image).await?.is_active);
    Ok(())
}

#[laravel::test]
async fn writes_need_the_csrf_token(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let url = gallery("articles", id);
    let image = added(&app, &session, &url, jpg("a.jpg"), "images").await;
    let item = format!("{url}/{image}");

    for token in [None, Some("wrong")] {
        let mut request = app
            .delete(&item)
            .with_cookies_from(&session)
            .header("Accept", "application/json");
        if let Some(token) = token {
            request = request.header("X-CSRF-TOKEN", token);
        }
        request.await.assert_status(403);
        assert_eq!(Media::query().count().await?, 1);
    }

    authenticated(app.delete(&item), &session).await.assert_ok();
    assert_eq!(Media::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_media_belongs_to_one_record_alone(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let other = new_article("Hills").await?;
    // A News record with the Article's id: the section, not the id, tells the owners apart.
    let news = create!(News { id: id }).await?;
    create!(NewsTranslation {
        news_id: id,
        locale: "en",
        title: "Fiera"
    })
    .await?;
    let image = added(&app, &session, &gallery("articles", id), jpg("a.jpg"), "images").await;

    // Another record of the section, and the record with the same id in another section.
    for url in [
        gallery("articles", other),
        gallery("news", news.id),
        gallery("projects", id),
    ] {
        let item = format!("{url}/{image}");
        authenticated(app.delete(&item), &session).await.assert_not_found();
        app.get(&item).with_cookies_from(&session).await.assert_not_found();
        authenticated(app.put(&item), &session)
            .json(json!({"title": "Stolen"}))
            .await
            .assert_not_found();
        authenticated(app.patch(&item), &session)
            .json(json!({"is_active": false}))
            .await
            .assert_not_found();
    }
    authenticated(
        app.put(format!("{}/order/images", gallery("articles", other))),
        &session,
    )
    .json(json!({"media": [image]}))
    .await
    .assert_not_found();

    // Nor can a form field claim it.
    let response = authenticated(app.put(edit_article(other)), &session)
        .header("Accept", "application/json")
        .form([
            ("title", "Hills".to_string()),
            ("sort", "10".into()),
            ("is_active", "1".into()),
            ("image_media_id", image.to_string()),
        ])
        .await;
    response.assert_invalid(&["image_media_id"]);

    let media = Media::find_or_fail(image).await?;
    assert!(media.is_active);
    assert_ne!(texts(image, "en").await?.0, "Stolen");
    assert!(disk.exists(media.file_name.as_str()).await?);
    Ok(())
}

#[laravel::test]
async fn deleting_records_deletes_their_gallery_media_alone(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, Role::SU).await?;
    let parent = new_article("Lakes").await?;
    let single = new_article("Hills").await?;
    let bulk = new_article("Woods").await?;
    let attached = upload_media(
        &app,
        &session,
        "/admin-era/media/articles/image_media_id",
        jpg("own.jpg"),
    )
    .await;
    let mut owner = Article::find_or_fail(single).await?;
    update!(owner {
        image_media_id: Some(attached)
    })
    .await?;
    let child = new_article("Child").await?;
    let mut nested = Article::find_or_fail(child).await?;
    update!(nested {
        parent_id: Some(parent)
    })
    .await?;

    let mut paths = Vec::new();
    for record in [parent, single, bulk] {
        let image = added(&app, &session, &gallery("articles", record), jpg("a.jpg"), "images").await;
        let media = Media::find_or_fail(image).await?;
        media.variant_url(ADMIN).await;
        paths.push((image, media.file_name.clone(), media.variant_path(ADMIN)));
    }

    // A parent keeps its children, so its deletion is refused and nothing of it goes.
    authenticated(app.delete(record(parent)), &session).await;
    assert!(Article::find(parent).await?.is_some());
    assert!(disk.exists(&paths[0].1).await?);
    assert!(disk.exists(&paths[0].2).await?);

    authenticated(app.delete(record(single)), &session).await;
    assert!(Article::find(single).await?.is_none());
    authenticated(app.delete("/admin-era/list/articles"), &session)
        .json(json!({"ids": [bulk]}))
        .await
        .assert_redirect();
    assert!(Article::find(bulk).await?.is_none());

    for (image, file, variant) in &paths[1..] {
        assert!(Media::find(*image).await?.is_none());
        assert!(!disk.exists(file).await?);
        assert!(!disk.exists(variant).await?);
    }
    assert!(Media::find(paths[0].0).await?.is_some());
    assert!(Media::find(attached).await?.is_some());
    assert!(disk.exists(&Media::find_or_fail(attached).await?.file_name).await?);
    assert_eq!(MediaTranslation::query().count().await?, 1);
    Ok(())
}

/// An image of `record`'s gallery with every field filled, in both Website Locales.
async fn filled_image(app: &Application, session: &TestResponse, record: u64) -> laravel::Result<(u64, Domain)> {
    let category = image_category(true).await?;
    let id = added(app, session, &gallery("articles", record), jpg("a.jpg"), "images").await;
    let mut media = Media::find_or_fail(id).await?;
    update!(media {
        media_category_id: Some(category.id),
        lang: Some("it".to_owned()),
        sort: Some(30)
    })
    .await?;
    MediaTranslation::query().delete().await?;
    for (locale, title) in [("en", "Lake"), ("it", "Lago")] {
        create!(MediaTranslation {
            media_id: id,
            locale: locale,
            title: title,
            alt: Some(format!("{title} alt")),
            description: Some(format!("{title} text")),
        })
        .await?;
    }
    Ok((id, category))
}

async fn image_category(is_active: bool) -> laravel::Result<Domain> {
    let category = create!(Domain {
        domain: "imagetype",
        value: "",
        sort: 10,
        is_active: is_active
    })
    .await?;
    create!(DomainTranslation {
        domain_id: category.id,
        locale: "en",
        title: "Piers"
    })
    .await?;
    Ok(category)
}

/// The title, alt and description of a media in one locale.
async fn texts(media: u64, locale: &str) -> laravel::Result<(String, Option<String>, Option<String>)> {
    let texts = MediaTranslation::query()
        .filter(MediaTranslation::media_id.eq(media))
        .filter(MediaTranslation::locale.eq(locale))
        .first_or_fail()
        .await?;
    Ok((texts.title, texts.alt, texts.description))
}

fn all_texts(title: &str) -> (String, Option<String>, Option<String>) {
    (
        title.to_owned(),
        Some(format!("{title} alt")),
        Some(format!("{title} text")),
    )
}

#[laravel::test]
async fn whoever_edits_the_record_edits_a_media_with_its_status(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let admin = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let other = added(&app, &admin, &gallery("articles", id), jpg("b.jpg"), "images").await;
    let (image, _) = filled_image(&app, &admin, id).await?;
    let mut second = Media::find_or_fail(other).await?;
    update!(second { sort: Some(20) }).await?;
    let item = format!("{}/{image}", gallery("articles", id));

    for role in [Role::SU, Role::ADMIN, Role::USER] {
        let session = login(&app, role).await?;
        let mut media = Media::find_or_fail(image).await?;
        update!(media {
            is_active: true,
            sort: Some(30),
            lang: Some("it".to_owned())
        })
        .await?;
        MediaTranslation::query()
            .filter(MediaTranslation::media_id.eq(image))
            .filter(MediaTranslation::locale.eq("it"))
            .delete()
            .await?;
        create!(MediaTranslation {
            media_id: image,
            locale: "it",
            title: "Lago",
            alt: Some("Lago alt".to_owned())
        })
        .await?;
        let category = image_category(true).await?;

        let form = app.get(&item).with_cookies_from(&session).await;
        form.assert_ok();
        let form = form.json().clone();
        assert_eq!(form["locales"], json!(["en", "it"]));
        assert_eq!(form["values"]["file_name"], media.name());
        assert_eq!(form["values"]["lang"], "it");
        assert_eq!(form["values"]["secondary"]["it"]["title"], "Lago");
        let keys: Vec<_> = form["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| &field["key"])
            .collect();
        assert_eq!(
            json!(keys),
            json!([
                "file_name",
                "media_category_id",
                "lang",
                "title",
                "alt",
                "description",
                "sort",
                "is_active"
            ])
        );

        let title = format!("Pier {role}");
        let response = authenticated(app.put(&item), &session)
            .json(json!({
                "file_name": "forged.jpg",
                "media_category_id": category.id,
                "lang": "",
                "title": title,
                "alt": "Wooden pier",
                "description": "At dusk",
                "sort": 5,
                "is_active": false,
                "secondary": { "it": {"title": "Molo", "alt": "", "description": "Al tramonto"} },
            }))
            .await;

        // The answer is the refreshed gallery, the media in its new place.
        assert_eq!(ids_of(&response, "images"), [image, other]);
        let shown = &response.json()["images"][0];
        assert_eq!(shown["title"], title);
        assert_eq!(shown["categoryId"], category.id);
        assert_eq!(shown["category"], "Piers");
        assert_eq!(shown["published"], false);

        let saved = Media::find_or_fail(image).await?;
        assert_eq!(saved.file_name, media.file_name);
        assert_eq!((saved.lang, saved.sort, saved.is_active), (None, Some(5), false));
        assert_eq!(
            texts(image, "en").await?,
            (title, Some("Wooden pier".into()), Some("At dusk".into()))
        );
        assert_eq!(
            texts(image, "it").await?,
            ("Molo".into(), None, Some("Al tramonto".into()))
        );
    }
    Ok(())
}

#[laravel::test]
async fn omitted_media_fields_and_translations_are_kept(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let (image, category) = filled_image(&app, &session, id).await?;
    let mut media = Media::find_or_fail(image).await?;
    update!(media { is_active: false }).await?;
    let item = format!("{}/{image}", gallery("articles", id));

    authenticated(app.put(&item), &session)
        .json(json!({"title": "Pier"}))
        .await
        .assert_ok();

    let saved = Media::find_or_fail(image).await?;
    assert_eq!(saved.media_category_id, Some(category.id));
    assert_eq!(
        (saved.lang.as_deref(), saved.sort, saved.is_active),
        (Some("it"), Some(30), false)
    );
    let (title, alt, description) = texts(image, "en").await?;
    assert_eq!(title, "Pier");
    assert_eq!((alt, description), (Some("Lake alt".into()), Some("Lake text".into())));
    assert_eq!(texts(image, "it").await?, all_texts("Lago"));
    Ok(())
}

#[laravel::test]
async fn refused_media_metadata_changes_nothing(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::ADMIN).await?;
    let id = new_article("Lakes").await?;
    let (image, category) = filled_image(&app, &session, id).await?;
    let item = format!("{}/{image}", gallery("articles", id));
    let hidden = image_category(false).await?;

    for (input, refused) in [
        (json!({"alt": "Changed", "sort": 5}), "title"),
        (json!({"title": "", "sort": 5}), "title"),
        (
            json!({"title": "Pier", "sort": 5, "media_category_id": hidden.id}),
            "media_category_id",
        ),
        (json!({"title": "Pier", "sort": 5, "lang": "xx"}), "lang"),
        (json!({"title": "Pier", "sort": 5, "alt": "a".repeat(256)}), "alt"),
        (
            json!({"title": "Pier", "sort": 5, "secondary": { "it": {"alt": "a".repeat(256)} }}),
            "secondary.it.alt",
        ),
    ] {
        authenticated(app.put(&item), &session)
            .header("Accept", "application/json")
            .json(input)
            .await
            .assert_invalid(&[refused]);
        assert_eq!(Media::find_or_fail(image).await?.sort, Some(30));
        assert_eq!(texts(image, "en").await?, all_texts("Lake"));
    }

    for token in [None, Some("wrong")] {
        let mut request = app.put(&item).with_cookies_from(&session);
        if let Some(token) = token {
            request = request.header("X-CSRF-TOKEN", token);
        }
        request.json(json!({"title": "Pier"})).await.assert_status(403);
        assert_eq!(texts(image, "en").await?, all_texts("Lake"));
    }

    // A category hidden after it was chosen, and a locale the site no longer has, stay valid while unchanged.
    let mut category = category;
    update!(category { is_active: false }).await?;
    let mut media = Media::find_or_fail(image).await?;
    update!(media {
        lang: Some("de".to_owned())
    })
    .await?;
    let form = app.get(&item).with_cookies_from(&session).await;
    let options = |key: &str| {
        let fields = form.json()["fields"].as_array().unwrap().clone();
        let field = fields.into_iter().find(|field| field["key"] == key).unwrap();
        let options = field["options"].as_array().unwrap().clone();
        options
            .into_iter()
            .map(|option| option["value"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(options("media_category_id"), [json!(category.id)]);
    assert!(form.text().contains(r#""label":"Italiano""#));
    assert_eq!(options("lang"), [json!("en"), json!("it"), json!("de")]);
    authenticated(app.put(&item), &session)
        .json(json!({"title": "Pier", "media_category_id": category.id, "lang": "de"}))
        .await
        .assert_ok();
    assert_eq!(texts(image, "en").await?.0, "Pier");
    Ok(())
}

#[laravel::test]
async fn a_variant_that_cannot_be_deleted_keeps_no_other_file(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, Role::SU).await?;
    let record = new_article("Lakes").await?;
    let id = added(&app, &session, &gallery("articles", record), jpg("lake.jpg"), "images").await;
    let media = Media::find_or_fail(id).await?;
    media.variant_url(MEDIUM).await;
    let disk = storage::disk("media")?;
    // A directory where the first variant deleted should be: the disk refuses to delete it as a file.
    let stuck = media.variant_path(ADMIN);
    disk.delete(&stuck).await?;
    disk.make_directory(&stuck).await?;

    let error = media.delete_file().await.expect_err("one path stays");

    assert!(format!("{error:#}").contains(&stuck), "{error:#}");
    assert!(!disk.exists(&media.file_name).await?);
    assert!(!disk.exists(&media.variant_path(MEDIUM)).await?);
    Ok(())
}
