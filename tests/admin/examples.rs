use std::sync::{Arc, Mutex};

use crate::common::{PDF, authenticated, italian_superuser as logged_in, single_website_locale, upload_media};
use app::models::{
    Article, ArticleInput, ArticleTextInput, Example, ExampleInput, ExampleTextInput, Media, Setting, sent,
};
use laravel::db;
use laravel::event::Event;
use laravel::http::client::Attachment;
use laravel::model::{Updated, create, update};
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::validation::Sometimes::Present;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const CREATE: &str = "/admin-era/create/examples";
const UPLOAD: &str = "/admin-era/media/examples/image_media_id";
const DOC_UPLOAD: &str = "/admin-era/media/examples/doc_media_id";

fn bilingual_form(title: &str, article_id: u64, mut fields: Value) -> Value {
    fields["title"] = json!(title);
    fields["secondary"] = json!({"it": {"title": "Titolo"}});
    fields["article_2_id"] = json!(article_id);
    fields["is_active"] = json!(true);
    fields
}

fn edit(id: u64) -> String {
    format!("/admin-era/edit/examples/{id}")
}

async fn upload(app: &Application, login: &TestResponse, name: &str) -> u64 {
    upload_media(app, login, UPLOAD, Attachment::fake_image(name, 640, 480)).await
}

async fn upload_doc(app: &Application, login: &TestResponse) -> u64 {
    upload_media(
        app,
        login,
        DOC_UPLOAD,
        Attachment::from_data(PDF.to_vec(), "scheda.pdf"),
    )
    .await
}

const LIST: &str = "/admin-era/list/examples";

#[laravel::test]
async fn example_sort_is_optional_and_accepts_zero_but_not_negative_values(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = Example::save_form(
        None,
        ExampleInput {
            title: Some("Sample".into()),
            article_2_id: Some(article.id),
            sort: Some(7),
            ..Default::default()
        },
    )
    .await?;
    let url = edit(example.id);
    for (sort, expected) in [("-1", 7), ("", 7), ("0", 0)] {
        let response = authenticated(app.put(&url).from(&url), &login)
            .form([
                ("title", "Sample"),
                ("secondary[it][title]", "Titolo"),
                ("article_2_id", &article.id.to_string()),
                ("is_active", "1"),
                ("sort", sort),
            ])
            .await;
        if sort == "-1" {
            response.assert_invalid(&["sort"]);
        } else {
            response.assert_redirect_to(&url).assert_valid(&["sort"]);
        }
        assert_eq!(Example::find_or_fail(example.id).await?.sort, expected);
    }
    Ok(())
}

