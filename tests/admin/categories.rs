use std::sync::{Arc, Mutex};

use crate::common::{
    PDF, absolute, at, authenticated, ids, login, primary_italian, send, single_website_locale, upload_media,
};
use app::models::{Category, CategoryTranslation, Media, Product, Project};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const DASHBOARD: &str = "/admin-era";
const LIST: &str = "/admin-era/list/categories";
const CREATE: &str = "/admin-era/create/categories";
const UPLOAD: &str = "/admin-era/media/categories/image_media_id";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/categories/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn payload() -> Value {
    json!({
        "parent_id": null,
        "title": "Sites",
        "slug": "sites",
        "description": "<p>A <script>alert(1)</script><strong>site</strong></p>",
        "sort": 10,
        "is_active": true,
        "seo_title": "About sites",
        "seo_description": "What they are",
        "seo_no_index": true,
        "secondary": { "it": {
            "title": "Siti",
            "slug": "siti",
            "description": "<p>Un <em>sito</em><script>alert(1)</script></p>",
            "seo_title": "Informazioni",
            "seo_description": "Che cosa sono",
            "seo_no_index": false
        } }
    })
}

/// The payload with `changes` in place of its values.
fn payload_with(changes: Value) -> Value {
    let mut input = payload();
    input
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    input
}

async fn category(title: &str, parent_id: Option<u64>, sort: Option<i32>) -> laravel::Result<u64> {
    let category = create!(Category {
        parent_id: parent_id,
        sort: sort,
        is_active: true,
    })
    .await?;
    for (locale, prefix) in [("en", ""), ("it", "Categoria ")] {
        create!(CategoryTranslation {
            category_id: category.id,
            locale: locale,
            title: format!("{prefix}{title}"),
            slug: format!("{}-{locale}", title.to_lowercase()),
        })
        .await?;
    }
    Ok(category.id)
}

/// Every stored value of the record and its translations.
async fn stored(id: u64) -> laravel::Result<Value> {
    let category = Category::find_or_fail(id).await?;
    let texts = category
        .translations()
        .order_by(CategoryTranslation::locale)
        .get()
        .await?;
    Ok(json!([category, texts]))
}

async fn parent_of(id: u64) -> laravel::Result<Option<u64>> {
    Ok(Category::find_or_fail(id).await?.parent_id)
}

async fn text(id: u64, locale: &str) -> laravel::Result<CategoryTranslation> {
    let category = Category::find_or_fail(id).await?;
    Ok(category.translation_in(locale).await?.expect("the translation"))
}

