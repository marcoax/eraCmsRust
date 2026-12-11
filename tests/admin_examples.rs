use app::models::{AdminUser, Article, ArticleInput, Example, ExampleInput, ExampleTextInput, Media};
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
    list.component("Admin/List")
        .equals("rows.1.cells.2.column", "slug")
        .equals("rows.1.cells.2.value", "un-esempio-2")
        .equals("rows.1.cells.4.column", "sort")
        .equals("rows.1.cells.4.value", 1);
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
        .from(&format!("{LIST}?page=2"))
        .await
        .assert_redirect_to(format!("{LIST}?page=2"));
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

/// An Example with its text in the Secondary Locale as well.
async fn bilingual() -> laravel::Result<Example> {
    Example::save_form(
        None,
        ExampleInput {
            title: "About us".into(),
            secondary: Some(ExampleTextInput {
                title: Some("Chi siamo".into()),
                description: Some("Testo".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
    )
    .await
}

/// What the form posts with the Secondary Locale panel as given.
fn with_secondary_panel(panel: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    let mut input = vec![("title", "About us".to_owned()), ("is_active", "1".to_owned())];
    input.extend(panel.iter().map(|(name, value)| (*name, (*value).to_owned())));
    input
}

const EMPTY_SECONDARY_PANEL: [(&str, &str); 7] = [
    ("secondary[title]", ""),
    ("secondary[slug]", ""),
    ("secondary[description]", ""),
    ("secondary[description_2]", ""),
    ("secondary[seo_title]", ""),
    ("secondary[seo_description]", ""),
    ("secondary[seo_no_index]", "0"),
];

#[laravel::test]
async fn an_update_without_the_secondary_locale_panel_keeps_the_secondary_text(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = bilingual().await?;

    authenticated(app.put(edit(example.id)), &login)
        .from(&edit(example.id))
        .form(with_secondary_panel(&[]))
        .await
        .assert_redirect();

    let kept = example.translation_in("it").await?.expect("Secondary Locale text kept");
    assert_eq!(kept.title, "Chi siamo");
    assert_eq!(kept.description.as_deref(), Some("Testo"));
    Ok(())
}

#[laravel::test]
async fn an_empty_secondary_locale_panel_removes_the_secondary_text_and_creates_none(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = bilingual().await?;

    authenticated(app.put(edit(example.id)), &login)
        .from(&edit(example.id))
        .form(with_secondary_panel(&EMPTY_SECONDARY_PANEL))
        .await
        .assert_redirect();
    assert!(example.translation_in("it").await?.is_none());
    assert!(example.translation_in("en").await?.is_some());

    authenticated(app.post(CREATE), &login)
        .from(CREATE)
        .form(with_secondary_panel(&EMPTY_SECONDARY_PANEL))
        .await
        .assert_redirect();
    app.assert_database_count("example_translations", 2).await;
    Ok(())
}

#[laravel::test]
async fn a_secondary_locale_panel_with_content_but_no_title_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = bilingual().await?;
    let mut description_only = EMPTY_SECONDARY_PANEL;
    description_only[2] = ("secondary[description]", "Solo il testo");
    let mut exclusion_only = EMPTY_SECONDARY_PANEL;
    exclusion_only[6] = ("secondary[seo_no_index]", "1");

    for (panel, error) in [
        (description_only, "secondary.title"),
        (exclusion_only, "secondary.seo_no_index"),
    ] {
        for (url, request) in [
            (CREATE.to_owned(), app.post(CREATE)),
            (edit(example.id), app.put(edit(example.id))),
        ] {
            authenticated(request, &login)
                .from(&url)
                .form(with_secondary_panel(&panel))
                .await
                .assert_redirect_back_with_errors(&[error]);
        }
    }

    assert_eq!(Example::query().count().await?, 1);
    let kept = example.translation_in("it").await?.expect("Secondary Locale text kept");
    assert_eq!(kept.description.as_deref(), Some("Testo"));
    Ok(())
}

#[laravel::test]
async fn the_rich_text_is_sanitized_on_create_and_update_in_both_locales(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let panel = [
        ("description_2", "<p>Primary</p><script>bad()</script>"),
        ("secondary[title]", "Chi siamo"),
        ("secondary[description_2]", "<p onclick=\"steal()\">Secondary</p>"),
    ];

    authenticated(app.post(CREATE), &login)
        .from(CREATE)
        .form(with_secondary_panel(&panel))
        .await
        .assert_redirect();
    let created = Example::query().first_or_fail().await?;
    let example = bilingual().await?;
    authenticated(app.put(edit(example.id)), &login)
        .from(&edit(example.id))
        .form(with_secondary_panel(&panel))
        .await
        .assert_redirect();

    for example in [created, example] {
        let primary = example.translation_in("en").await?.expect("Primary Locale text");
        let secondary = example.translation_in("it").await?.expect("Secondary Locale text");
        assert_eq!(primary.description_2.as_deref(), Some("<p>Primary</p>"));
        assert_eq!(secondary.description_2.as_deref(), Some("<p>Secondary</p>"));
    }
    Ok(())
}

fn single_website_locale() -> Application {
    app::testing::configure().with_env("WEBSITE_LOCALES", "en").create()
}

#[laravel::test(app = single_website_locale)]
async fn with_a_single_website_locale_the_example_form_has_no_secondary_locale_panel(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = Example::factory().create().await?;

    for page in [CREATE.to_owned(), edit(example.id)] {
        app.get(page)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("locales", json!(["en"]))
            .missing("values.secondary");
    }
    Ok(())
}
