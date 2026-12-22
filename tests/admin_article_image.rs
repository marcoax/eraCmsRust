use std::io::Cursor;

use app::models::{AdminUser, Article, ArticleInput, Media};
use image::{ImageFormat, RgbImage};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const CREATE: &str = "/admin-era/create/articles";
const UPLOAD: &str = "/admin-era/media/articles/image_media_id";
const DOC_UPLOAD: &str = "/admin-era/media/articles/doc_media_id";
const PASSWORD: &str = "Str0ng!Passw0rd";
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";

async fn logged_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().su() {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await?;

    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await)
}

fn edit(id: u64) -> String {
    format!("/admin-era/edit/articles/{id}")
}

fn absolute(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

async fn send(app: &Application, login: &TestResponse, url: &str, file: Attachment) -> TestResponse {
    app.post(url)
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .header("Accept", "application/json")
        .attach("file", file)
        .await
}

/// Uploads a PNG as the image field of the Article form does, answering with the new media id.
async fn upload(app: &Application, login: &TestResponse, name: &str) -> u64 {
    let response = send(app, login, UPLOAD, Attachment::fake_image(name, 640, 480)).await;
    response.assert_ok();
    response.json()["id"].as_u64().expect("the media id")
}

async fn upload_doc(app: &Application, login: &TestResponse) -> u64 {
    let response = send(
        app,
        login,
        DOC_UPLOAD,
        Attachment::from_data(PDF.to_vec(), "scheda.pdf"),
    )
    .await;
    response.assert_ok();
    response.json()["id"].as_u64().expect("the media id")
}

/// Saves the Article form with this image and document, or without them.
async fn save(
    app: &Application,
    login: &TestResponse,
    url: &str,
    image: Option<u64>,
    doc: Option<u64>,
    put: bool,
) -> TestResponse {
    let request = if put { app.put(url) } else { app.post(url) };
    let mut fields = vec![("title", "Chi siamo".to_owned()), ("is_active", "0".to_owned())];
    if let Some(image) = image {
        fields.push(("image_media_id", image.to_string()));
    }
    if let Some(doc) = doc {
        fields.push(("doc_media_id", doc.to_string()));
    }

    request
        .from(url)
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(fields)
        .await
}

async fn article_with(image: Option<u64>, doc: Option<u64>) -> laravel::Result<Article> {
    Article::compose(ArticleInput {
        title: Some("Chi siamo".into()),
        image_media_id: image,
        doc_media_id: doc,
        ..Default::default()
    })
    .await
}

/// Opens the edit page, which makes the variants of the stored image, answering with its image field.
async fn open_edit(app: &Application, login: &TestResponse, id: u64) -> Value {
    let page = app.get(edit(id)).with_cookies_from(login).await.assert_inertia();
    let fields = page.prop("fields").and_then(Value::as_array).expect("the form fields");
    field(fields, "image_media_id")
}

/// Where the edit page caches the `preset` variant of the stored image `name`.png.
fn variant(name: &str, id: u64, preset: &str) -> String {
    format!("images/cache/articles/{name}.png-{id}-{preset}.jpg")
}

fn field(fields: &[Value], key: &str) -> Value {
    fields
        .iter()
        .find(|field| field["key"] == key)
        .cloned()
        .expect("the field")
}

#[laravel::test]
async fn an_image_is_stored_in_the_articles_images_folder_with_its_size(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    let id = upload(&app, &login, "Foto Èstate.png").await;

    let media = Media::find_or_fail(id).await?;
    assert_eq!(media.collection_name, "images");
    assert_eq!(media.file_name, "images/articles/foto-estate.png");
    assert_eq!(media.file_ext, "png");
    assert_eq!(media.mime_type.as_deref(), Some("image/png"));
    assert_eq!((media.width, media.height), (Some(640), Some(480)));
    assert_eq!(media.url().await?, absolute("/media/images/articles/foto-estate.png"));
    disk.assert_exists("images/articles/foto-estate.png").await;

    Ok(())
}

fn png(width: u32, height: u32, size: usize) -> laravel::Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    RgbImage::new(width, height).write_to(&mut png, ImageFormat::Png)?;
    let mut bytes = png.into_inner();
    bytes.resize(size, 0);
    Ok(bytes)
}