#[laravel::test]
async fn projects_link_the_categories_in_their_sidebar_group(app: Application) -> laravel::Result<()> {
    for role in ["su", "admin", "user"] {
        let session = login(&app, role).await?;
        app.get(LIST)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .satisfies("sections", |sections: Vec<Value>| {
                let section = |key: &str| sections.iter().find(|section| section["key"] == key).unwrap();
                section("projects")["submenu"][0]["key"] == "categories" && section("categories")["topBar"] == false
            });
    }
    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_columns_and_values(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = category("Sites", None, Some(10)).await?;
    for _ in 0..2 {
        create!(Product::factory() { category_id: Some(id) }).await?;
    }
    let mut shown = Category::find_or_fail(id).await?;
    update!(shown {
        created_at: at("2026-12-01T08:00:00Z"),
        updated_at: at("2026-12-02T08:00:00Z")
    })
    .await?;

    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| (column["key"].as_str().unwrap(), column["orderable"] == true))
                .collect::<Vec<_>>()
                == [
                    ("id", true),
                    ("image", false),
                    ("title", true),
                    ("slug", true),
                    ("products_count", true),
                    ("is_active", true),
                    ("sort", true),
                    ("created_at", true),
                    ("updated_at", true),
                ]
        })
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells
                .iter()
                .filter(|cell| cell["edit"].is_object())
                .map(|cell| cell["column"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["is_active", "sort"]
        })
        .equals("search.fields", json!([]))
        .equals("rows.0.label", "Sites")
        .equals("rows.0.cells.0.value", id)
        .equals("rows.0.cells.1.value", Value::Null)
        .equals("rows.0.cells.2.value", "Sites")
        .equals("rows.0.cells.3.value", "sites-en")
        .equals("rows.0.cells.4.value", 2)
        .equals("rows.0.cells.5.value", true)
        .equals("rows.0.cells.6.value", 10)
        .equals("rows.0.cells.7.value", "01/12/2026")
        .equals("rows.0.cells.8.value", "02/12/2026")
        .satisfies("actions", |actions: Vec<Value>| {
            actions
                .iter()
                .map(|action| action["key"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["create"]
        })
        .satisfies("rows.0.actions", |actions: Vec<Value>| {
            actions
                .iter()
                .map(|action| action["key"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["edit", "delete"]
        });
    Ok(())
}

/// A missing value sorts below every other.
#[laravel::test]
async fn the_list_sorts_by_position_first_and_by_every_orderable_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let b = category("B", None, Some(20)).await?;
    let c = category("C", None, None).await?;
    let a = category("A", None, Some(10)).await?;
    for (id, active, slug, created_at, updated_at) in [
        (b, false, Some("y"), "2026-12-01T08:00:00Z", "2026-12-06T08:00:00Z"),
        (c, true, None, "2026-12-02T08:00:00Z", "2026-12-05T08:00:00Z"),
        (a, true, Some("z"), "2026-12-03T08:00:00Z", "2026-12-04T08:00:00Z"),
    ] {
        let mut text = text(id, "en").await?;
        update!(text {
            slug: slug.map(str::to_owned)
        })
        .await?;
        let mut category = Category::find_or_fail(id).await?;
        update!(category {
            is_active: active,
            created_at: at(created_at),
            updated_at: at(updated_at)
        })
        .await?;
    }
    for id in [a, b, b] {
        create!(Product::factory() { category_id: Some(id) }).await?;
    }

    assert_eq!(ids(&app.get(LIST).with_cookies_from(&session).await), [c, a, b]);
    for (column, ascending, descending) in [
        ("id", [b, c, a], [a, c, b]),
        ("title", [a, b, c], [c, b, a]),
        ("slug", [c, b, a], [a, b, c]),
        ("products_count", [c, a, b], [b, a, c]),
        ("sort", [c, a, b], [b, a, c]),
        ("created_at", [b, c, a], [a, c, b]),
        ("updated_at", [a, c, b], [b, c, a]),
    ] {
        for (direction, expected) in [("asc", ascending), ("desc", descending)] {
            let page = app
                .get(format!("{LIST}?order_by[]={column}&order_type[]={direction}"))
                .with_cookies_from(&session)
                .await;
            assert_eq!(ids(&page), expected, "{column} {direction}");
        }
    }
    for (direction, place) in [("asc", 0), ("desc", 2)] {
        let page = app
            .get(format!("{LIST}?order_by[]=is_active&order_type[]={direction}"))
            .with_cookies_from(&session)
            .await;
        assert_eq!(ids(&page)[place], b, "is_active {direction}");
    }
    Ok(())
}

#[laravel::test]
async fn the_form_draws_the_field_spec(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (sites, apps) = (
        category("Sites", None, None).await?,
        category("Apps", None, None).await?,
    );
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "categories")
        .satisfies("fields", |fields: Vec<Value>| {
            fields
                .iter()
                .map(|field| {
                    json!([
                        field["key"],
                        field["kind"],
                        field["label"],
                        field["required"],
                        field["perLocale"],
                        field["tab"]
                    ])
                })
                .collect::<Vec<_>>()
                == [
                    json!(["parent_id", "parentTree", "field.category", false, false, "content"]),
                    json!(["title", "input", "field.title", true, true, "content"]),
                    json!(["slug", "clearableInput", "field.slug", false, true, "content"]),
                    json!(["description", "richText", "field.description", false, true, "content"]),
                    json!(["image_media_id", "imageUpload", "field.image", false, false, "content"]),
                    json!(["sort", "integer", "field.sort", false, false, "content"]),
                    json!(["is_active", "checkbox", "field.isActive", false, false, "content"]),
                    json!(["seo_title", "countedText", "seo.title", false, true, "seo"]),
                    json!(["seo_description", "countedText", "seo.description", false, true, "seo"]),
                    json!(["seo_no_index", "switch", "seo.noIndex", false, true, "seo"]),
                ]
        })
        .equals(
            "fields.0.options",
            json!([
                { "value": null, "label": "", "disabled": false },
                { "value": sites, "label": "Sites", "disabled": false },
                { "value": apps, "label": "Apps", "disabled": false },
            ]),
        )
        .equals("values.parent_id", Value::Null)
        .equals("values.title", "")
        .equals("values.sort", Value::Null)
        .equals("values.is_active", false)
        .equals("values.seo_no_index", false);
    Ok(())
}

#[laravel::test]
async fn a_category_is_created_and_reopened_in_both_languages(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let parent = category("Parent", None, None).await?;
    let response = authenticated(
        app.post(CREATE).json(payload_with(json!({ "parent_id": parent }))),
        &session,
    )
    .await;
    let created = Category::query().filter(Category::id.ne(parent)).sole().await?;
    response.assert_redirect_to(edit(created.id));
    assert_eq!(
        (created.parent_id, created.sort, created.is_active),
        (Some(parent), Some(10), true)
    );

    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("title", "Sites")
        .equals("values.parent_id", parent)
        .equals("values.title", "Sites")
        .equals("values.slug", "sites")
        .equals("values.description", "<p>A <strong>site</strong></p>")
        .equals("values.sort", 10)
        .equals("values.is_active", true)
        .equals("values.seo_title", "About sites")
        .equals("values.seo_description", "What they are")
        .equals("values.seo_no_index", true)
        .equals("values.secondary.it.title", "Siti")
        .equals("values.secondary.it.slug", "siti")
        .equals("values.secondary.it.description", "<p>Un <em>sito</em></p>")
        .equals("values.secondary.it.seo_title", "Informazioni")
        .equals("values.secondary.it.seo_description", "Che cosa sono")
        .equals("values.secondary.it.seo_no_index", false);
    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_what_it_omits_and_clears_what_it_empties(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let parent = category("Parent", None, None).await?;
    let id = category("Child", Some(parent), None).await?;
    authenticated(
        app.put(edit(id)).json(payload_with(json!({ "parent_id": parent }))),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));

    let mut expected = stored(id).await?;
    authenticated(
        app.put(edit(id))
            .json(json!({ "title": "Websites", "is_active": true })),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    let saved = stored(id).await?;
    expected[0]["updated_at"] = saved[0]["updated_at"].clone();
    expected[1][0]["updated_at"] = saved[1][0]["updated_at"].clone();
    expected[1][0]["title"] = json!("Websites");
    assert_eq!(saved, expected);

    authenticated(
        app.put(edit(id)).json(json!({
            "parent_id": "", "title": "Websites", "slug": "", "description": "", "sort": "", "is_active": false,
            "seo_title": "", "seo_description": "", "seo_no_index": false,
            "secondary": { "it": { "title": "", "slug": "", "description": "", "seo_title": "", "seo_description": "", "seo_no_index": false } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    let cleared = Category::find_or_fail(id).await?;
    assert_eq!(
        (cleared.parent_id, cleared.sort, cleared.is_active),
        (None, None, false)
    );
    let text = text(id, "en").await?;
    assert_eq!(text.slug.as_deref(), Some("websites"));
    assert_eq!(
        (text.description, text.seo_title, text.seo_description),
        (None, None, None)
    );
    assert!(!text.seo_no_index);
    assert_eq!(cleared.translations().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_refused_save_changes_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let id = category("Kept", None, Some(1)).await?;
    let before = stored(id).await?;
    let long = "a".repeat(256);
    for (field, value) in [
        ("title", json!("")),
        ("title", json!(long)),
        ("sort", json!(-1)),
        ("seo_title", json!(long)),
        ("seo_description", json!(long)),
        ("parent_id", json!(999_999)),
        ("parent_id", json!(u64::MAX)),
    ] {
        for request in [app.post(CREATE), app.put(edit(id))] {
            authenticated(request.json(payload_with(json!({ field: value }))), &session)
                .await
                .assert_invalid(&[field]);
        }
    }
    authenticated(
        app.put(edit(id)).json(payload_with(json!({ "parent_id": 999_999 }))),
        &session,
    )
    .await
    .assert_invalid_messages(&[("parent_id", "form.invalidCategory")]);
    assert_eq!(Category::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn a_blank_slug_comes_from_the_title_and_stays_unique_in_its_language(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let blank =
        json!({ "title": "Web Sites", "slug": "", "is_active": true, "secondary": { "it": { "title": "Web Sites" } } });
    for _ in 0..2 {
        authenticated(app.post(CREATE).json(blank.clone()), &session)
            .await
            .assert_redirect();
    }
    let made = Category::query().order_by(Category::id).pluck(Category::id).await?;
    for locale in ["en", "it"] {
        assert_eq!(text(made[0], locale).await?.slug.as_deref(), Some("web-sites"));
        assert_eq!(text(made[1], locale).await?.slug.as_deref(), Some("web-sites-2"));
    }

    // A slug typed by hand is never changed: one already taken is refused.
    let taken = json!({ "title": "Other", "slug": "web-sites", "is_active": true });
    authenticated(app.post(CREATE).from(CREATE).json(taken), &session)
        .await
        .assert_invalid(&["slug"]);
    assert_eq!(Category::query().count().await?, 2);

    authenticated(
        app.put(edit(made[0]))
            .json(json!({ "title": "Renamed", "is_active": true })),
        &session,
    )
    .await
    .assert_redirect_to(edit(made[0]));
    assert_eq!(text(made[0], "en").await?.slug.as_deref(), Some("web-sites"));
    Ok(())
}

#[laravel::test]
async fn a_category_never_sits_under_itself_or_its_descendants(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let root = category("Root", None, None).await?;
    let child = category("Child", Some(root), None).await?;
    let grandchild = category("Grandchild", Some(child), None).await?;
    let other = category("Other", None, None).await?;

    // The record and its descendants are listed but cannot be picked.
    for (id, disabled) in [(root, vec![root, child, grandchild]), (child, vec![child, grandchild])] {
        app.get(edit(id))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .satisfies("fields.0.options", |options: Vec<Value>| {
                options.len() == 5
                    && options
                        .iter()
                        .filter(|option| option["disabled"] == true)
                        .filter_map(|option| option["value"].as_u64())
                        .collect::<Vec<_>>()
                        == disabled
            });
    }
    for parent in [root, child, grandchild] {
        authenticated(
            app.put(edit(root)).json(payload_with(json!({ "parent_id": parent }))),
            &session,
        )
        .await
        .assert_invalid_messages(&[("parent_id", "form.categoryCycle")]);
    }
    assert_eq!(parent_of(root).await?, None);
    assert_eq!(text(root, "en").await?.title, "Root");

    authenticated(
        app.put(edit(child)).json(payload_with(json!({ "parent_id": other }))),
        &session,
    )
    .await
    .assert_redirect_to(edit(child));
    assert_eq!(parent_of(child).await?, Some(other));
    assert_eq!(parent_of(grandchild).await?, Some(child));
    Ok(())
}

#[laravel::test]
async fn the_parent_tree_keeps_an_untitled_category_and_disables_the_record_and_its_descendants(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let root = category("Root", None, Some(1)).await?;
    let untitled = create!(Category {
        parent_id: root,
        is_active: false,
    })
    .await?
    .id;
    let leaf = category("Leaf", Some(untitled), None).await?;
    let other = category("Other", None, Some(2)).await?;

    app.get(edit(root))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("fields.0.kind", "parentTree")
        .equals(
            "fields.0.options",
            json!([
                { "value": null, "label": "", "disabled": false },
                { "value": root, "label": "Root", "disabled": true },
                { "value": untitled, "label": format!("|____Untitled #{untitled}"), "disabled": true },
                { "value": leaf, "label": "|______Leaf", "disabled": true },
                { "value": other, "label": "Other", "disabled": false },
            ]),
        );
    Ok(())
}

#[laravel::test]
async fn the_parent_tree_reads_the_categories_with_one_query(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let queries = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&queries);
    db::listen(move |query| seen.lock().expect("unpoisoned").push(query.sql.to_string()));
    let load = async || {
        queries.lock().expect("unpoisoned").clear();
        app.get(CREATE).with_cookies_from(&session).await.assert_ok();
        queries.lock().expect("unpoisoned").clone()
    };

    let alone = load().await.len();
    let root = category("Root", None, None).await?;
    category("Child", Some(root), None).await?;
    let reads = load().await;

    assert_eq!(reads.len(), alone);
    assert_eq!(
        reads
            .iter()
            .filter(|sql| sql.contains("categories") || sql.contains("category_translations"))
            .count(),
        1
    );
    Ok(())
}

#[laravel::test]
async fn reciprocal_moves_sent_together_never_both_succeed(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let first = category("First", None, None).await?;
    let second = category("Second", None, None).await?;
    let moved = |id: u64, parent: u64, title: &str| {
        let slug = title.to_lowercase();
        authenticated(
            app.put(edit(id)).from(&edit(id)).json(payload_with(json!({
                "parent_id": parent,
                "title": title,
                "slug": slug,
                "secondary": null,
            }))),
            &session,
        )
    };

    let _ = tokio::join!(async { moved(first, second, "First").await }, async {
        moved(second, first, "Second").await
    },);

    let links = [parent_of(first).await?, parent_of(second).await?];
    assert!(
        links == [Some(second), None] || links == [None, Some(first)],
        "{links:?}"
    );
    Ok(())
}

#[laravel::test]
async fn deleting_a_category_moves_its_children_to_the_root_and_unfiles_its_projects(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let single = category("Single", None, None).await?;
    let single_child = category("Single child", Some(single), None).await?;
    let bulk = category("Bulk", None, None).await?;
    let bulk_child = category("Bulk child", Some(bulk), None).await?;
    let bulk_grandchild = category("Bulk grandchild", Some(bulk_child), None).await?;
    let mut project = Project::factory().create().await?;
    update!(project {
        category_id: Some(single)
    })
    .await?;

    authenticated(app.delete(row(single)).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    assert_eq!(parent_of(single_child).await?, None);
    assert_eq!(Project::find_or_fail(project.id).await?.category_id, None);

    authenticated(
        app.delete(LIST).from(LIST).json(json!({ "ids": [bulk, bulk_child] })),
        &session,
    )
    .await
    .assert_redirect_to(LIST);
    assert_eq!(
        Category::query().order_by(Category::id).pluck(Category::id).await?,
        [single_child, bulk_grandchild]
    );
    assert_eq!(parent_of(bulk_grandchild).await?, None);
    assert_eq!(CategoryTranslation::query().count().await?, 4);
    Ok(())
}

#[laravel::test]
async fn inline_edits_change_only_their_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = category("Inline", None, Some(1)).await?;
    let patch = |field: &str, value: Value| {
        authenticated(
            app.patch(row(id))
                .from(LIST)
                .json(json!({ "field": field, "value": value })),
            &session,
        )
    };

    let mut expected = stored(id).await?;
    for (field, value) in [("is_active", json!(false)), ("sort", json!(7))] {
        patch(field, value.clone()).await.assert_redirect_to(LIST);
        let saved = stored(id).await?;
        expected[0][field] = value;
        expected[0]["updated_at"] = saved[0]["updated_at"].clone();
        assert_eq!(saved, expected, "{field}");
    }
    for (field, value, message) in [
        ("sort", json!(-1), "list.sortInvalid"),
        ("sort", json!(""), "list.sortInvalid"),
        ("is_active", json!("maybe"), "list.booleanInvalid"),
    ] {
        patch(field, value).await.assert_invalid_messages(&[(field, message)]);
    }
    for field in ["title", "slug", "parent_id", "image_media_id", "created_at"] {
        patch(field, json!("x")).await.assert_forbidden();
    }
    assert_eq!(stored(id).await?, expected);
    Ok(())
}

#[laravel::test]
async fn the_form_attaches_keeps_replaces_and_clears_the_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, "user").await?;
    let image = |name: &str| Attachment::fake_image(name, 64, 48);
    send(
        &app,
        &session,
        UPLOAD,
        Attachment::from_data(PDF.to_vec(), "scheda.pdf".to_owned()),
    )
    .await
    .assert_invalid(&["file"]);
    let images = [
        upload_media(&app, &session, UPLOAD, image("first.png")).await,
        upload_media(&app, &session, UPLOAD, image("second.png")).await,
    ];
    let taken = upload_media(&app, &session, UPLOAD, image("taken.png")).await;
    create!(Project::factory() { image_media_id: Some(taken) }).await?;
    for refused in [taken, 999_999] {
        authenticated(
            app.post(CREATE)
                .json(payload_with(json!({ "image_media_id": refused }))),
            &session,
        )
        .await
        .assert_invalid(&["image_media_id"]);
    }
    app.assert_database_empty("categories").await;

    authenticated(
        app.post(CREATE)
            .json(payload_with(json!({ "image_media_id": images[0] }))),
        &session,
    )
    .await
    .assert_redirect();
    let id = Category::query().sole().await?.id;
    app.get(edit(id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.image_media_id", images[0])
        .equals("fields.4.uploadUrl", absolute(UPLOAD))
        .equals("fields.4.stored.name", "first.png");
    app.get(LIST).with_cookies_from(&session).await.assert_inertia().equals(
        "rows.0.cells.1.value",
        json!({
            "thumbnail": absolute(&format!("/media/images/cache/categories/first.png-{}-admin.jpg", images[0])),
            "url": absolute("/media/images/categories/first.png"),
        }),
    );

    for (input, expected) in [
        (payload(), Some(images[0])),
        (payload_with(json!({ "image_media_id": images[1] })), Some(images[1])),
        (payload_with(json!({ "image_media_id": null })), None),
    ] {
        authenticated(app.put(edit(id)).json(input), &session)
            .await
            .assert_redirect_to(edit(id));
        assert_eq!(Category::find_or_fail(id).await?.image_media_id, expected);
    }
    disk.assert_exists("images/categories/first.png").await;
    assert_eq!(Media::query().count().await?, 3);
    Ok(())
}

#[laravel::test]
async fn guests_and_admin_users_without_the_role_are_refused(app: Application) -> laravel::Result<()> {
    let id = category("Kept", None, Some(1)).await?;
    let before = stored(id).await?;
    let requests = || {
        [
            app.get(LIST),
            app.get(CREATE),
            app.get(edit(id)),
            app.post(CREATE).json(payload()),
            app.put(edit(id)).json(payload()),
            app.patch(row(id)).json(json!({ "field": "sort", "value": 3 })),
            app.delete(row(id)),
            app.delete(LIST).json(json!({ "ids": [id] })),
        ]
    };
    for request in [
        app.get(LIST),
        app.get(CREATE),
        app.get(edit(id)),
        app.post(CREATE),
        app.put(edit(id)),
        app.patch(row(id)),
        app.delete(row(id)),
        app.delete(LIST),
    ] {
        request.await.assert_redirect_to(LOGIN);
    }
    let refused = login(&app, "Guest").await?;
    for (place, request) in requests().into_iter().enumerate() {
        let response = authenticated(request, &refused).await;
        if place < 5 {
            response.assert_redirect_to(DASHBOARD);
        } else {
            response.assert_forbidden();
        }
    }
    authenticated(app.post(UPLOAD), &refused).await.assert_forbidden();
    assert_eq!(Category::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn a_missing_category_is_not_found(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let missing = category("Kept", None, None).await? + 1;
    for request in [
        app.get(edit(missing)),
        app.put(edit(missing)).json(payload()),
        app.patch(row(missing)).json(json!({ "field": "sort", "value": 3 })),
        app.delete(row(missing)),
    ] {
        authenticated(request, &session).await.assert_not_found();
    }
    assert_eq!(Category::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_category_without_primary_text_stays_in_the_list(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = category("Sites", None, None).await?;
    CategoryTranslation::query()
        .filter(CategoryTranslation::category_id.eq(id))
        .filter(CategoryTranslation::locale.eq("en"))
        .delete()
        .await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("rows.0.id", id);
    Ok(())
}

#[laravel::test]
async fn every_allowed_role_may_do_every_action(app: Application) -> laravel::Result<()> {
    for role in ["su", "admin", "user"] {
        let session = login(&app, role).await?;
        for page in [LIST, CREATE] {
            app.get(page).with_cookies_from(&session).await.assert_ok();
        }
        authenticated(app.post(CREATE).json(payload()), &session)
            .await
            .assert_redirect();
        let id = Category::query().sole().await?.id;
        app.get(edit(id)).with_cookies_from(&session).await.assert_ok();
        authenticated(app.put(edit(id)).json(payload()), &session)
            .await
            .assert_redirect_to(edit(id));
        authenticated(
            app.patch(row(id))
                .from(LIST)
                .json(json!({ "field": "sort", "value": 3 })),
            &session,
        )
        .await
        .assert_redirect_to(LIST);
        assert_eq!(Category::find_or_fail(id).await?.sort, Some(3), "{role}");
        authenticated(app.delete(row(id)), &session).await.assert_redirect();
        let selected = [category("One", None, None).await?, category("Two", None, None).await?];
        authenticated(app.delete(LIST).json(json!({ "ids": selected })), &session)
            .await
            .assert_redirect();
        app.assert_database_empty("categories").await;
        app.assert_database_empty("category_translations").await;
    }
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn the_list_and_the_parents_show_the_primary_language(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = category("Sites", None, None).await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("rows.0.label", "Categoria Sites")
        .equals("rows.0.cells.3.value", "sites-it");
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals(
            "fields.0.options",
            json!([
                { "value": null, "label": "", "disabled": false },
                { "value": id, "label": "Categoria Sites", "disabled": false },
            ]),
        );
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn a_website_with_one_language_has_no_second_panel(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE).json(payload()), &session)
        .await
        .assert_redirect();
    let created = Category::query().sole().await?;
    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .missing("values.secondary");
    assert_eq!(created.translations().count().await?, 1);
    Ok(())
}
