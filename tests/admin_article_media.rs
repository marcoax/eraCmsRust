use app::admin_form::AdminSection;
use app::admin_list::{ActionAvailability, Actions, ListSection};
use app::config::admin_list::ARTICLES;
use app::field_spec::{Field, FieldSpec};
use app::models::{AdminUser, Article, ArticleInput, Media, UploadField};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const CREATE: &str = "/admin-era/create/articles";
const UPLOAD: &str = "/admin-era/media/articles/doc_media_id";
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

/// Uploads a pdf as the document field of the Article form does, answering with the new media id.
async fn upload(app: &Application, login: &TestResponse, name: &str) -> u64 {
    let response = send(app, login, UPLOAD, Attachment::from_data(PDF.to_vec(), name)).await;
    response.assert_ok();
    response.json()["id"].as_u64().expect("the media id")
}

/// Saves the Article form with this document, or without one.
async fn save(app: &Application, login: &TestResponse, url: &str, doc: Option<u64>, put: bool) -> TestResponse {
    let request = if put { app.put(url) } else { app.post(url) };
    let mut fields = vec![("title", "Chi siamo".to_owned()), ("is_active", "0".to_owned())];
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

async fn article_with(doc: Option<u64>) -> laravel::Result<Article> {
    Article::compose(ArticleInput {
        title: "Chi siamo".into(),
        doc_media_id: doc,
        ..Default::default()
    })
    .await
}

async fn media_count() -> laravel::Result<u64> {
    Media::query().count().await
}

async fn path_of(id: u64) -> laravel::Result<String> {
    Ok(Media::find_or_fail(id).await?.file_name)
}

fn doc_field(fields: &[Value]) -> Value {
    fields
        .iter()
        .find(|field| field["key"] == "doc_media_id")
        .cloned()
        .expect("the document field")
}

#[laravel::test]
async fn a_guest_or_a_request_without_csrf_token_cannot_upload(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    app.post(UPLOAD)
        .attach("file", Attachment::from_data(PDF.to_vec(), "scheda.pdf"))
        .await
        .assert_redirect_to(LOGIN);
    app.post(UPLOAD)
        .with_cookies_from(&login)
        .header("sec-fetch-site", "same-origin")
        .attach("file", Attachment::from_data(PDF.to_vec(), "scheda.pdf"))
        .await
        .assert_forbidden();

    assert_eq!(media_count().await?, 0);
    disk.assert_missing("docs/articles/scheda.pdf").await;

    Ok(())
}

#[laravel::test]
async fn a_pdf_is_stored_under_its_slug_in_the_articles_folder(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    let id = upload(&app, &login, "Scheda Tècnica.pdf").await;

    let media = Media::find_or_fail(id).await?;
    assert_eq!(media.collection_name, "docs");
    assert_eq!(media.disk, "media");
    assert_eq!(media.file_name, "docs/articles/scheda-tecnica.pdf");
    assert_eq!(media.file_ext, "pdf");
    assert_eq!(media.size, PDF.len() as u64);
    assert_eq!(media.mime_type.as_deref(), Some("application/pdf"));
    assert_eq!(media.original_name, "Scheda Tècnica.pdf");
    assert_eq!(media.url().await?, absolute("/media/docs/articles/scheda-tecnica.pdf"));
    disk.assert_contents("docs/articles/scheda-tecnica.pdf", PDF).await;

    Ok(())
}

#[laravel::test]
async fn a_name_already_taken_gets_a_random_five_digit_prefix(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    let first = upload(&app, &login, "scheda.pdf").await;
    let second = upload(&app, &login, "scheda.pdf").await;

    assert_eq!(path_of(first).await?, "docs/articles/scheda.pdf");
    let second = path_of(second).await?;
    let prefix = second
        .strip_prefix("docs/articles/")
        .and_then(|name| name.strip_suffix("-scheda.pdf"))
        .expect("a prefixed name");
    assert!(
        prefix.len() == 5 && prefix.bytes().all(|byte| byte.is_ascii_digit()),
        "{second}"
    );
    disk.assert_exists(&second).await;

    Ok(())
}

#[laravel::test]
async fn simultaneous_uploads_with_the_same_name_keep_their_own_contents(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let other = [PDF, b"second document"].concat();
    let (first, second) = tokio::join!(
        send(&app, &login, UPLOAD, Attachment::from_data(PDF.to_vec(), "scheda.pdf")),
        send(&app, &login, UPLOAD, Attachment::from_data(other.clone(), "scheda.pdf")),
    );
    first.assert_ok();
    second.assert_ok();
    let first = path_of(first.json()["id"].as_u64().unwrap()).await?;
    let second = path_of(second.json()["id"].as_u64().unwrap()).await?;
    assert_ne!(first, second);
    disk.assert_contents(&first, PDF).await;
    disk.assert_contents(&second, &other).await;
    Ok(())
}

#[laravel::test]
async fn a_media_row_keeps_its_name_reserved_when_its_file_is_missing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let original = path_of(upload(&app, &login, "scheda.pdf").await).await?;
    storage::disk("media")?.delete(&original).await?;

    let next = path_of(upload(&app, &login, "scheda.pdf").await).await?;
    assert_ne!(original, next);
    disk.assert_missing(&original).await;
    disk.assert_contents(&next, PDF).await;
    Ok(())
}