#[laravel::test]
async fn an_image_on_the_limit_is_accepted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    for (section, kilobytes) in [("articles", 2048), ("examples", 1000)] {
        let url = format!("/admin-era/media/{section}/image_media_id");
        for (name, width, height) in [("wide.png", 3000, 1), ("tall.png", 1, 3000)] {
            let bytes = png(width, height, kilobytes * 1024)?;
            let response = send(&app, &login, &url, Attachment::from_data(bytes, name)).await;
            response.assert_ok();
            let media = Media::find_or_fail(response.json()["id"].as_u64().unwrap()).await?;
            assert_eq!(media.size, kilobytes as u64 * 1024);
            assert_eq!((media.width, media.height), (Some(width), Some(height)));
            assert_eq!(media.file_name, format!("images/{section}/{name}"));
            disk.assert_exists(&media.file_name).await;
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_example_image_refuses_what_only_the_article_image_accepts(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let mut jpeg = Cursor::new(Vec::new());
    RgbImage::new(10, 10).write_to(&mut jpeg, ImageFormat::Jpeg)?;
    let jpeg = jpeg.into_inner();
    let over_example = png(10, 10, 1000 * 1024 + 1)?;

    for (file, name) in [
        (Attachment::from_data(jpeg.clone(), "foto.jpg"), "foto.jpg"),
        (Attachment::from_data(over_example.clone(), "grande.png"), "grande.png"),
    ] {
        send(&app, &login, "/admin-era/media/articles/image_media_id", file)
            .await
            .assert_ok();
        disk.assert_exists(&format!("images/articles/{name}")).await;
    }
    for (file, message) in [
        (Attachment::from_data(jpeg, "foto.jpg"), "media.wrongType"),
        (Attachment::from_data(over_example, "grande.png"), "media.tooLarge"),
    ] {
        send(&app, &login, "/admin-era/media/examples/image_media_id", file)
            .await
            .assert_unprocessable()
            .assert_json_path("errors.file.0", message);
    }
    for name in ["foto.jpg", "grande.png"] {
        disk.assert_missing(&format!("images/examples/{name}")).await;
    }
    assert_eq!(Media::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_non_image_a_file_over_2_mb_or_an_image_over_3000_px_is_refused(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let mut too_large = Cursor::new(Vec::new());
    RgbImage::new(10, 10).write_to(&mut too_large, ImageFormat::Png)?;
    let mut too_large = too_large.into_inner();
    too_large.resize(2048 * 1024 + 1, 0);

    for section in ["articles", "examples"] {
        let url = format!("/admin-era/media/{section}/image_media_id");
        for (file, message) in [
            (Attachment::from_data(PDF.to_vec(), "scheda.pdf"), "media.wrongType"),
            (Attachment::from_data(too_large.clone(), "grande.png"), "media.tooLarge"),
            (Attachment::fake_image("larga.png", 3001, 10), "media.tooWide"),
            (Attachment::fake_image("alta.png", 10, 3001), "media.tooWide"),
        ] {
            send(&app, &login, &url, file)
                .await
                .assert_unprocessable()
                .assert_json_path("errors.file.0", message);
        }
        for name in ["scheda.pdf", "grande.png", "larga.png", "alta.png"] {
            disk.assert_missing(&format!("images/{section}/{name}")).await;
        }
    }
    assert_eq!(Media::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_image_field_sits_between_link_and_document(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let article = article_with(Some(image), None).await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.image_media_id", Value::Null)
        .satisfies("fields", |fields: Vec<Value>| {
            let keys: Vec<&str> = fields.iter().map(|field| field["key"].as_str().unwrap()).collect();
            let link = keys.iter().position(|key| *key == "link").unwrap();
            keys[link + 1..link + 3] == ["image_media_id", "doc_media_id"]
                && field(&fields, "image_media_id")
                    == json!({
                        "key": "image_media_id",
                        "kind": "imageUpload",
                        "label": "field.image",
                        "required": false,
                        "perLocale": false,
                        "width": null,
                        "modalWidth": null,
                        "rowItem": null,
                        "tab": "content",
                        "uploadUrl": absolute(UPLOAD),
                        "accept": ["image/jpeg", "image/png", "image/gif", "image/webp"],
                        "extensions": ["jpeg", "jpg", "png", "gif", "webp"],
                        "maxKilobytes": 2048,
                        "maxDimension": 3000,
                        "stored": null,
                    })
        });

    app.get(edit(article.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.image_media_id", image)
        .satisfies("fields", |fields: Vec<Value>| {
            field(&fields, "image_media_id")["stored"]
                == json!({
                    "name": "foto.png",
                    "url": absolute(&format!("/media/{}", variant("foto", image, "medium"))),
                    "thumbnail": absolute(&format!("/media/{}", variant("foto", image, "admin"))),
                })
        });

    Ok(())
}

#[laravel::test]
async fn saving_the_form_stores_the_uploaded_image(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let doc = upload_doc(&app, &login).await;

    save(&app, &login, CREATE, Some(image), Some(doc), false)
        .await
        .assert_redirect();

    let article = Article::query().first().await?.expect("the Article was created");
    assert_eq!(article.image_media_id, Some(image));
    assert_eq!(article.doc_media_id, Some(doc));

    Ok(())
}

#[laravel::test]
async fn replacing_or_removing_the_image_deletes_the_old_row_and_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let old = upload(&app, &login, "vecchia.png").await;
    let doc = upload_doc(&app, &login).await;
    let article = article_with(Some(old), Some(doc)).await?;
    open_edit(&app, &login, article.id).await;
    disk.assert_exists(&variant("vecchia", old, "admin")).await;
    let new = upload(&app, &login, "nuova.png").await;

    save(&app, &login, &edit(article.id), Some(new), Some(doc), true)
        .await
        .assert_redirect();

    assert_eq!(Article::find_or_fail(article.id).await?.image_media_id, Some(new));
    assert!(Media::find(old).await?.is_none());
    disk.assert_missing("images/articles/vecchia.png").await;
    disk.assert_missing(&variant("vecchia", old, "admin")).await;
    disk.assert_missing(&variant("vecchia", old, "medium")).await;
    disk.assert_exists("images/articles/nuova.png").await;
    open_edit(&app, &login, article.id).await;

    save(&app, &login, &edit(article.id), None, Some(doc), true)
        .await
        .assert_redirect();

    let article = Article::find_or_fail(article.id).await?;
    assert_eq!((article.image_media_id, article.doc_media_id), (None, Some(doc)));
    assert!(Media::find(new).await?.is_none());
    disk.assert_missing("images/articles/nuova.png").await;
    disk.assert_missing(&variant("nuova", new, "admin")).await;
    disk.assert_missing(&variant("nuova", new, "medium")).await;
    disk.assert_exists("docs/articles/scheda.pdf").await;

    Ok(())
}

#[laravel::test]
async fn a_missing_document_or_already_used_image_is_refused(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let used = upload(&app, &login, "foto.png").await;
    let owner = article_with(Some(used), None).await?;
    let article = article_with(None, None).await?;
    let doc = upload_doc(&app, &login).await;

    for (image, message) in [(999, "media.missing"), (doc, "media.missing"), (used, "media.taken")] {
        save(&app, &login, &edit(article.id), Some(image), None, true)
            .await
            .assert_redirect_to(edit(article.id));
        app.get(edit(article.id))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("errors.image_media_id", message);
    }

    assert_eq!(Article::find_or_fail(article.id).await?.image_media_id, None);
    assert_eq!(Article::find_or_fail(owner.id).await?.image_media_id, Some(used));

    Ok(())
}

#[laravel::test]
async fn changing_the_article_title_then_sort_keeps_both_media_references(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let doc = upload_doc(&app, &login).await;
    let article = article_with(Some(image), Some(doc)).await?;
    let url = edit(article.id);
    let list = "/admin-era/list/articles";
    let token = login.cookie("XSRF-TOKEN").unwrap();

    app.put(&url)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", token.clone())
        .json(json!({"title":"About us", "is_active":false, "image_media_id":image, "doc_media_id":doc}))
        .await
        .assert_redirect_to(&url);
    let saved = Article::find_or_fail(article.id).await?;
    assert_eq!((saved.image_media_id, saved.doc_media_id), (Some(image), Some(doc)));

    app.patch(format!("{list}/{}", article.id))
        .from(list)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", token)
        .form([("sort", "17")])
        .await
        .assert_redirect_to(list);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.sort", 17)
        .equals("values.title", "About us")
        .equals("values.image_media_id", image)
        .equals("values.doc_media_id", doc);
    Ok(())
}

#[laravel::test]
async fn deleting_the_article_deletes_its_image_and_document(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let doc = upload_doc(&app, &login).await;
    let article = article_with(Some(image), Some(doc)).await?;
    open_edit(&app, &login, article.id).await;
    disk.assert_exists(&variant("foto", image, "medium")).await;

    app.delete(format!("/admin-era/list/articles/{}", article.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .await
        .assert_redirect();

    assert_eq!(Media::query().count().await?, 0);
    disk.assert_missing("images/articles/foto.png").await;
    disk.assert_missing(&variant("foto", image, "admin")).await;
    disk.assert_missing(&variant("foto", image, "medium")).await;
    disk.assert_missing("docs/articles/scheda.pdf").await;

    Ok(())
}

#[laravel::test]
async fn the_edit_page_makes_the_variants_once_and_reuses_them(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let article = article_with(Some(image), None).await?;
    disk.assert_missing(&variant("foto", image, "admin")).await;

    open_edit(&app, &login, article.id).await;
    disk.assert_exists(&variant("foto", image, "admin")).await;
    disk.assert_exists(&variant("foto", image, "medium")).await;

    let cached = b"the variant made before";
    for preset in ["admin", "medium"] {
        storage::disk("media")?
            .put(&variant("foto", image, preset), cached.as_slice())
            .await?;
    }
    open_edit(&app, &login, article.id).await;
    for preset in ["admin", "medium"] {
        disk.assert_contents(&variant("foto", image, preset), cached).await;
    }

    Ok(())
}

#[laravel::test]
async fn a_broken_image_has_no_preview_link(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let article = article_with(Some(image), None).await?;
    storage::disk("media")?
        .put("images/articles/foto.png", b"no longer a picture".as_slice())
        .await?;

    let field = open_edit(&app, &login, article.id).await;

    assert_eq!(
        field["stored"],
        json!({ "name": "foto.png", "url": null, "thumbnail": null })
    );
    disk.assert_missing(&variant("foto", image, "admin")).await;

    Ok(())
}

#[laravel::test]
async fn a_variant_that_cannot_be_cached_has_no_preview_link(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "foto.png").await;
    let article = article_with(Some(image), None).await?;
    storage::disk("media")?
        .put("images/cache", b"a file where the cache folder goes".as_slice())
        .await?;

    let field = open_edit(&app, &login, article.id).await;

    assert_eq!(
        field["stored"],
        json!({ "name": "foto.png", "url": null, "thumbnail": null })
    );

    Ok(())
}

#[laravel::test]
async fn a_new_upload_with_a_deleted_image_name_never_shows_its_leftover_variant(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let old = upload(&app, &login, "foto.png").await;
    let article = article_with(Some(old), None).await?;
    let leftover = b"a variant written after its image was deleted";
    save(&app, &login, &edit(article.id), None, None, true)
        .await
        .assert_redirect();
    storage::disk("media")?
        .put(&variant("foto", old, "admin"), leftover.as_slice())
        .await?;

    let new = upload(&app, &login, "foto.png").await;
    save(&app, &login, &edit(article.id), Some(new), None, true)
        .await
        .assert_redirect();
    assert_eq!(Media::find_or_fail(new).await?.file_name, "images/articles/foto.png");
    let field = open_edit(&app, &login, article.id).await;

    assert_eq!(
        field["stored"]["thumbnail"],
        absolute(&format!("/media/{}", variant("foto", new, "admin")))
    );
    assert_ne!(disk.get(&variant("foto", new, "admin")).await?, leftover.to_vec());

    Ok(())
}

#[laravel::test]
async fn a_failed_text_write_saves_nothing_of_the_article_and_keeps_its_media(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let old = upload(&app, &login, "vecchia.png").await;
    let new = upload(&app, &login, "nuova.png").await;
    let article = article_with(Some(old), None).await?;
    db::query!("ALTER TABLE article_translations ADD CONSTRAINT no_italian_text CHECK (locale <> 'it')")
        .statement()
        .await?;

    for request in [app.post(CREATE), app.put(edit(article.id))] {
        request
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .json(json!({
                "title": "Changed",
                "is_active": true,
                "image_media_id": new,
                "secondary": { "title": "Cambiato" },
            }))
            .await
            .assert_status(500);
    }

    app.assert_database_count("articles", 1).await;
    app.assert_database_count("article_translations", 1).await;
    let kept = Article::with_translation().find_or_fail(article.id).await?;
    assert_eq!(
        (kept.translation.title.as_str(), kept.is_active, kept.image_media_id),
        ("Chi siamo", false, Some(old))
    );
    disk.assert_exists(&Media::find_or_fail(old).await?.file_name).await;

    Ok(())
}

#[laravel::test]
async fn articles_store_each_supported_image_format_and_examples_png(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    for (format, extension) in [
        (ImageFormat::Jpeg, "jpg"),
        (ImageFormat::Png, "png"),
        (ImageFormat::Gif, "gif"),
        (ImageFormat::WebP, "webp"),
    ] {
        let mut bytes = Cursor::new(Vec::new());
        RgbImage::new(10, 10).write_to(&mut bytes, format)?;
        let bytes = bytes.into_inner();
        let sections: &[&str] = if extension == "png" {
            &["articles", "examples"]
        } else {
            &["articles"]
        };
        for section in sections {
            let url = format!("/admin-era/media/{section}/image_media_id");
            let name = format!("sample.{extension}");
            let response = send(&app, &login, &url, Attachment::from_data(bytes.clone(), name.clone())).await;
            response.assert_ok();
            let media = Media::find_or_fail(response.json()["id"].as_u64().unwrap()).await?;
            assert_eq!(media.collection_name, "images");
            assert_eq!(media.file_name, format!("images/{section}/{name}"));
            disk.assert_contents(&media.file_name, &bytes).await;
        }
    }
    Ok(())
}