#[laravel::test]
async fn the_example_form_saves_localized_text_and_an_optional_url(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let create = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    create
        .component("Admin/Edit")
        .equals("values.is_active", true)
        .equals("values.code", Value::Null)
        .equals("values.link", Value::Null);
    let fields = create.prop("fields").and_then(Value::as_array).unwrap();
    let declaration: Vec<_> = fields
        .iter()
        .map(|field| (field["key"].as_str().unwrap(), field["kind"].as_str().unwrap()))
        .collect();
    assert_eq!(
        declaration,
        [
            ("article_id", "select"),
            ("article_2_id", "searchableSelect"),
            ("article_3_id", "parentTree"),
            ("multiple_articles", "multipleSelect"),
            ("language", "textSelect"),
            ("title", "copyableInput"),
            ("date", "date"),
            ("date_start", "dateRange"),
            ("time", "time"),
            ("slug", "clearableInput"),
            ("code", "codeGenerator"),
            ("password", "passwordGenerator"),
            ("email", "email"),
            ("typed_password", "password"),
            ("description", "textarea"),
            ("description_2", "richText"),
            ("image_media_id", "imageUpload"),
            ("image_crop_media_id", "imageCrop"),
            ("doc_media_id", "documentUpload"),
            ("link", "link"),
            ("color", "colour"),
            ("lat", "coordinates"),
            ("sort", "integer"),
            ("file_name", "readOnly"),
            ("example_articles", "relationCheckboxes"),
            ("is_active", "checkbox"),
            ("seo_title", "countedText"),
            ("seo_description", "countedText"),
            ("seo_no_index", "switch"),
        ]
    );
    let sort = fields.iter().find(|field| field["key"] == "sort").unwrap();
    assert_eq!(sort["min"], 0);
    assert_eq!(sort["required"], false);
    authenticated(app.post(CREATE), &login)
        .from(CREATE)
        .form([("is_active", "1"), ("link", "invalid")])
        .await
        .assert_invalid(&["title", "link"]);
    assert_eq!(Example::query().count().await?, 0);
    let values = json!({"title": "Un esempio",
        "article_2_id": article.id,
        "is_active": true,
        "description": "Plain\ntext",
        "description_2": "<p>Formatted</p><script>bad()</script>",
        "link": "https://example.com",
        "secondary": { "it": {"title": "Secondary title", "seo_title": "Secondary SEO"} }
    });
    let created = authenticated(app.post(CREATE), &login).json(&values).await;
    let example = Example::query().first_or_fail().await?;
    created.assert_redirect_to(edit(example.id));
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
        .equals("values.secondary.it.seo_title", "Secondary SEO")
        .equals("pageUrl", Value::Null);
    authenticated(app.post(CREATE), &login)
        .json(&values)
        .await
        .assert_redirect();
    let list = app.get(LIST).with_cookies_from(&login).await.assert_inertia();
    list.component("Admin/List")
        .equals("rows.1.cells.6.column", "slug")
        .equals("rows.1.cells.6.value", "un-esempio-2")
        .equals("rows.1.cells.8.column", "sort")
        .equals("rows.1.cells.8.value", 1);
    authenticated(app.put(edit(example.id)), &login)
        .json(json!({"title": "Revised", "secondary": { "it": {"title": "Titolo"} },"slug":"un-esempio","link":"","is_active":false,"article_2_id":article.id}))
        .await
        .assert_redirect_to(edit(example.id));
    app.get(edit(example.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.slug", "un-esempio")
        .equals("values.title", "Revised")
        .equals("values.code", Value::Null)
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
async fn an_example_can_keep_a_legacy_zip_but_cannot_attach_one_from_articles(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let doc = upload_media(
        &app,
        &login,
        "/admin-era/media/articles/doc_media_id",
        Attachment::from_data(include_bytes!("../fixtures/upload.zip").to_vec(), "manual.zip"),
    )
    .await;
    let values = bilingual_form("Sample", article.id, json!({"doc_media_id": doc}));
    authenticated(app.post(CREATE), &login)
        .json(&values)
        .await
        .assert_invalid(&["doc_media_id"]);
    assert_eq!(Example::query().count().await?, 0);

    let mut existing = saved("Existing", &article).await?;
    update!(existing {
        doc_media_id: Some(doc)
    })
    .await?;
    authenticated(app.put(edit(existing.id)), &login)
        .json(&values)
        .await
        .assert_redirect_to(edit(existing.id))
        .assert_valid(&["doc_media_id"]);
    assert_eq!(Example::find_or_fail(existing.id).await?.doc_media_id, Some(doc));
    Ok(())
}

#[laravel::test]
async fn an_example_exclusively_holds_its_attachments_and_never_deletes_them(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let image = upload(&app, &login, "first.png").await;
    let doc = upload_doc(&app, &login).await;
    let values = bilingual_form("Sample", article.id, json!({"image_media_id":image,"doc_media_id":doc}));
    authenticated(app.post(CREATE), &login)
        .json(&values)
        .await
        .assert_redirect();
    let record = Example::query().first_or_fail().await?;
    authenticated(app.patch(format!("{LIST}/{}", record.id)), &login)
        .from(LIST)
        .form([("sort", "12")])
        .await
        .assert_redirect_to(LIST);
    app.get(edit(record.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.sort", 12)
        .equals("values.title", "Sample")
        .equals("values.article_2_id", article.id)
        .equals("values.image_media_id", image)
        .equals("values.doc_media_id", doc);
    let thumb = format!("images/cache/examples/first.png-{image}-admin.jpg");
    disk.assert_exists(&thumb).await;
    authenticated(app.post("/admin-era/create/articles"), &login)
        .json(&values)
        .await
        .assert_invalid(&["image_media_id", "doc_media_id"]);
    let second = upload(&app, &login, "second.png").await;
    let second_doc = upload_doc(&app, &login).await;
    let doc_path = Media::find_or_fail(second_doc).await?.file_name;
    let replaced = bilingual_form(
        "Sample",
        article.id,
        json!({"image_media_id":second,"doc_media_id":second_doc}),
    );
    authenticated(app.put(edit(record.id)), &login)
        .json(&replaced)
        .await
        .assert_redirect();
    disk.assert_exists("images/examples/first.png").await;
    disk.assert_exists("docs/examples/scheda.pdf").await;
    assert!(Media::find(image).await?.is_some() && Media::find(doc).await?.is_some());
    authenticated(app.put(edit(record.id)), &login)
        .json(bilingual_form("Sample", article.id, json!({})))
        .await
        .assert_redirect();
    let cleared = Example::find_or_fail(record.id).await?;
    assert_eq!((cleared.image_media_id, cleared.doc_media_id), (None, None));
    disk.assert_exists("images/examples/second.png").await;
    disk.assert_exists(&doc_path).await;
    let third = upload(&app, &login, "third.png").await;
    let third_doc = upload_doc(&app, &login).await;
    let last = bilingual_form(
        "Last",
        article.id,
        json!({"image_media_id":third,"doc_media_id":third_doc}),
    );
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
        .json(bilingual_form(
            "Final",
            article.id,
            json!({"image_media_id":final_image,"doc_media_id":final_doc}),
        ))
        .await
        .assert_redirect();
    authenticated(app.delete(format!("{LIST}/{}", record.id)), &login)
        .from(&format!("{LIST}?page=2"))
        .await
        .assert_redirect_to(format!("{LIST}?page=2"));
    assert!(Example::find(record.id).await?.is_none());
    disk.assert_exists(&final_path).await;
    disk.assert_exists("images/examples/final.png").await;
    assert!(Media::find(final_image).await?.is_some() && Media::find(final_doc).await?.is_some());
    disk.assert_exists("images/examples/third.png").await;
    Ok(())
}

#[laravel::test]
async fn the_example_form_lists_and_saves_all_four_article_relations(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let parent = Article::compose(ArticleInput {
        title: Some("Parent".into()),
        is_active: true,
        ..Default::default()
    })
    .await?;
    let zebra = Article::compose(ArticleInput {
        title: Some("Zebra".into()),
        parent_id: Some(parent.id),
        sort: Some(1),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("AAA secondary".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    })
    .await?;
    let apple = Article::compose(ArticleInput {
        title: Some("Apple".into()),
        parent_id: Some(parent.id),
        sort: Some(2),
        ..Default::default()
    })
    .await?;
    let create = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    create
        .equals("values.article_id", Value::Null)
        .equals("values.article_2_id", Value::Null)
        .equals("values.article_3_id", Value::Null)
        .equals("values.example_articles", json!([]));

    authenticated(app.post(CREATE), &login)
        .json(
            json!({"title": "Relations", "secondary": { "it": {"title": "Titolo"} },"is_active":true,"article_id":parent.id,"article_2_id":zebra.id,
            "article_3_id":apple.id,"example_articles":[zebra.id,parent.id,zebra.id]}),
        )
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    assert_eq!(
        (example.article_id, example.article_2_id, example.article_3_id),
        (Some(parent.id), Some(zebra.id), Some(apple.id))
    );
    app.assert_database_count("example_article", 2).await;
    let url = edit(example.id);
    let saved = app.get(&url).with_cookies_from(&login).await.assert_inertia();
    saved
        .equals("values.article_id", parent.id)
        .equals("values.article_2_id", zebra.id)
        .equals("values.article_3_id", apple.id)
        .equals("values.example_articles", json!([parent.id, zebra.id]));
    let flat = json!([
        {"value":apple.id,"label":"Apple"}, {"value":parent.id,"label":"Parent"}, {"value":zebra.id,"label":"Zebra"}
    ]);
    let tree = json!([
        {"value":null,"label":"","disabled":false},
        {"value":parent.id,"label":"Parent","disabled":false},
        {"value":zebra.id,"label":"|____Zebra","disabled":false},
        {"value":apple.id,"label":"|____Apple","disabled":false}
    ]);
    for page in [create, saved] {
        let fields = page.prop("fields").and_then(Value::as_array).unwrap();
        for (key, kind, options, required) in [
            ("article_id", "select", &flat, false),
            ("article_2_id", "searchableSelect", &flat, true),
            ("article_3_id", "parentTree", &tree, false),
            ("example_articles", "relationCheckboxes", &flat, false),
            ("multiple_articles", "multipleSelect", &flat, false),
        ] {
            let field = fields.iter().find(|field| field["key"] == key).unwrap();
            assert_eq!(field["kind"], kind);
            assert_eq!(field["required"], required);
            assert_eq!(&field["options"], options);
        }
    }

    authenticated(app.put(&url), &login)
        .json(
            json!({"title": "Relations", "secondary": { "it": {"title": "Titolo"} },"is_active":true,"article_id":apple.id,"article_2_id":parent.id,
            "article_3_id":zebra.id,"example_articles":[apple.id]}),
        )
        .await
        .assert_redirect();
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.article_id", apple.id)
        .equals("values.article_2_id", parent.id)
        .equals("values.article_3_id", zebra.id)
        .equals("values.example_articles", json!([apple.id]));
    authenticated(app.put(&url), &login)
        .json(
            json!({"title": "Relations", "secondary": { "it": {"title": "Titolo"} },"is_active":true,"article_id":null,"article_2_id":parent.id,
            "article_3_id":null,"example_articles":[]}),
        )
        .await
        .assert_redirect();
    let cleared = Example::find_or_fail(example.id).await?;
    assert_eq!(
        (cleared.article_id, cleared.article_2_id, cleared.article_3_id),
        (None, Some(parent.id), None)
    );
    app.assert_database_count("example_article", 0).await;
    Ok(())
}

#[laravel::test]
async fn the_example_form_offers_the_articles_in_the_order_of_the_list_filter(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    for title in ["Zeta", "alfa", "Èlite", "Beta"] {
        Article::compose(ArticleInput {
            title: Some(title.into()),
            ..Default::default()
        })
        .await?;
    }
    let labels = |fields: &Value, key: &str| -> Vec<String> {
        let field = fields.as_array().unwrap().iter().find(|field| field["key"] == key);
        field.unwrap()["options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|option| option["label"].as_str().unwrap().to_owned())
            .collect()
    };

    let form = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    let list = app.get(LIST).with_cookies_from(&login).await.assert_inertia();

    let offered = labels(form.prop("fields").unwrap(), "article_id");
    assert_eq!(offered.len(), 4);
    assert_eq!(offered, labels(list.prop("search.fields").unwrap(), "article_id"));

    Ok(())
}

#[laravel::test]
async fn an_omitted_article_selection_is_cleared_like_an_empty_one(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let form = json!({"title": "Related", "secondary": { "it": {"title": "Titolo"} }, "is_active": true,
        "article_2_id": article.id});
    let mut chosen = form.clone();
    chosen["example_articles"] = json!([article.id]);
    let mut empty = form.clone();
    empty["example_articles"] = json!([]);
    authenticated(app.post(CREATE), &login)
        .json(&chosen)
        .await
        .assert_redirect();
    let url = edit(Example::query().first_or_fail().await?.id);

    for cleared in [&form, &empty] {
        authenticated(app.put(&url), &login)
            .json(&chosen)
            .await
            .assert_redirect();
        app.assert_database_count("example_article", 1).await;
        authenticated(app.put(&url), &login)
            .json(cleared)
            .await
            .assert_redirect();
        app.assert_database_count("example_article", 0).await;
    }
    Ok(())
}

#[laravel::test]
async fn invalid_example_article_relations_leave_the_record_and_pivot_untouched(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = Example::save_form(
        None,
        ExampleInput {
            title: Some("Existing".into()),
            article_id: Some(article.id),
            article_2_id: Some(article.id),
            article_3_id: Some(article.id),
            example_articles: vec![article.id],
            ..Default::default()
        },
    )
    .await?;
    let url = edit(example.id);
    let missing_title_and_article = json!({"is_active":true});
    let missing_article = json!({"title": "Unsaved", "secondary": { "it": {"title": "Titolo"} },"is_active":true});
    let invalid = json!({"title": "Unsaved", "secondary": { "it": {"title": "Titolo"} },"is_active":true,"article_id":0,"article_2_id":0,
        "article_3_id":0,"example_articles":[article.id,0]});
    for (form, errors) in [
        (&missing_title_and_article, ["title", "article_2_id"].as_slice()),
        (&missing_article, ["article_2_id"].as_slice()),
        (
            &invalid,
            ["article_id", "article_2_id", "article_3_id", "example_articles"].as_slice(),
        ),
    ] {
        authenticated(app.post(CREATE), &login)
            .json(form)
            .await
            .assert_invalid(errors);
        authenticated(app.put(&url), &login)
            .json(form)
            .await
            .assert_invalid(errors);
    }
    assert_eq!(Example::query().count().await?, 1);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.title", "Existing")
        .equals("values.is_active", false)
        .equals("values.article_id", article.id)
        .equals("values.article_2_id", article.id)
        .equals("values.article_3_id", article.id)
        .equals("values.example_articles", json!([article.id]));
    Ok(())
}

#[laravel::test]
async fn deleting_a_referenced_article_clears_the_example_relations_and_requires_a_replacement(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::compose(ArticleInput {
        title: Some("Referenced".into()),
        ..Default::default()
    })
    .await?;
    let example = Example::save_form(
        None,
        ExampleInput {
            title: Some("Referring Example".into()),
            article_id: Some(article.id),
            article_2_id: Some(article.id),
            article_3_id: Some(article.id),
            example_articles: vec![article.id],
            ..Default::default()
        },
    )
    .await?;
    authenticated(app.delete(format!("/admin-era/list/articles/{}", article.id)), &login)
        .from("/admin-era/list/articles")
        .await
        .assert_redirect();
    assert!(Article::find(article.id).await?.is_none());
    let url = edit(example.id);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.article_id", Value::Null)
        .equals("values.article_2_id", Value::Null)
        .equals("values.article_3_id", Value::Null)
        .equals("values.example_articles", json!([]));
    app.assert_database_count("example_article", 0).await;
    authenticated(app.put(&url), &login)
        .json(json!({"title": "Still editable", "secondary": { "it": {"title": "Titolo"} },"is_active":true}))
        .await
        .assert_invalid(&["article_2_id"]);
    let replacement = Article::factory().create().await?;
    authenticated(app.put(&url), &login)
        .json(json!({"title": "Still editable", "secondary": { "it": {"title": "Titolo"} },"is_active":true,"article_2_id":replacement.id}))
        .await
        .assert_redirect();
    assert_eq!(
        Example::find_or_fail(example.id).await?.article_2_id,
        Some(replacement.id)
    );
    Ok(())
}

/// An Example with its text in the Secondary Locale as well.
async fn bilingual() -> laravel::Result<Example> {
    let article = Article::factory().create().await?;
    Example::save_form(
        None,
        ExampleInput {
            title: Some("About us".into()),
            article_2_id: Some(article.id),
            secondary: Some(
                [(
                    "it".into(),
                    ExampleTextInput {
                        title: Present(Some("Chi siamo".into())),
                        description: Present(Some("Testo".into())),
                        ..Default::default()
                    },
                )]
                .into(),
            ),
            ..Default::default()
        },
    )
    .await
}

/// What the form posts with the Secondary Locale panel as given.
fn with_secondary_panel(example: &Example, panel: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    let mut input = vec![
        ("title", "About us".to_owned()),
        ("is_active", "1".to_owned()),
        ("article_2_id", example.article_2_id.unwrap().to_string()),
    ];
    input.extend(panel.iter().map(|(name, value)| (*name, (*value).to_owned())));
    input
}

const EMPTY_SECONDARY_PANEL: [(&str, &str); 7] = [
    ("secondary[it][title]", ""),
    ("secondary[it][slug]", ""),
    ("secondary[it][description]", ""),
    ("secondary[it][description_2]", ""),
    ("secondary[it][seo_title]", ""),
    ("secondary[it][seo_description]", ""),
    ("secondary[it][seo_no_index]", "0"),
];

#[laravel::test]
async fn a_bilingual_example_is_refused_without_a_secondary_title_and_keeps_its_data(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = bilingual().await?;
    let omitted: &[(&'static str, &str)] = &[];

    for panel in [omitted, &EMPTY_SECONDARY_PANEL] {
        for (url, request) in [
            (CREATE.to_owned(), app.post(CREATE)),
            (edit(example.id), app.put(edit(example.id))),
        ] {
            let mut input = with_secondary_panel(&example, panel);
            input.push(("sort", "42".into()));
            authenticated(request, &login)
                .from(&url)
                .form(input)
                .await
                .assert_redirect_back_with_errors(&["secondary.it.title"])
                .assert_invalid_messages(&[("secondary.it.title", "list.titleRequired")]);

            let stored = Example::find_or_fail(example.id).await?;
            assert_eq!(stored.sort, example.sort);
            assert_eq!(stored.is_active, example.is_active);
            assert_eq!(stored.translation_in("en").await?.unwrap().title, "About us");
        }
    }
    let kept = example.translation_in("it").await?.expect("Secondary Locale text kept");
    assert_eq!(kept.title, "Chi siamo");
    assert_eq!(kept.description.as_deref(), Some("Testo"));
    assert_eq!(Example::query().count().await?, 1);
    app.assert_database_count("example_translations", 2).await;
    Ok(())
}

#[laravel::test]
async fn a_bilingual_example_saves_with_both_titles(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = bilingual().await?;
    let panel = [("secondary[it][title]", "Cambiato")];

    authenticated(app.put(edit(example.id)), &login)
        .from(&edit(example.id))
        .form(with_secondary_panel(&example, &panel))
        .await
        .assert_redirect_to(edit(example.id));
    authenticated(app.post(CREATE), &login)
        .from(CREATE)
        .form(with_secondary_panel(&example, &panel))
        .await
        .assert_redirect();

    let changed = example.translation_in("it").await?.expect("Secondary Locale text");
    assert_eq!(changed.title, "Cambiato");
    assert_eq!(changed.description.as_deref(), Some("Testo"));

    authenticated(app.put(edit(example.id)), &login)
        .form(with_secondary_panel(
            &example,
            &[("secondary[it][title]", "Cambiato"), ("secondary[it][description]", "")],
        ))
        .await
        .assert_redirect_to(edit(example.id));
    assert_eq!(example.translation_in("it").await?.unwrap().description, None);
    assert_eq!(Example::query().count().await?, 2);
    app.assert_database_count("example_translations", 4).await;
    Ok(())
}

#[laravel::test]
async fn a_secondary_locale_panel_with_content_but_no_title_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = bilingual().await?;
    let mut description_only = EMPTY_SECONDARY_PANEL;
    description_only[2] = ("secondary[it][description]", "Solo il testo");
    let mut exclusion_only = EMPTY_SECONDARY_PANEL;
    exclusion_only[6] = ("secondary[it][seo_no_index]", "1");

    for (panel, error) in [
        (description_only, "secondary.it.title"),
        (exclusion_only, "secondary.it.title"),
    ] {
        for (url, request) in [
            (CREATE.to_owned(), app.post(CREATE)),
            (edit(example.id), app.put(edit(example.id))),
        ] {
            authenticated(request, &login)
                .from(&url)
                .form(with_secondary_panel(&example, &panel))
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
        ("secondary[it][title]", "Chi siamo"),
        ("secondary[it][description_2]", "<p onclick=\"steal()\">Secondary</p>"),
    ];

    let example = bilingual().await?;
    authenticated(app.post(CREATE), &login)
        .from(CREATE)
        .form(with_secondary_panel(&example, &panel))
        .await
        .assert_redirect();
    let created = Example::query()
        .filter(Example::id.ne(example.id))
        .first_or_fail()
        .await?;
    authenticated(app.put(edit(example.id)), &login)
        .from(&edit(example.id))
        .form(with_secondary_panel(&example, &panel))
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
    let article = Article::factory().create().await?;
    authenticated(app.put(edit(example.id)), &login)
        .json(json!({"title": "Edited","article_2_id":article.id,"is_active":true,
            "secondary":{ "it": {"title":false,"slug":"bad!", "image_media_id": 123} }}))
        .await
        .assert_redirect();
    authenticated(app.post(CREATE), &login)
        .json(json!({"title": "Created","article_2_id":article.id,"is_active":true}))
        .await
        .assert_redirect();
    assert_eq!(example.translation_in("en").await?.unwrap().title, "Edited");
    assert!(example.translation_in("it").await?.is_none());

    let created = Example::query()
        .filter(Example::id.ne(example.id))
        .first_or_fail()
        .await?;
    assert_eq!(created.translation_in("en").await?.unwrap().title, "Created");
    assert!(created.translation_in("it").await?.is_none());
    app.assert_database_count("example_translations", 2).await;
    Ok(())
}

async fn saved(title: &str, article: &Article) -> laravel::Result<Example> {
    Example::save_form(
        None,
        ExampleInput {
            article_2_id: Some(article.id),
            date: sent("29-02-2028"),
            date_start: Some("01-03-2028".into()),
            date_end: Some("15-03-2028".into()),
            time: sent("09:05"),
            ..ExampleInput::titled(title)
        },
    )
    .await
}

#[laravel::test]
async fn the_example_form_saves_shows_and_clears_its_dates_and_time(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let create = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    create
        .equals("values.date", Value::Null)
        .equals("values.date_start", Value::Null)
        .equals("values.date_end", Value::Null)
        .equals("values.time", Value::Null);
    let range = create
        .prop("fields")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|field| field["key"] == "date_start")
        .unwrap()
        .clone();
    assert_eq!(range["end"], "date_end");
    assert_eq!(range["endLabel"], "field.dateEnd");
    assert_eq!(range["required"], false);

    authenticated(app.post(CREATE), &login)
        .json(bilingual_form(
            "Dated",
            article.id,
            json!({"date": "29-02-2028", "date_start": "10-01-2027", "date_end": "10-01-2027", "time": "00:00"}),
        ))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    assert_eq!(example.date.unwrap().to_string(), "2028-02-29");
    assert_eq!(example.time.unwrap().to_string(), "00:00:00");
    app.get(edit(example.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.date", "29-02-2028")
        .equals("values.date_start", "10-01-2027")
        .equals("values.date_end", "10-01-2027")
        .equals("values.time", "00:00");

    authenticated(app.put(edit(example.id)), &login)
        .json(bilingual_form(
            "Dated",
            article.id,
            json!({"date": "31-12-2026", "date_start": "01-01-2027", "date_end": "31-01-2027", "time": "23:59"}),
        ))
        .await
        .assert_redirect();
    app.get(edit(example.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.date", "31-12-2026")
        .equals("values.date_start", "01-01-2027")
        .equals("values.date_end", "31-01-2027")
        .equals("values.time", "23:59");

    authenticated(app.put(edit(example.id)), &login)
        .json(bilingual_form(
            "Dated",
            article.id,
            json!({"date": "", "date_start": "", "date_end": "", "time": ""}),
        ))
        .await
        .assert_redirect();
    let cleared = Example::find_or_fail(example.id).await?;
    assert_eq!(
        (cleared.date, cleared.date_start, cleared.date_end, cleared.time),
        (None, None, None, None)
    );
    Ok(())
}

#[laravel::test]
async fn an_incomplete_reversed_or_impossible_date_range_is_refused_and_keeps_the_saved_dates(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = saved("Existing", &article).await?;
    let url = edit(example.id);
    for (date, date_start, date_end, errors) in [
        ("", "01-03-2028", "", ["date_end"].as_slice()),
        ("", "", "15-03-2028", ["date_start"].as_slice()),
        ("", "15-03-2028", "14-03-2028", ["date_end"].as_slice()),
        ("31-02-2028", "", "", ["date"].as_slice()),
        ("", "29-02-2027", "01-03-2027", ["date_start"].as_slice()),
        ("", "01-03-2027", "32-03-2027", ["date_end"].as_slice()),
        (
            "2028-03-01",
            "1-3-2028",
            "15-13-2028",
            ["date", "date_start", "date_end"].as_slice(),
        ),
    ] {
        let form = bilingual_form(
            "Unsaved",
            article.id,
            json!({"date": date, "date_start": date_start, "date_end": date_end}),
        );
        authenticated(app.post(CREATE), &login)
            .json(&form)
            .await
            .assert_invalid(errors);
        authenticated(app.put(&url), &login)
            .json(&form)
            .await
            .assert_invalid(errors);
    }
    assert_eq!(Example::query().count().await?, 1);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.title", "Existing")
        .equals("values.date", "29-02-2028")
        .equals("values.date_start", "01-03-2028")
        .equals("values.date_end", "15-03-2028")
        .equals("values.time", "09:05");
    Ok(())
}

#[laravel::test]
async fn the_example_time_takes_only_hours_and_minutes_of_the_24_hour_clock(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = saved("Existing", &article).await?;
    let url = edit(example.id);
    for time in ["24:00", "23:60", "9:05", "12:30:00", "12:30Z", "12:30+01:00", "noon"] {
        authenticated(app.put(&url), &login)
            .json(bilingual_form("Existing", article.id, json!({"time": time})))
            .await
            .assert_invalid(&["time"]);
    }
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.time", "09:05");
    for time in ["00:00", "23:59"] {
        authenticated(app.put(&url), &login)
            .json(bilingual_form("Existing", article.id, json!({"time": time})))
            .await
            .assert_redirect();
        app.get(&url)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("values.time", time);
    }
    Ok(())
}

fn position(example: &Example) -> (Option<String>, Option<String>) {
    (
        example.lat.as_ref().map(ToString::to_string),
        example.lng.as_ref().map(ToString::to_string),
    )
}

#[laravel::test]
async fn the_coordinates_map_gets_the_key_of_the_settings(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = saved("Placed", &article).await?;
    let urls = [CREATE.to_owned(), edit(example.id)];
    let assert_key = async |expected: Value| {
        for url in &urls {
            let page = app.get(url).with_cookies_from(&login).await.assert_inertia();
            let fields = page.prop("fields").and_then(Value::as_array).unwrap();
            let map = fields.iter().find(|field| field["key"] == "lat").unwrap();
            assert_eq!(map["mapsKey"], expected, "{url}");
        }
    };

    assert_key(Value::Null).await;
    let mut key = create!(Setting::factory() { key: "GMAPS_KEY", value: "  " }).await?;
    assert_key(Value::Null).await;
    for value in ["first-key", "second-key"] {
        update!(key { value: value }).await?;
        assert_key(json!(value)).await;
    }
    Ok(())
}

#[laravel::test]
async fn the_example_form_saves_shows_and_clears_its_coordinates(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let create = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    create
        .equals("values.lat", Value::Null)
        .equals("values.lng", Value::Null);
    let map = create
        .prop("fields")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|field| field["key"] == "lat")
        .unwrap()
        .clone();
    assert_eq!(map["kind"], "coordinates");
    assert_eq!(map["lng"], "lng");
    assert_eq!(map["label"], "field.position");
    assert_eq!(map["width"], "col-span-12 sm:col-span-10");

    authenticated(app.post(CREATE), &login)
        .json(bilingual_form(
            "Placed",
            article.id,
            json!({"lat": "45.6951822", "lng": "9.6714131"}),
        ))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let url = edit(example.id);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.lat", "45.6951822")
        .equals("values.lng", "9.6714131");

    for (lat, lng, expected_lat, expected_lng) in [
        ("0", "0", "0.0000000", "0.0000000"),
        ("90", "180", "90.0000000", "180.0000000"),
        ("-90", "-180", "-90.0000000", "-180.0000000"),
        ("-0.0000001", "179.9999999", "-0.0000001", "179.9999999"),
        ("12.5", "-7", "12.5000000", "-7.0000000"),
    ] {
        authenticated(app.put(&url), &login)
            .json(bilingual_form("Placed", article.id, json!({"lat": lat, "lng": lng})))
            .await
            .assert_redirect();
        app.get(&url)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("values.lat", expected_lat)
            .equals("values.lng", expected_lng);
    }

    for cleared in [json!(null), json!("")] {
        authenticated(app.put(&url), &login)
            .json(bilingual_form("Placed", article.id, json!({"lat": "1", "lng": "2"})))
            .await
            .assert_redirect();
        authenticated(app.put(&url), &login)
            .json(bilingual_form(
                "Placed",
                article.id,
                json!({"lat": cleared, "lng": cleared}),
            ))
            .await
            .assert_redirect();
        assert_eq!(position(&Example::find_or_fail(example.id).await?), (None, None));
    }
    Ok(())
}

#[laravel::test]
async fn partial_malformed_or_out_of_range_coordinates_are_refused_and_keep_the_saved_position(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = saved("Existing", &article).await?;
    let url = edit(example.id);
    authenticated(app.put(&url), &login)
        .json(bilingual_form(
            "Existing",
            article.id,
            json!({"lat": "-12.3456789", "lng": "0"}),
        ))
        .await
        .assert_redirect();
    let kept = position(&Example::find_or_fail(example.id).await?);
    assert_eq!(kept, (Some("-12.3456789".into()), Some("0.0000000".into())));

    for (lat, lng, errors) in [
        (json!("45"), json!(null), ["lng"].as_slice()),
        (json!(""), json!("9"), ["lat"].as_slice()),
        (json!("90.0000001"), json!("0"), ["lat"].as_slice()),
        (json!("-90.1"), json!("0"), ["lat"].as_slice()),
        (json!("0"), json!("180.0000001"), ["lng"].as_slice()),
        (json!("0"), json!("-181"), ["lng"].as_slice()),
        (json!("1.12345678"), json!("2.123456789"), ["lat", "lng"].as_slice()),
        (json!("1e1"), json!("+2"), ["lat", "lng"].as_slice()),
        (json!("north"), json!("1."), ["lat", "lng"].as_slice()),
        (json!(".5"), json!("1,5"), ["lat", "lng"].as_slice()),
        (json!(45.5), json!(true), ["lat", "lng"].as_slice()),
    ] {
        let form = bilingual_form("Unsaved", article.id, json!({"lat": lat, "lng": lng}));
        authenticated(app.post(CREATE), &login)
            .json(&form)
            .await
            .assert_invalid(errors);
        authenticated(app.put(&url), &login)
            .json(&form)
            .await
            .assert_invalid(errors);
    }
    assert_eq!(Example::query().count().await?, 1);
    let unchanged = Example::find_or_fail(example.id).await?;
    assert_eq!(position(&unchanged), kept);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.title", "Existing")
        .equals("values.lat", "-12.3456789")
        .equals("values.lng", "0.0000000");
    Ok(())
}

#[laravel::test]
async fn example_codes_can_be_reused_edited_and_cleared(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let values = |title: &str, code: &str| bilingual_form(title, article.id, json!({"code": code}));
    for title in ["First", "Second"] {
        authenticated(app.post(CREATE), &login)
            .json(values(title, "AbcDefGhij"))
            .await
            .assert_redirect();
    }
    assert_eq!(
        Example::query().filter(Example::code.eq("AbcDefGhij")).count().await?,
        2
    );
    let id = Example::query().order_by(Example::id.asc()).first_or_fail().await?.id;
    authenticated(app.put(edit(id)), &login)
        .json(values("First", "Manual 42-X"))
        .await
        .assert_redirect();
    app.get(edit(id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.code", "Manual 42-X");
    authenticated(app.put(edit(id)), &login)
        .json(values("First", ""))
        .await
        .assert_redirect();
    assert_eq!(Example::find_or_fail(id).await?.code, None);
    Ok(())
}

/// A JPEG the size the cropper gives, as the browser posts it: a data URI carrying the chosen file's name.
fn crop(name: &str, width: u32, height: u32) -> String {
    crop_as(name, width, height, image::ImageFormat::Jpeg)
}

fn crop_as(name: &str, width: u32, height: u32, format: image::ImageFormat) -> String {
    use base64::Engine;
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(width, height, image::Rgb([200, 30, 30]))
        .write_to(&mut std::io::Cursor::new(&mut bytes), format)
        .unwrap();
    format!(
        "data:{};name={name};base64,{}",
        format.to_mime_type(),
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

fn field<'a>(fields: &'a Value, key: &str) -> &'a Value {
    fields
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["key"] == key)
        .unwrap_or_else(|| panic!("the {key} field"))
}

fn assert_example_field_declarations(fields: &Value) {
    let image = field(fields, "image_media_id");
    let doc = field(fields, "doc_media_id");
    let base = &laravel::config().app.url;
    assert_eq!(image["uploadUrl"], format!("{base}{UPLOAD}"));
    assert_eq!(image["accept"], json!(["image/png"]));
    assert_eq!(image["extensions"], json!(["png"]));
    assert_eq!(image["maxKilobytes"], 1000);
    assert_eq!(image["maxDimension"], 3000);
    assert_eq!(doc["uploadUrl"], format!("{base}{DOC_UPLOAD}"));
    assert_eq!(doc["accept"], json!(["application/pdf"]));
    assert_eq!(doc["extensions"], json!(["pdf"]));
    assert_eq!(doc["maxKilobytes"], 2048);
    assert_eq!(doc.get("maxDimension"), Some(&Value::Null));

    assert_eq!(
        [
            field(fields, "title"),
            field(fields, "password"),
            field(fields, "file_name")
        ]
        .map(|field| (field["kind"].clone(), field["label"].clone(), field["required"].clone())),
        [
            (json!("copyableInput"), json!("field.title"), json!(true)),
            (json!("passwordGenerator"), json!("field.password"), json!(true)),
            (json!("readOnly"), json!("field.fileName"), json!(false)),
        ]
    );
    assert_eq!(field(fields, "title")["perLocale"], true);
    assert_eq!(field(fields, "image_media_id")["perLocale"], false);
    let crop_field = field(fields, "image_crop_media_id");
    assert_eq!(crop_field["kind"], "imageCrop");
    assert_eq!(crop_field["label"], "field.imageCrop");
    assert_eq!(crop_field["cropped"], "image_crop");
    assert_eq!(
        crop_field["cropper"],
        json!({"aspectRatio": 1.0, "width": 400, "height": 400, "fillColor": "#ffffff"})
    );
    assert_eq!(
        crop_field["accept"],
        json!(["image/jpeg", "image/png", "image/gif", "image/webp"])
    );
    assert_eq!(crop_field["extensions"], json!(["jpeg", "jpg", "png", "gif", "webp"]));
}

#[laravel::test]
async fn the_example_form_declares_the_copyable_title_password_crop_and_file_name(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let create = app.get(CREATE).with_cookies_from(&login).await.assert_inertia();
    let fields = create.prop("fields").unwrap();
    assert_example_field_declarations(fields);
    assert_eq!(field(fields, "image_crop_media_id")["stored"], Value::Null);
    create
        .equals("values.image_crop_media_id", Value::Null)
        .equals("values.image_crop", Value::Null)
        .equals("values.password", Value::Null)
        .equals("values.file_name", Value::Null);

    authenticated(app.post(CREATE), &login)
        .json(bilingual_form(
            "Cropped",
            article.id,
            json!({"password": "Xy7!abcdefghijk",
            "file_name": "ignored.txt",
            "image_crop": crop("ritratto.png", 400, 400)}),
        ))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let edit_page = app
        .get(edit(example.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia();
    edit_page
        .equals("values.image_crop_media_id", example.image_crop_media_id.unwrap())
        .equals("values.image_crop", Value::Null)
        .equals("values.password", Value::Null)
        .equals("values.file_name", Value::Null);
    let fields = edit_page.prop("fields").unwrap();
    assert_example_field_declarations(fields);
    let stored = &field(fields, "image_crop_media_id")["stored"];
    assert_eq!(stored["name"], "ritratto.jpg");
    assert!(
        stored["thumbnail"]
            .as_str()
            .is_some_and(|url| url.contains("ritratto.jpg"))
    );
    Ok(())
}

#[laravel::test]
async fn an_example_saves_replaces_and_clears_its_cropped_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let values = |crop: Value, kept: Value| {
        bilingual_form(
            "Cropped",
            article.id,
            json!({"image_crop": crop,
            "image_crop_media_id": kept}),
        )
    };
    authenticated(app.post(CREATE), &login)
        .json(values(json!(crop("first%20photo.png", 400, 400)), Value::Null))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let first = Media::find_or_fail(example.image_crop_media_id.unwrap()).await?;
    assert_eq!(
        (
            first.file_name.as_str(),
            first.original_name.as_str(),
            first.file_ext.as_str()
        ),
        ("cropped-images/examples/first-photo.jpg", "first photo.png", "jpg")
    );
    assert_eq!((first.width, first.height), (Some(400), Some(400)));
    let saved = image::load_from_memory(&disk.get(&first.file_name).await?).unwrap();
    assert_eq!((saved.width(), saved.height()), (400, 400));

    authenticated(app.put(edit(example.id)), &login)
        .json(values(Value::Null, json!(first.id)))
        .await
        .assert_redirect();
    assert_eq!(
        Example::find_or_fail(example.id).await?.image_crop_media_id,
        Some(first.id)
    );

    authenticated(app.put(edit(example.id)), &login)
        .json(values(json!(crop("second.png", 400, 400)), json!(first.id)))
        .await
        .assert_redirect();
    let second = Example::find_or_fail(example.id).await?.image_crop_media_id.unwrap();
    assert_ne!(second, first.id);
    assert!(Media::find(first.id).await?.is_some());
    disk.assert_exists(&first.file_name).await;

    authenticated(app.put(edit(example.id)), &login)
        .json(values(Value::Null, Value::Null))
        .await
        .assert_redirect();
    assert_eq!(Example::find_or_fail(example.id).await?.image_crop_media_id, None);
    let second = Media::find_or_fail(second).await?;
    disk.assert_exists(&second.file_name).await;
    Ok(())
}

#[laravel::test]
async fn a_forged_crop_or_a_foreign_media_is_refused_and_keeps_the_stored_crop(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let values = |crop: Value, kept: Value| {
        bilingual_form(
            "Cropped",
            article.id,
            json!({"image_crop": crop,
            "image_crop_media_id": kept}),
        )
    };
    authenticated(app.post(CREATE), &login)
        .json(values(json!(crop("kept.png", 400, 400)), Value::Null))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let kept = example.image_crop_media_id.unwrap();
    let other = upload(&app, &login, "other.png").await;
    let media_count = Media::query().count().await?;

    let not_an_image = crop("text.png", 4, 4).replace("data:image/jpeg", "data:text/plain");
    let lying_type = crop("lie.png", 4, 4).replace("data:image/jpeg", "data:image/png");
    for forged in [
        json!("not a data uri"),
        json!(not_an_image),
        json!(lying_type),
        json!(crop("huge.png", 3001, 10)),
    ] {
        authenticated(app.put(edit(example.id)), &login)
            .json(values(forged, json!(kept)))
            .await
            .assert_invalid(&["image_crop"]);
    }
    authenticated(app.put(edit(example.id)), &login)
        .json(values(Value::Null, json!(other)))
        .await
        .assert_invalid(&["image_crop_media_id"]);
    authenticated(app.post(CREATE), &login)
        .json(values(Value::Null, json!(kept)))
        .await
        .assert_invalid(&["image_crop_media_id"]);

    assert_eq!(Example::find_or_fail(example.id).await?.image_crop_media_id, Some(kept));
    assert_eq!(Example::query().count().await?, 1);
    assert_eq!(Media::query().count().await?, media_count);
    Ok(())
}

#[laravel::test]
async fn cropped_media_is_reserved_for_the_crop_field(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    authenticated(app.post(CREATE), &login)
        .json(bilingual_form(
            "Cropped",
            article.id,
            json!({"image_crop": crop_as("reserved.png", 400, 400, image::ImageFormat::Png)}),
        ))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let mut media = Media::find_or_fail(example.image_crop_media_id.unwrap()).await?;
    for collection in ["cropped-images", "images"] {
        update!(media {
            collection_name: collection
        })
        .await?;
        let mut values = bilingual_form("Cropped", article.id, json!({"image_media_id": media.id}));
        for kept in [Value::Null, json!(media.id)] {
            values["image_crop_media_id"] = kept;
            let response = authenticated(app.put(edit(example.id)), &login).json(&values).await;
            let stored = Example::find_or_fail(example.id).await?;
            assert_eq!(
                (stored.image_media_id, stored.image_crop_media_id),
                (None, Some(media.id))
            );
            response.assert_invalid(&["image_media_id"]);
        }
        authenticated(app.post("/admin-era/create/articles"), &login)
            .json(&values)
            .await
            .assert_invalid(&["image_media_id"]);
    }
    let saved = Example::find_or_fail(example.id).await?;
    assert_eq!(saved.image_crop_media_id, Some(media.id));
    assert_eq!(saved.image_media_id, None);
    disk.assert_exists(&media.file_name).await;
    Ok(())
}

async fn fail_after_the_example_is_updated(_: Event<Updated<Example>>) -> laravel::Result<()> {
    Err(std::io::Error::other("a listener that fails once the save has committed").into())
}

fn with_a_failing_listener() -> Application {
    app::testing::configure()
        .with_events(|events, _| {
            events.listen(fail_after_the_example_is_updated);
        })
        .create()
}

#[laravel::test(app = with_a_failing_listener)]
async fn the_new_crop_survives_an_error_after_commit(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let values = |name| bilingual_form("Cropped", article.id, json!({"image_crop": crop(name, 400, 400)}));
    authenticated(app.post(CREATE), &login)
        .json(values("old.png"))
        .await
        .assert_redirect();
    let example = Example::query().first_or_fail().await?;
    let old = example.image_crop_media_id.unwrap();

    authenticated(app.put(edit(example.id)), &login)
        .json(values("new.png"))
        .await
        .assert_status(500);

    let saved = Example::find_or_fail(example.id).await?;
    let new = Media::find_or_fail(saved.image_crop_media_id.unwrap()).await?;
    assert_eq!(new.name(), "new.jpg");
    assert!(Media::find(old).await?.is_some());
    disk.assert_exists(&new.file_name).await;
    Ok(())
}

#[laravel::test]
async fn a_failed_relation_write_saves_nothing_of_the_example_and_keeps_its_media(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let values = |title: &str, image: u64, crop_name: &str, related: &[u64]| {
        json!({
            "title": title,
            "article_2_id": article.id,
            "is_active": true,
            "image_media_id": image,
            "image_crop": crop(crop_name, 400, 400),
            "example_articles": related,
            "secondary": { "it": { "title": format!("{title} it") } },
        })
    };
    let old = upload(&app, &login, "old.png").await;
    let new = upload(&app, &login, "new.png").await;
    authenticated(app.post(CREATE), &login)
        .json(values("Stored", old, "stored.png", &[]))
        .await
        .assert_redirect();
    let stored = Example::query().first_or_fail().await?;
    let media_count = Media::query().count().await?;
    db::query!("ALTER TABLE example_article ADD CONSTRAINT no_relation CHECK (article_id < 0)")
        .statement()
        .await?;

    for request in [app.post(CREATE), app.put(edit(stored.id))] {
        authenticated(request, &login)
            .json(values("Changed", new, "changed.png", &[article.id]))
            .await
            .assert_status(500);
    }

    app.assert_database_count("examples", 1).await;
    app.assert_database_count("example_translations", 2).await;
    assert_eq!(Media::query().count().await?, media_count);
    let kept = Example::query()
        .with(Example::translation)
        .find_or_fail(stored.id)
        .await?;
    assert_eq!(kept.translation.title, "Stored");
    assert_eq!(kept.translation_in("it").await?.unwrap().title, "Stored it");
    assert_eq!(
        (kept.image_media_id, kept.image_crop_media_id),
        (Some(old), stored.image_crop_media_id)
    );
    for id in [old, stored.image_crop_media_id.unwrap()] {
        disk.assert_exists(&Media::find_or_fail(id).await?.file_name).await;
    }

    Ok(())
}

#[laravel::test]
async fn only_the_form_can_clear_a_saved_range_by_omitting_both_dates(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = saved("Existing", &article).await?;
    for key in ["date_start", "date_end", "lat", "lng", "seo_title"] {
        authenticated(app.patch(format!("/admin-era/list/examples/{}", example.id)), &login)
            .form([(key, "1")])
            .await
            .assert_forbidden();
    }
    authenticated(app.put(edit(example.id)), &login)
        .json(bilingual_form("Rejected", article.id, json!({"date_end":"01-02-2028"})))
        .await
        .assert_invalid_messages(&[("date_start", "form.dateRangeIncomplete")]);
    let unchanged = Example::find_or_fail(example.id).await?;
    assert_eq!(
        (unchanged.date_start, unchanged.date_end),
        (example.date_start, example.date_end)
    );
    authenticated(app.put(edit(example.id)), &login)
        .json(bilingual_form("Changed", article.id, json!({})))
        .await
        .assert_redirect_to(edit(example.id));
    let cleared = Example::find_or_fail(example.id).await?;
    assert_eq!((cleared.date_start, cleared.date_end), (None, None));
    Ok(())
}

#[laravel::test]
async fn every_declared_rule_reports_its_error_in_the_same_submission(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    authenticated(app.post(CREATE), &login)
        .json(
            json!({"is_active": true, "link": "invalid", "color": "red", "slug": "Not A Slug",
            "date": "2026-13-45", "time": "25:00"}),
        )
        .await
        .assert_invalid(&["title", "article_2_id", "link", "color", "slug", "date", "time"]);
    assert_eq!(Example::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_the_omitted_fields_and_clears_the_empty_ones(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = Example::save_form(
        None,
        ExampleInput {
            code: sent("A1"),
            color: sent("#00ff00"),
            link: sent("https://example.com"),
            slug: sent("custom-address"),
            seo_no_index: Present(true),
            description: sent("<p>Testo</p>"),
            article_2_id: Some(article.id),
            ..ExampleInput::titled("Sample")
        },
    )
    .await?;
    assert!(example.translation_in("en").await?.unwrap().seo_no_index);
    let url = edit(example.id);
    let keep = json!({ "title": "Sample", "secondary": { "it": { "title": "Titolo" } }, "article_2_id": article.id, "is_active": true });

    authenticated(app.put(&url).from(&url).json(keep.clone()), &login)
        .await
        .assert_redirect_to(&url);
    let kept = (
        Example::find_or_fail(example.id).await?,
        example.translation_in("en").await?.unwrap(),
    );
    assert_eq!(
        (kept.0.code.as_deref(), kept.0.color.as_deref(), kept.0.link.as_deref()),
        (Some("A1"), Some("#00ff00"), Some("https://example.com"))
    );
    assert_eq!(
        (kept.1.slug.as_deref(), kept.1.description.as_deref()),
        (Some("custom-address"), Some("<p>Testo</p>"))
    );

    assert!(kept.1.seo_no_index);
    let mut clear = keep;
    clear["seo_no_index"] = json!(false);
    clear["slug"] = json!("");
    clear["color"] = json!("");
    clear["description"] = json!("");
    authenticated(app.put(&url).from(&url).json(clear), &login)
        .await
        .assert_redirect_to(&url);
    let cleared = (
        Example::find_or_fail(example.id).await?,
        example.translation_in("en").await?.unwrap(),
    );
    assert_eq!(
        (
            cleared.0.code.as_deref(),
            cleared.0.color.as_deref(),
            cleared.0.link.as_deref()
        ),
        (Some("A1"), None, Some("https://example.com"))
    );
    assert!(!cleared.1.seo_no_index);
    assert_eq!(
        (cleared.1.slug.as_deref(), cleared.1.description.as_deref()),
        (Some("sample"), None)
    );

    Ok(())
}

#[laravel::test]
async fn an_example_keeps_omitted_date_and_time_and_clears_each_independently(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    let example = saved("Existing", &article).await?;
    assert!(example.date.is_some() && example.time.is_some());
    let url = edit(example.id);
    for (fields, date, time) in [
        (json!({}), example.date, example.time),
        (json!({"date": ""}), None, example.time),
        (json!({"date": "29-02-2028", "time": ""}), example.date, None),
    ] {
        authenticated(app.put(&url), &login)
            .json(bilingual_form("Changed", article.id, fields))
            .await
            .assert_redirect_to(&url);
        let stored = Example::find_or_fail(example.id).await?;
        assert_eq!((stored.date, stored.time), (date, time));
    }
    Ok(())
}

#[laravel::test]
async fn the_example_form_offers_every_article_from_one_query_and_disables_none(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let example = Example::factory().create().await?;
    // An untitled Article with the id of the Example.
    let untitled = create!(Article { is_active: false }).await?;
    db::table("articles")
        .filter(db::col("id").eq(untitled.id))
        .update(db::values! { id: example.id })
        .await?;
    let child = Article::compose(ArticleInput {
        parent_id: Some(example.id),
        is_active: false,
        ..ArticleInput::titled("Child")
    })
    .await?;
    let reads = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&reads);
    db::listen(move |query| seen.lock().expect("unpoisoned").push(query.sql.to_string()));
    let load = async || {
        reads.lock().expect("unpoisoned").clear();
        let page = app
            .get(edit(example.id))
            .with_cookies_from(&login)
            .await
            .assert_inertia();
        (page, reads.lock().expect("unpoisoned").clone())
    };

    let (page, first) = load().await;
    assert_eq!(
        first.iter().filter(|sql| sql.contains("article_translations")).count(),
        1
    );
    // The same queries whatever the number of Articles.
    Article::compose(ArticleInput {
        is_active: false,
        ..ArticleInput::titled("Third")
    })
    .await?;
    assert_eq!(load().await.1.len(), first.len());
    let placeholder = format!("Senza titolo #{}", example.id);
    let flat = json!([{ "value": child.id, "label": "Child" }, { "value": example.id, "label": placeholder }]);
    let tree = json!([
        { "value": null, "label": "", "disabled": false },
        { "value": example.id, "label": placeholder, "disabled": false },
        { "value": child.id, "label": "|____Child", "disabled": false },
    ]);
    let fields = page.prop("fields").and_then(Value::as_array).unwrap();
    for (key, options) in [
        ("article_id", &flat),
        ("article_2_id", &flat),
        ("multiple_articles", &flat),
        ("article_3_id", &tree),
    ] {
        let field = fields.iter().find(|field| field["key"] == key).unwrap();
        assert_eq!(&field["options"], options, "{key}");
    }
    Ok(())
}