#[laravel::test]
async fn a_long_name_is_cut_to_fit_the_media_columns(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let name = format!("{}.pdf", "è".repeat(300));

    let first = upload(&app, &login, &name).await;
    let second = upload(&app, &login, &name).await;

    let first = Media::find_or_fail(first).await?;
    assert_eq!(first.original_name.chars().count(), 255);
    assert!(first.original_name.starts_with("èèè"));
    for media in [&first, &Media::find_or_fail(second).await?] {
        assert!(media.file_name.len() <= 255, "{}", media.file_name);
        assert!(media.file_name.ends_with("eee.pdf"), "{}", media.file_name);
        disk.assert_exists(&media.file_name).await;
    }

    Ok(())
}

#[laravel::test]
async fn the_extension_comes_from_the_content(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;

    let id = upload(&app, &login, "scheda.PDF.txt").await;

    assert_eq!(path_of(id).await?, "docs/articles/schedapdf.pdf");

    Ok(())
}

#[laravel::test]
async fn document_fields_refuse_image_content_even_with_a_pdf_name(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(10, 10).write_to(&mut png, image::ImageFormat::Png)?;
    for section in ["articles", "examples"] {
        let url = format!("/admin-era/media/{section}/doc_media_id");
        for name in ["foto.png", "foto.pdf"] {
            send(&app, &login, &url, Attachment::from_data(png.get_ref().clone(), name))
                .await
                .assert_unprocessable()
                .assert_json_path("errors.file.0", "media.wrongType");
        }
        disk.assert_missing(&format!("docs/{section}/foto.png")).await;
        disk.assert_missing(&format!("docs/{section}/foto.pdf")).await;
    }
    assert_eq!(media_count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_unknown_section_or_a_field_without_upload_is_refused(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    for url in [
        "/admin-era/media/unknown/doc_media_id",
        "/admin-era/media/articles/title",
        "/admin-era/media/articles/unknown",
    ] {
        send(&app, &login, url, Attachment::from_data(PDF.to_vec(), "scheda.pdf"))
            .await
            .assert_not_found();
    }
    disk.assert_missing("docs/unknown/scheda.pdf").await;
    disk.assert_missing("docs/articles/scheda.pdf").await;

    assert_eq!(media_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_create_and_edit_pages_draw_the_document_field(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let doc = upload(&app, &login, "scheda.pdf").await;
    let article = article_with(Some(doc)).await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.doc_media_id", Value::Null)
        .satisfies("fields", |fields: Vec<Value>| {
            doc_field(&fields)
                == json!({
                    "key": "doc_media_id",
                    "kind": "documentUpload",
                    "label": "field.doc",
                    "required": false,
                    "perLocale": false,
                    "width": null,
                    "modalWidth": null,
                    "rowItem": null,
                    "tab": "content",
                    "uploadUrl": absolute(UPLOAD),
                    "accept": ["application/pdf", "application/zip", "application/x-zip-compressed", "application/msword"],
                    "extensions": ["pdf", "zip", "doc"],
                    "maxKilobytes": 2048,
                    "maxDimension": null,
                    "stored": null,
                })
        });

    app.get(edit(article.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.doc_media_id", doc)
        .satisfies("fields", |fields: Vec<Value>| {
            let field = doc_field(&fields);
            field["uploadUrl"] == absolute(UPLOAD)
                && field["stored"]
                    == json!({
                        "name": "scheda.pdf",
                        "url": absolute("/media/docs/articles/scheda.pdf"),
                        "thumbnail": null,
                    })
        });

    Ok(())
}

#[laravel::test]
async fn saving_the_form_stores_the_uploaded_document(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;

    let created = upload(&app, &login, "scheda.pdf").await;
    save(&app, &login, CREATE, Some(created), false).await.assert_redirect();
    let article = Article::query().first().await?.expect("the Article was created");
    assert_eq!(article.doc_media_id, Some(created));

    let blank = article_with(None).await?;
    let updated = upload(&app, &login, "listino.pdf").await;
    save(&app, &login, &edit(blank.id), Some(updated), true)
        .await
        .assert_redirect();
    assert_eq!(Article::find_or_fail(blank.id).await?.doc_media_id, Some(updated));

    Ok(())
}

#[laravel::test]
async fn saving_again_with_the_same_document_keeps_it(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let doc = upload(&app, &login, "scheda.pdf").await;
    let article = article_with(Some(doc)).await?;

    save(&app, &login, &edit(article.id), Some(doc), true)
        .await
        .assert_redirect();

    assert_eq!(Article::find_or_fail(article.id).await?.doc_media_id, Some(doc));
    disk.assert_exists("docs/articles/scheda.pdf").await;

    Ok(())
}

#[laravel::test]
async fn replacing_the_document_deletes_the_old_row_and_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let old = upload(&app, &login, "scheda.pdf").await;
    let article = article_with(Some(old)).await?;
    let new = upload(&app, &login, "listino.pdf").await;

    save(&app, &login, &edit(article.id), Some(new), true)
        .await
        .assert_redirect();

    assert_eq!(Article::find_or_fail(article.id).await?.doc_media_id, Some(new));
    assert!(Media::find(old).await?.is_none());
    disk.assert_missing("docs/articles/scheda.pdf").await;
    disk.assert_exists("docs/articles/listino.pdf").await;

    Ok(())
}

#[laravel::test]
async fn removing_the_document_clears_the_field_and_deletes_row_and_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let doc = upload(&app, &login, "scheda.pdf").await;
    let article = article_with(Some(doc)).await?;

    save(&app, &login, &edit(article.id), None, true)
        .await
        .assert_redirect();

    assert_eq!(Article::find_or_fail(article.id).await?.doc_media_id, None);
    assert_eq!(media_count().await?, 0);
    disk.assert_missing("docs/articles/scheda.pdf").await;

    Ok(())
}

#[laravel::test]
async fn a_missing_foreign_or_already_used_document_is_refused(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let used = upload(&app, &login, "scheda.pdf").await;
    let owner = article_with(Some(used)).await?;
    let article = article_with(None).await?;
    let image = create!(Media {
        collection_name: "images",
        disk: "media",
        file_name: "images/articles/foto.jpg",
        file_ext: "jpg",
        size: 10_u64,
        original_name: "foto.jpg",
    })
    .await?;

    for (doc, message) in [
        (999, "media.missing"),
        (image.id, "media.missing"),
        (used, "media.taken"),
    ] {
        save(&app, &login, &edit(article.id), Some(doc), true)
            .await
            .assert_redirect_to(edit(article.id));
        save(&app, &login, CREATE, Some(doc), false)
            .await
            .assert_redirect_to(CREATE);
        app.get(CREATE)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("errors.doc_media_id", message);
    }

    assert_eq!(Article::find_or_fail(article.id).await?.doc_media_id, None);
    assert_eq!(Article::find_or_fail(owner.id).await?.doc_media_id, Some(used));
    assert_eq!(Article::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn deleting_the_article_deletes_its_document(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let doc = upload(&app, &login, "scheda.pdf").await;
    let other = upload(&app, &login, "listino.pdf").await;
    let article = article_with(Some(doc)).await?;
    article_with(Some(other)).await?;

    app.delete(format!("/admin-era/list/articles/{}", article.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .await
        .assert_redirect();

    assert!(Article::find(article.id).await?.is_none());
    assert!(Media::find(doc).await?.is_none());
    disk.assert_missing("docs/articles/scheda.pdf").await;
    assert!(Media::find(other).await?.is_some());
    disk.assert_exists("docs/articles/listino.pdf").await;

    Ok(())
}

const CREATE_DISABLED: ListSection = ListSection {
    actions: Actions {
        create: ActionAvailability::Disabled,
        ..ARTICLES.actions
    },
    ..ARTICLES
};

const EDIT_DISABLED: ListSection = ListSection {
    actions: Actions {
        edit: ActionAvailability::Disabled,
        ..ARTICLES.actions
    },
    ..ARTICLES
};

const FORM_DISABLED: ListSection = ListSection {
    actions: Actions {
        edit: ActionAvailability::Disabled,
        ..CREATE_DISABLED.actions
    },
    ..ARTICLES
};

fn create_disabled() -> Application {
    app::testing::with_sections(&[&CREATE_DISABLED]).create()
}

fn edit_disabled() -> Application {
    app::testing::with_sections(&[&EDIT_DISABLED]).create()
}

fn form_disabled() -> Application {
    app::testing::with_sections(&[&FORM_DISABLED]).create()
}

#[laravel::test(app = form_disabled)]
async fn upload_is_refused_even_to_su_when_create_and_edit_are_disabled(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;

    send(&app, &login, UPLOAD, Attachment::from_data(PDF.to_vec(), "scheda.pdf"))
        .await
        .assert_forbidden();

    assert_eq!(media_count().await?, 0);
    disk.assert_missing("docs/articles/scheda.pdf").await;

    Ok(())
}

#[laravel::test(app = create_disabled)]
async fn upload_is_allowed_when_only_edit_is_enabled(app: Application) -> laravel::Result<()> {
    assert_upload_is_stored(&app).await
}

#[laravel::test(app = edit_disabled)]
async fn upload_is_allowed_when_only_create_is_enabled(app: Application) -> laravel::Result<()> {
    assert_upload_is_stored(&app).await
}

async fn assert_upload_is_stored(app: &Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(app).await?;

    send(app, &login, UPLOAD, Attachment::from_data(PDF.to_vec(), "scheda.pdf"))
        .await
        .assert_ok();

    assert_eq!(media_count().await?, 1);

    Ok(())
}

async fn assert_document_upload(app: &Application, section: &str, name: &str, bytes: &[u8]) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(app).await?;
    let url = format!("/admin-era/media/{section}/doc_media_id");
    let response = send(
        app,
        &login,
        &url,
        Attachment::from_data(bytes.to_vec(), name.to_owned()),
    )
    .await;
    response.assert_ok();
    let media = Media::find_or_fail(response.json()["id"].as_u64().unwrap()).await?;
    assert_eq!(media.collection_name, "docs");
    assert_eq!(media.file_name, format!("docs/{section}/{name}"));
    if name.ends_with(".doc") {
        assert_eq!(media.file_ext, "doc");
        assert_eq!(media.mime_type.as_deref(), Some("application/msword"));
    }
    disk.assert_contents(&media.file_name, bytes).await;
    Ok(())
}

#[laravel::test]
async fn articles_accept_zip_documents(app: Application) -> laravel::Result<()> {
    assert_document_upload(&app, "articles", "sample.zip", include_bytes!("fixtures/upload.zip")).await
}

#[laravel::test]
async fn a_truncated_word_document_is_refused(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let header = &include_bytes!("fixtures/upload.doc")[..8192];
    send(
        &app,
        &login,
        "/admin-era/media/articles/doc_media_id",
        Attachment::from_data(header.to_vec(), "sample.doc"),
    )
    .await
    .assert_unprocessable()
    .assert_json_path("errors.file.0", "media.wrongType");
    assert_eq!(media_count().await?, 0);
    disk.assert_missing("docs/articles/sample.doc").await;
    Ok(())
}

#[laravel::test]
async fn articles_accept_doc_documents(app: Application) -> laravel::Result<()> {
    assert_document_upload(&app, "articles", "sample.doc", include_bytes!("fixtures/upload.doc")).await
}

#[laravel::test]
async fn examples_accept_pdf_documents(app: Application) -> laravel::Result<()> {
    assert_document_upload(&app, "examples", "sample.pdf", PDF).await
}

#[laravel::test]
async fn examples_refuse_zip_and_doc_documents(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    for (name, bytes) in [
        ("sample.zip", &include_bytes!("fixtures/upload.zip")[..]),
        ("sample.doc", &include_bytes!("fixtures/upload.doc")[..]),
    ] {
        send(
            &app,
            &login,
            "/admin-era/media/examples/doc_media_id",
            Attachment::from_data(bytes.to_vec(), name),
        )
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.wrongType");
        disk.assert_missing(&format!("docs/examples/{name}")).await;
    }
    assert_eq!(media_count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn documents_accept_exactly_2048_kib_and_reject_one_more_byte(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let mut pdf = PDF.to_vec();
    pdf.resize(2048 * 1024, b' ');
    for section in ["articles", "examples"] {
        let url = format!("/admin-era/media/{section}/doc_media_id");
        let response = send(&app, &login, &url, Attachment::from_data(pdf.clone(), "limit.pdf")).await;
        response.assert_ok();
        let media = Media::find_or_fail(response.json()["id"].as_u64().unwrap()).await?;
        assert_eq!(media.size, 2048 * 1024);
        assert_eq!(media.file_name, format!("docs/{section}/limit.pdf"));
        disk.assert_contents(&media.file_name, &pdf).await;

        let mut oversized = pdf.clone();
        oversized.push(b' ');
        send(&app, &login, &url, Attachment::from_data(oversized, "over.pdf"))
            .await
            .assert_unprocessable()
            .assert_json_path("errors.file.0", "media.tooLarge");
        disk.assert_missing(&format!("docs/{section}/over.pdf")).await;
    }
    assert_eq!(media_count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn an_oversized_word_document_is_refused_as_too_large(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let mut doc = include_bytes!("fixtures/upload.doc").to_vec();
    doc.resize(2048 * 1024 + 1, 0);
    send(&app, &login, UPLOAD, Attachment::from_data(doc, "big.doc".to_owned()))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.tooLarge");
    disk.assert_missing("docs/articles/big.doc").await;
    assert_eq!(media_count().await?, 0);
    Ok(())
}

/// Only `su` may read the document field: the form page of anyone else must not show its stored file.
const SU_DOCUMENT: ListSection = {
    let mut section = ARTICLES;
    section.routes.field_spec = || {
        FieldSpec::translated(Article::SECTION, Article::TRANSLATED_ATTRIBUTES)
            .add(Field::upload("doc_media_id", UploadField::document))
            .readable_by(AdminUser::is_su)
    };
    section
};

fn su_document() -> Application {
    app::testing::with_sections(&[&SU_DOCUMENT]).create()
}

#[laravel::test(app = su_document)]
async fn an_unreadable_upload_hides_its_stored_file_preview(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let su = logged_in(&app).await?;
    let doc = upload(&app, &su, "riservato.pdf").await;
    let url = edit(article_with(Some(doc)).await?.id);
    create!(AdminUser::factory().role("admin") { email: "admin@example.com", password: PASSWORD }).await?;
    let admin = app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "admin@example.com"), ("password", PASSWORD)])
        .await;

    app.get(&url)
        .with_cookies_from(&su)
        .await
        .assert_inertia()
        .equals("values.doc_media_id", doc)
        .satisfies("fields", |fields: Vec<Value>| {
            doc_field(&fields)["stored"]["name"] == "riservato.pdf"
        });
    let page = app.get(&url).with_cookies_from(&admin).await;
    assert!(!page.text().contains("riservato.pdf"), "{}", page.text());
    page.assert_inertia()
        .missing("values.doc_media_id")
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().all(|field| field["key"] != "doc_media_id")
        });
    Ok(())
}
