use app::models::{AdminUser, Article, ArticleInput, Example, Media};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestRequest;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const CREATE: &str = "/admin-era/create/examples";
const UPLOAD: &str = "/admin-era/media/examples/image_media_id";
const DOC_UPLOAD: &str = "/admin-era/media/examples/doc_media_id";
const PASSWORD: &str = "Str0ng!Passw0rd";
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";

async fn logged_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser {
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
    format!("/admin-era/edit/examples/{id}")
}

async fn send(app: &Application, login: &TestResponse, url: &str, file: Attachment) -> TestResponse {
    app.post(url)
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .header("Accept", "application/json")
        .attach("file", file)
        .await
}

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

const LIST: &str = "/admin-era/list/examples";

fn authenticated(request: TestRequest, login: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
}

#[laravel::test]
async fn the_example_form_saves_localized_text_and_an_optional_url(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let create = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    create
        .component("Admin/Edit")
        .equals("values.is_active", true)
        .equals("values.link", Value::Null);
    let fields = create.prop("fields").and_then(Value::as_array).unwrap();
    let declaration: Vec<_> = fields
        .iter()
        .map(|field| (field["key"].as_str().unwrap(), field["kind"].as_str().unwrap()))
        .collect();
    assert_eq!(
        declaration,
        [
            ("title", "input"),
            ("slug", "clearableInput"),
            ("description", "textarea"),
            ("description_2", "richText"),
            ("image_media_id", "imageUpload"),
            ("doc_media_id", "documentUpload"),
            ("link", "link"),
            ("color", "colour"),
            ("sort", "sort"),
            ("is_active", "checkbox"),
            ("seo_title", "countedText"),
            ("seo_description", "countedText"),
            ("seo_no_index", "switch"),
        ]
    );
    authenticated(app.post(CREATE), &login)
        .from(CREATE)
        .form([("is_active", "1"), ("link", "invalid")])
        .await
        .assert_invalid(&["title", "link"]);
    assert_eq!(Example::query().count().await?, 0);
    let values = json!({
        "title": "Un esempio",
        "is_active": true,
        "description": "Plain\ntext",
        "description_2": "<p>Formatted</p><script>bad()</script>",
        "link": "https://example.com",
        "secondary": {"title": "Secondary title", "seo_title": "Secondary SEO"}
    });
    authenticated(app.post(CREATE), &login)
        .json(&values)
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let response = app
        .get(edit(example.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia();
    response
        .equals("values.slug", "un-esempio")
        .equals("values.link", "https://example.com")
        .equals("values.description", "Plain\ntext")
        .equals("values.description_2", "<p>Formatted</p>")
        .equals("values.secondary.seo_title", "Secondary SEO")
        .equals("pageUrl", Value::Null);
    authenticated(app.post(CREATE), &login)
        .json(&values)
        .await
        .assert_redirect();
    let list = app.get(LIST).with_cookies_from(&login).await.assert_inertia();
    list.component("Admin/Examples/Index")
        .equals("rows.1.slug", "un-esempio-2")
        .equals("rows.1.sort", 1);
    authenticated(app.put(edit(example.id)), &login)
        .json(json!({"title":"Revised","slug":"un-esempio","is_active":false}))
        .await
        .assert_redirect();
    app.get(edit(example.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.slug", "un-esempio")
        .equals("values.title", "Revised")
        .equals("values.link", Value::Null);
    app.get("/en/un-esempio").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn example_routes_require_an_admin_user(app: Application) -> laravel::Result<()> {
    let example = Example::factory().create().await?;
    let delete = format!("{LIST}/{}", example.id);
    for route in [
        app.get(LIST),
        app.get(CREATE),
        app.post(CREATE),
        app.get(edit(example.id)),
        app.put(edit(example.id)),
        app.delete(delete),
    ] {
        route.await.assert_redirect_to(LOGIN);
    }
    assert!(Example::find(example.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn an_example_exclusively_owns_and_removes_its_attachments(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload(&app, &login, "first.png").await;
    let doc = upload_doc(&app, &login).await;
    let values = json!({"title":"Sample","is_active":true,"image_media_id":image,"doc_media_id":doc});
    authenticated(app.post(CREATE), &login)
        .json(&values)
        .await
        .assert_redirect();
    let record = Example::query().first_or_fail().await?;
    app.get(edit(record.id)).with_cookies_from(&login).await.assert_ok();
    let thumb = format!("images/cache/examples/first.png-{image}-admin.jpg");
    disk.assert_exists(&thumb).await;
    authenticated(app.post("/admin-era/create/articles"), &login)
        .json(&values)
        .await
        .assert_invalid(&["image_media_id", "doc_media_id"]);
    let second = upload(&app, &login, "second.png").await;
    let second_doc = upload_doc(&app, &login).await;
    let doc_path = Media::find_or_fail(second_doc).await?.file_name;
    let replaced = json!({"title":"Sample","is_active":true,"image_media_id":second,"doc_media_id":second_doc});
    authenticated(app.put(edit(record.id)), &login)
        .json(&replaced)
        .await
        .assert_redirect();
    disk.assert_missing(&thumb).await;
    disk.assert_missing("images/examples/first.png").await;
    disk.assert_missing("docs/examples/scheda.pdf").await;
    assert!(Media::find(image).await?.is_none() && Media::find(doc).await?.is_none());
    authenticated(app.put(edit(record.id)), &login)
        .json(json!({"title":"Sample","is_active":true}))
        .await
        .assert_redirect();
    disk.assert_missing("images/examples/second.png").await;
    disk.assert_missing(&doc_path).await;
    let third = upload(&app, &login, "third.png").await;
    let third_doc = upload_doc(&app, &login).await;
    let last = json!({"title":"Last","is_active":true,"image_media_id":third,"doc_media_id":third_doc});
    authenticated(app.post("/admin-era/create/articles"), &login)
        .json(&last)
        .await
        .assert_redirect();
    authenticated(app.put(edit(record.id)), &login)
        .json(&last)
        .await
        .assert_invalid(&["image_media_id", "doc_media_id"]);
    let final_image = upload(&app, &login, "final.png").await;
    let final_doc = upload_doc(&app, &login).await;
    let final_path = Media::find_or_fail(final_doc).await?.file_name;
    authenticated(app.put(edit(record.id)), &login)
        .json(json!({"title":"Final","is_active":true,"image_media_id":final_image,"doc_media_id":final_doc}))
        .await
        .assert_redirect();
    authenticated(app.delete(format!("{LIST}/{}", record.id)), &login)
        .await
        .assert_redirect_to(LIST);
    assert!(Example::find(record.id).await?.is_none());
    disk.assert_missing(&final_path).await;
    disk.assert_missing("images/examples/final.png").await;
    disk.assert_exists("images/examples/third.png").await;
    Ok(())
}

#[laravel::test]
async fn deleting_a_referenced_article_keeps_the_example(_app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput {
        title: "Referenced".into(),
        ..Default::default()
    })
    .await?;
    let example = create!(Example {
        article_id: article.id,
        article_2_id: article.id,
        article_3_id: article.id
    })
    .await?;
    laravel::db::table("example_article")
        .insert(laravel::db::values! {example_id:example.id,article_id:article.id})
        .await?;
    article.delete().await?;
    let record = Example::find_or_fail(example.id).await?;
    assert_eq!(
        (record.article_id, record.article_2_id, record.article_3_id),
        (None, None, None)
    );
    assert_eq!(laravel::db::table("example_article").count().await?, 0);
    Ok(())
}
