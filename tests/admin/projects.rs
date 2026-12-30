use crate::common::{
    PDF, absolute, at, authenticated, ids, login, login_in_italian, primary_italian, send, single_website_locale,
    upload_media,
};
use app::models::{Article, Category, CategoryTranslation, Media, Project, ProjectTranslation, Tag, TagTranslation};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::{db, storage};
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const DASHBOARD: &str = "/admin-era";
const LIST: &str = "/admin-era/list/projects";
const CREATE: &str = "/admin-era/create/projects";
const UPLOAD: &str = "/admin-era/media/projects/image_media_id";
const UPLOAD_DOC: &str = "/admin-era/media/projects/doc_media_id";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/projects/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn payload() -> Value {
    json!({
        "title": "Big launch",
        "subtitle": "At last",
        "slug": "launch",
        "description": "<p>A <script>alert(1)</script><strong>launch</strong></p>",
        "tags": [],
        "category_id": null,
        "abstract": "<p>In <em>short</em><script>alert(1)</script></p>",
        "permalink": "projects/launch",
        "video": "3LXr89pMU2Q",
        "sort": 10,
        "is_active": true,
        "seo_title": "About it",
        "seo_description": "What it is",
        "seo_no_index": true,
        "secondary": { "it": {
            "title": "Grande lancio",
            "subtitle": "Finalmente",
            "slug": "lancio",
            "abstract": "<p>In <em>breve</em><script>alert(1)</script></p>",
            "permalink": "progetti/lancio",
            "description": "<p>Un <em>lancio</em><script>alert(1)</script></p>",
            "seo_title": "Informazioni",
            "seo_description": "Che cosa è",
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

async fn project(title: &str, sort: Option<i32>) -> laravel::Result<Project> {
    let project = create!(Project { sort: sort }).await?;
    for (locale, prefix) in [("en", ""), ("it", "Titolo ")] {
        create!(ProjectTranslation {
            project_id: project.id,
            locale: locale,
            title: format!("{prefix}{title}"),
            slug: format!("{}-{locale}", title.to_lowercase()),
            description: "<p>Text</p>",
        })
        .await?;
    }
    Ok(project)
}

async fn tag(title: &str) -> laravel::Result<u64> {
    let tag = create!(Tag {
        slug: Some(title.to_lowercase())
    })
    .await?;
    for (locale, prefix) in [("en", ""), ("it", "Etichetta ")] {
        create!(TagTranslation {
            tag_id: tag.id,
            locale: locale,
            title: format!("{prefix}{title}")
        })
        .await?;
    }
    Ok(tag.id)
}

async fn category(title: &str) -> laravel::Result<u64> {
    let category = create!(Category { is_active: true }).await?;
    for (locale, prefix) in [("en", ""), ("it", "Categoria ")] {
        create!(CategoryTranslation {
            category_id: category.id,
            locale: locale,
            title: format!("{prefix}{title}")
        })
        .await?;
    }
    Ok(category.id)
}

async fn tags_of(id: u64) -> laravel::Result<Vec<u64>> {
    Project::find_or_fail(id)
        .await?
        .tags()
        .query()
        .order_by(Tag::id)
        .pluck(Tag::id)
        .await
}

/// Every stored value of the record, its translations and its tags.
async fn stored(id: u64) -> laravel::Result<Value> {
    let project = Project::find_or_fail(id).await?;
    let texts = project
        .translations()
        .order_by(ProjectTranslation::locale)
        .get()
        .await?;
    Ok(json!([project, texts, tags_of(id).await?]))
}

async fn text(id: u64, locale: &str) -> laravel::Result<ProjectTranslation> {
    let project = Project::find_or_fail(id).await?;
    Ok(project.translation_in(locale).await?.expect("the translation"))
}

#[laravel::test]
async fn the_list_shows_the_columns_actions_and_values(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "user").await?;
    let (second, first) = (tag("Beta").await?, tag("Alfa").await?);
    let mut shown = project("First", Some(10)).await?;
    shown.tags().sync(&[first, second]).await?;
    update!(shown {
        category_id: Some(category("Sites").await?),
        created_at: at("2026-12-01T08:00:00Z"),
        updated_at: at("2026-12-02T08:00:00Z")
    })
    .await?;

    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section", json!({ "key": "projects", "label": "section.projects" }))
        .equals("selectable", true)
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| (column["key"].as_str().unwrap(), column["orderable"] == true))
                .collect::<Vec<_>>()
                == [
                    ("id", true),
                    ("category", false),
                    ("tags", false),
                    ("image", false),
                    ("title", true),
                    ("is_active", true),
                    ("sort", true),
                    ("created_at", true),
                    ("updated_at", true),
                ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| column["mobile"].as_str().unwrap())
                .collect::<Vec<_>>()
                == [
                    "meta", "meta", "meta", "media", "title", "control", "hidden", "hidden", "hidden",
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
        .equals("rows.0.label", "First")
        .equals("rows.0.cells.0.value", shown.id)
        .equals("rows.0.cells.1.value", "Sites")
        .equals("rows.0.cells.2.value", "Beta Alfa")
        .equals("rows.0.cells.3.value", Value::Null)
        .equals("rows.0.cells.4.value", "First")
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

#[laravel::test]
async fn the_dashboard_counts_the_projects_and_the_list_refuses_an_unlisted_page_size(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    Project::factory().count(2).create().await?;
    app.get(DASHBOARD)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("sectionCounts.projects", 2);
    for (requested, used) in [(5, 5), (7, 25)] {
        app.get(format!("{LIST}?per_page={requested}"))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("pagination.perPage", used)
            .equals("pagination.pageSizes", json!([5, 25, 50, 100, 250, 500]));
    }
    Ok(())
}

/// A missing value sorts below every other.
#[laravel::test]
async fn the_list_sorts_by_position_first_and_by_every_orderable_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut b = project("B", Some(20)).await?;
    let mut c = project("C", None).await?;
    let mut a = project("A", Some(10)).await?;
    update!(b {
        is_active: false,
        created_at: at("2026-12-01T08:00:00Z"),
        updated_at: at("2026-12-06T08:00:00Z")
    })
    .await?;
    update!(c {
        created_at: at("2026-12-02T08:00:00Z"),
        updated_at: at("2026-12-05T08:00:00Z")
    })
    .await?;
    update!(a {
        created_at: at("2026-12-03T08:00:00Z"),
        updated_at: at("2026-12-04T08:00:00Z")
    })
    .await?;
    let (a, b, c) = (a.id, b.id, c.id);

    assert_eq!(ids(&app.get(LIST).with_cookies_from(&session).await), [c, a, b]);
    for (column, ascending, descending) in [
        ("id", [b, c, a], [a, c, b]),
        ("title", [a, b, c], [c, b, a]),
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
    app.get(format!(
        "{LIST}?order_by[]=is_active&order_by[]=title&order_by[]=sort&order_by[]=id&order_type[]=desc"
    ))
    .with_cookies_from(&session)
    .await
    .assert_inertia()
    .satisfies("columns", |columns: Vec<Value>| {
        columns
            .iter()
            .filter(|column| !column["sortDirection"].is_null())
            .map(|column| column["key"].as_str().unwrap())
            .collect::<Vec<_>>()
            == ["title", "is_active", "sort"]
    });
    Ok(())
}

#[laravel::test]
async fn guests_and_admin_users_without_the_role_are_refused(app: Application) -> laravel::Result<()> {
    let id = project("Kept", Some(1)).await?.id;
    let before = stored(id).await?;
    let requests = [
        app.get(LIST),
        app.get(CREATE),
        app.get(edit(id)),
        app.post(CREATE).json(payload()),
        app.put(edit(id)).json(payload()),
        app.patch(row(id)).json(json!({ "field": "sort", "value": 3 })),
        app.delete(row(id)),
        app.delete(LIST).json(json!({ "ids": [id] })),
    ];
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
    let session = login(&app, "Guest").await?;
    for (place, request) in requests.into_iter().enumerate() {
        let response = authenticated(request, &session).await;
        if place < 5 {
            response.assert_redirect_to(DASHBOARD);
        } else {
            response.assert_forbidden();
        }
    }
    authenticated(app.post(UPLOAD), &session).await.assert_forbidden();
    assert_eq!(Project::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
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
        let id = Project::query().sole().await?.id;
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
        assert_eq!(Project::find_or_fail(id).await?.sort, Some(3), "{role}");
        authenticated(app.delete(row(id)).from(LIST), &session)
            .await
            .assert_redirect_to(LIST);
        let selected = [project("One", None).await?.id, project("Two", None).await?.id];
        authenticated(app.delete(LIST).from(LIST).json(json!({ "ids": selected })), &session)
            .await
            .assert_redirect_to(LIST);
        app.assert_database_empty("projects").await;
        app.assert_database_empty("project_translations").await;
    }
    Ok(())
}

#[laravel::test]
async fn deleting_a_project_removes_its_links_and_leaves_the_tags_and_the_other_projects(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let shared = tag("Shared").await?;
    let kept = project("Kept", Some(1)).await?;
    let single = project("Single", Some(2)).await?;
    let selected = [project("One", None).await?, project("Two", None).await?];
    for tagged in [&kept, &single, &selected[0]] {
        tagged.tags().sync(&[shared]).await?;
    }
    let before = stored(kept.id).await?;

    for request in [
        app.get(edit(999_999)),
        app.put(edit(999_999)).json(payload()),
        app.delete(row(999_999)),
    ] {
        authenticated(request, &session).await.assert_not_found();
    }
    authenticated(app.delete(row(single.id)), &session)
        .await
        .assert_redirect();
    assert_eq!(Project::query().count().await?, 3);
    let chosen: Vec<_> = selected.iter().map(|project| project.id).collect();
    authenticated(app.delete(LIST).json(json!({ "ids": chosen })), &session)
        .await
        .assert_redirect();

    assert_eq!(Project::query().sole().await?.id, kept.id);
    assert_eq!(stored(kept.id).await?, before);
    app.assert_database_count("project_tag", 1).await;
    assert!(Tag::find(shared).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn deleting_a_tag_leaves_its_projects(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (removed, kept) = (tag("Removed").await?, tag("Kept").await?);
    let id = project("Tagged", None).await?.id;
    Project::find_or_fail(id).await?.tags().sync(&[removed, kept]).await?;

    authenticated(app.delete(format!("/admin-era/list/tags/{removed}")), &session)
        .await
        .assert_redirect();
    assert_eq!(tags_of(id).await?, [kept]);
    Ok(())
}

#[laravel::test]
async fn the_form_draws_the_field_spec(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (rust, ada) = (tag("Rust").await?, tag("Ada").await?);
    let (sites, apps) = (category("Sites").await?, category("Apps").await?);
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "projects")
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
                    json!(["tags", "multipleSelect", "field.tags", true, false, "content"]),
                    json!(["category_id", "select", "field.category", false, false, "content"]),
                    json!(["title", "input", "field.title", true, true, "content"]),
                    json!(["slug", "clearableInput", "field.slug", false, true, "content"]),
                    json!(["subtitle", "input", "field.subtitle", false, true, "content"]),
                    json!(["abstract", "richText", "field.abstract", false, true, "content"]),
                    json!(["description", "richText", "field.description", false, true, "content"]),
                    json!(["image_media_id", "imageUpload", "field.image", false, false, "content"]),
                    json!(["permalink", "input", "field.permalink", false, true, "content"]),
                    json!(["doc_media_id", "documentUpload", "field.doc", false, false, "content"]),
                    json!(["video", "input", "field.video", false, false, "content"]),
                    json!(["sort", "integer", "field.sort", false, false, "content"]),
                    json!(["is_active", "checkbox", "field.isActive", false, false, "content"]),
                    json!(["seo_title", "countedText", "seo.title", false, true, "seo"]),
                    json!(["seo_description", "countedText", "seo.description", false, true, "seo"]),
                    json!(["seo_no_index", "switch", "seo.noIndex", false, true, "seo"]),
                ]
        })
        .equals(
            "fields.0.options",
            json!([{ "value": ada, "label": "Ada" }, { "value": rust, "label": "Rust" }]),
        )
        .equals(
            "fields.1.options",
            json!([{ "value": apps, "label": "Apps" }, { "value": sites, "label": "Sites" }]),
        )
        .equals("values.category_id", Value::Null)
        .equals("values.title", "")
        .equals("values.tags", json!([]))
        .equals("values.sort", Value::Null)
        .equals("values.is_active", false)
        .equals("values.seo_no_index", false);
    Ok(())
}

#[laravel::test]
async fn a_project_is_created_and_reopened_with_both_languages_and_its_tags(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (rust, php) = (tag("Rust").await?, tag("PHP").await?);
    let sites = category("Sites").await?;
    let response = authenticated(
        app.post(CREATE)
            .json(payload_with(json!({ "tags": [php, rust, php], "category_id": sites }))),
        &session,
    )
    .await;
    let created = Project::query().sole().await?;
    response.assert_redirect_to(edit(created.id));
    assert_eq!(
        (created.category_id, created.sort, created.is_active),
        (Some(sites), Some(10), true)
    );
    assert_eq!(tags_of(created.id).await?, [rust, php]);

    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("title", "Big launch")
        .equals("values.category_id", sites)
        .equals("values.title", "Big launch")
        .equals("values.subtitle", "At last")
        .equals("values.slug", "launch")
        .equals("values.description", "<p>A <strong>launch</strong></p>")
        .equals("values.tags", json!([rust, php]))
        .equals("values.abstract", "<p>In <em>short</em></p>")
        .equals("values.permalink", "projects/launch")
        .equals("values.video", "3LXr89pMU2Q")
        .equals("values.sort", 10)
        .equals("values.is_active", true)
        .equals("values.seo_title", "About it")
        .equals("values.seo_description", "What it is")
        .equals("values.seo_no_index", true)
        .equals("values.secondary.it.title", "Grande lancio")
        .equals("values.secondary.it.subtitle", "Finalmente")
        .equals("values.secondary.it.slug", "lancio")
        .equals("values.secondary.it.description", "<p>Un <em>lancio</em></p>")
        .equals("values.secondary.it.abstract", "<p>In <em>breve</em></p>")
        .equals("values.secondary.it.permalink", "progetti/lancio")
        .equals("values.secondary.it.seo_title", "Informazioni")
        .equals("values.secondary.it.seo_description", "Che cosa è")
        .equals("values.secondary.it.seo_no_index", false);
    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_what_it_omits_and_clears_what_it_empties(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (rust, sites) = (tag("Rust").await?, category("Sites").await?);
    authenticated(
        app.post(CREATE)
            .json(payload_with(json!({ "tags": [rust], "category_id": sites }))),
        &session,
    )
    .await
    .assert_redirect();
    let mut created = Project::query().sole().await?;
    let id = created.id;
    let url = edit(id);
    let long_ago = at("2026-12-01T08:00:00Z");
    assert!(created.created_at > long_ago && created.updated_at > long_ago);
    update!(created {
        created_at: long_ago,
        updated_at: long_ago
    })
    .await?;
    let mut expected = stored(id).await?;

    authenticated(
        app.put(&url).json(json!({ "title": "Big launch", "is_active": true })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let saved = stored(id).await?;
    expected[0]["updated_at"] = saved[0]["updated_at"].clone();
    expected[1][0]["updated_at"] = saved[1][0]["updated_at"].clone();
    assert_eq!(saved, expected);

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised", "is_active": false, "category_id": null, "abstract": "", "permalink": "", "subtitle": "", "description": "",
            "tags": [], "video": "", "sort": null,
            "seo_title": "", "seo_description": "", "seo_no_index": false,
            "secondary": { "it": { "title": "Rivista", "subtitle": "", "abstract": "", "permalink": "", "description": "", "seo_no_index": true } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let saved = Project::find_or_fail(id).await?;
    assert_eq!((saved.category_id, saved.sort, saved.is_active), (None, None, false));
    assert!(saved.created_at == long_ago && saved.updated_at > long_ago);
    assert_eq!(saved.video, None);
    assert!(tags_of(id).await?.is_empty());
    let (en, it) = (text(id, "en").await?, text(id, "it").await?);
    assert_eq!(en.permalink.as_deref(), Some("projects/launch"));
    assert_eq!(it.permalink.as_deref(), Some("progetti-di-territorio/lancio"));
    assert_eq!((en.title.as_str(), en.slug.as_deref()), ("Revised", Some("launch")));
    assert_eq!((en.seo_title, en.seo_description, en.seo_no_index), (None, None, false));
    for text in [
        en.subtitle,
        en.r#abstract,
        en.description,
        it.subtitle,
        it.r#abstract,
        it.description,
    ] {
        assert!(text.is_none_or(|text| text.is_empty()));
    }
    assert_eq!((it.title.as_str(), it.slug.as_deref()), ("Rivista", Some("lancio")));
    assert_eq!((it.seo_title.as_deref(), it.seo_no_index), (Some("Informazioni"), true));

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised", "is_active": true,
            "secondary": { "it": {
                "title": "", "subtitle": "", "slug": "", "abstract": "", "description": "", "permalink": "",
                "seo_title": "", "seo_description": "", "seo_no_index": false
            } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    assert!(Project::find_or_fail(id).await?.translation_in("it").await?.is_none());
    assert_eq!(text(id, "en").await?.title, "Revised");
    Ok(())
}

#[laravel::test]
async fn editing_one_language_leaves_the_other_unchanged(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let id = project("Launch", Some(1)).await?.id;
    let (en, it) = (text(id, "en").await?, text(id, "it").await?);

    authenticated(
        app.put(edit(id))
            .json(json!({ "title": "Changed", "description": "<p>Changed</p>", "is_active": true })),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    assert_eq!(json!(text(id, "it").await?), json!(it));

    authenticated(
        app.put(edit(id)).json(json!({
            "title": en.title, "description": en.description, "is_active": true,
            "secondary": { "it": { "title": "Cambiata", "description": "<p>Cambiata</p>" } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    let kept = text(id, "en").await?;
    assert_eq!(
        (kept.title, kept.slug, kept.description),
        (en.title, en.slug, en.description)
    );
    assert_eq!(text(id, "it").await?.title, "Cambiata");
    Ok(())
}

#[laravel::test]
async fn a_blank_slug_comes_from_the_title_and_takes_the_first_free_suffix_of_its_language(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let untitled = json!({ "slug": "", "secondary": { "it": { "title": "Big launch", "slug": "" } } });
    for expected in ["big-launch", "big-launch-2"] {
        authenticated(app.post(CREATE).json(payload_with(untitled.clone())), &session)
            .await
            .assert_redirect();
        let id = Project::query().order_by(Project::id.desc()).first_or_fail().await?.id;
        for locale in ["en", "it"] {
            assert_eq!(text(id, locale).await?.slug.as_deref(), Some(expected), "{locale}");
        }
    }
    let id = Project::query().order_by(Project::id.desc()).first_or_fail().await?.id;
    let save = |changes: Value| authenticated(app.put(edit(id)).from(&edit(id)).json(payload_with(changes)), &session);

    save(json!({ "slug": "chosen", "title": "Other" }))
        .await
        .assert_redirect_to(edit(id));
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("chosen"));
    save(json!({ "slug": "", "title": "Other" }))
        .await
        .assert_redirect_to(edit(id));
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("other"));
    for (changes, field) in [
        (json!({ "slug": "big-launch" }), "slug"),
        (json!({ "slug": "Not a slug" }), "slug"),
        (
            json!({ "secondary": { "it": { "title": "Altro", "slug": "big-launch" } } }),
            "secondary.it.slug",
        ),
    ] {
        save(changes).await.assert_invalid(&[field]);
    }
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("other"));
    Ok(())
}

#[laravel::test]
async fn tags_are_offered_by_title_and_one_without_a_primary_title_only_stays_assigned(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let (rust, php) = (tag("Rust").await?, tag("PHP").await?);
    let untitled = create!(Tag { slug: Some("untitled") }).await?.id;
    create!(TagTranslation {
        tag_id: untitled,
        locale: "it",
        title: "Senza"
    })
    .await?;
    let project = project("Tagged", None).await?;
    project.tags().sync(&[rust, untitled]).await?;
    let id = project.id;

    for page in [CREATE, &edit(id)] {
        app.get(page)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .satisfies("fields", |fields: Vec<Value>| {
                let tags = fields.iter().find(|field| field["key"] == "tags").unwrap();
                tags["options"] == json!([{ "value": php, "label": "PHP" }, { "value": rust, "label": "Rust" }])
            });
    }
    app.get(edit(id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.tags", json!([rust, untitled]));

    let input = json!({ "title": "Tagged", "is_active": true, "tags": [untitled, php] });
    authenticated(app.put(edit(id)).json(input), &session)
        .await
        .assert_redirect_to(edit(id));
    assert_eq!(tags_of(id).await?, [php, untitled]);
    Ok(())
}

#[laravel::test]
async fn the_tags_are_added_replaced_kept_and_removed(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let (rust, php, web) = (tag("Rust").await?, tag("PHP").await?, tag("Web").await?);
    let id = project("Tagged", None).await?.id;
    for (submitted, expected) in [
        (Some(json!([rust])), vec![rust]),
        (Some(json!([rust, web])), vec![rust, web]),
        (None, vec![rust, web]),
        (Some(json!([php])), vec![php]),
        (Some(json!([])), vec![]),
    ] {
        let mut input = json!({ "title": "Tagged", "is_active": true });
        if let Some(tags) = submitted {
            input["tags"] = tags;
        }
        authenticated(app.put(edit(id)).json(input), &session)
            .await
            .assert_redirect_to(edit(id));
        assert_eq!(tags_of(id).await?, expected);
    }

    Project::find_or_fail(id).await?.tags().sync(&[rust]).await?;
    for refused in [json!([rust, 999_999]), json!([u64::MAX])] {
        authenticated(
            app.put(edit(id))
                .from(&edit(id))
                .json(payload_with(json!({ "tags": refused }))),
            &session,
        )
        .await
        .assert_invalid_messages(&[("tags", "form.invalidTags")]);
    }
    assert_eq!(tags_of(id).await?, [rust]);
    assert_eq!(text(id, "en").await?.title, "Tagged");
    Ok(())
}

#[laravel::test]
async fn invalid_values_are_refused_and_change_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let id = project("Kept", Some(5)).await?.id;
    let before = stored(id).await?;
    let long = json!("x".repeat(256));

    for (field, value) in [
        ("category_id", json!(999_999)),
        ("category_id", json!("first")),
        ("title", Value::Null),
        ("title", json!(" ")),
        ("title", long.clone()),
        ("subtitle", long.clone()),
        ("slug", long.clone()),
        ("video", long.clone()),
        ("permalink", long.clone()),
        ("sort", json!(-1)),
        ("sort", json!("first")),
        ("seo_title", long.clone()),
        ("seo_description", long.clone()),
    ] {
        for request in [app.post(CREATE).from(CREATE), app.put(edit(id)).from(&edit(id))] {
            authenticated(request.json(payload_with(json!({ field: value }))), &session)
                .await
                .assert_invalid(&[field]);
        }
    }
    for (secondary, field) in [
        (json!({ "title": "", "subtitle": "Senza" }), "secondary.it.title"),
        (json!({ "title": long }), "secondary.it.title"),
        (json!({ "title": "Titolo", "subtitle": long }), "secondary.it.subtitle"),
        (
            json!({ "title": "Titolo", "permalink": long }),
            "secondary.it.permalink",
        ),
        (
            json!({ "title": "Titolo", "seo_title": long }),
            "secondary.it.seo_title",
        ),
        (
            json!({ "title": "Titolo", "seo_description": long }),
            "secondary.it.seo_description",
        ),
    ] {
        authenticated(
            app.put(edit(id))
                .from(&edit(id))
                .json(payload_with(json!({ "secondary": { "it": secondary } }))),
            &session,
        )
        .await
        .assert_invalid(&[field]);
    }

    assert_eq!(Project::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn each_save_shows_its_notice(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let created = json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "Big launch" } });
    let updated = json!({ "kind": "success", "label": "message.dataUpdated", "params": {} });

    authenticated(app.post(CREATE).json(payload()), &session)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .flash("notice", created);
    let id = Project::query().sole().await?.id;
    for request in [
        app.put(edit(id)).json(payload()),
        app.patch(row(id))
            .from(LIST)
            .json(json!({ "field": "sort", "value": 3 })),
    ] {
        authenticated(request, &session)
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("notice", updated.clone());
    }
    Ok(())
}

#[laravel::test]
async fn a_save_that_fails_on_its_tags_writes_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let refused = tag("Refused").await?;
    let id = project("Kept", Some(5)).await?.id;
    let before = stored(id).await?;
    db::query!("ALTER TABLE project_tag ADD CONSTRAINT not_linked CHECK (tag_id < 0)")
        .statement()
        .await?;

    for request in [app.post(CREATE), app.put(edit(id))] {
        authenticated(request.json(payload_with(json!({ "tags": [refused] }))), &session)
            .await
            .assert_status(500);
    }

    assert_eq!(Project::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn inline_edits_change_only_their_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = project("Inline", Some(1)).await?.id;
    let patch = |field: &str, value: Value| {
        authenticated(
            app.patch(row(id))
                .from(LIST)
                .json(json!({ "field": field, "value": value })),
            &session,
        )
    };

    let mut expected = stored(id).await?;
    for (field, value) in [
        ("is_active", json!(false)),
        ("sort", json!(7)),
        ("is_active", json!(true)),
    ] {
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
    for field in ["title", "slug", "tags", "category_id", "image_media_id", "created_at"] {
        patch(field, json!("x")).await.assert_forbidden();
    }
    assert_eq!(stored(id).await?, expected);
    Ok(())
}

#[laravel::test]
async fn the_form_attaches_keeps_replaces_and_clears_the_image_and_the_document(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, "user").await?;
    let pdf = |name: &str| Attachment::from_data(PDF.to_vec(), name.to_owned());
    let image = |name: &str| Attachment::fake_image(name, 64, 48);
    send(&app, &session, UPLOAD, pdf("scheda.pdf"))
        .await
        .assert_invalid(&["file"]);
    let images = [
        upload_media(&app, &session, UPLOAD, image("first.png")).await,
        upload_media(&app, &session, UPLOAD, image("second.png")).await,
    ];
    let docs = [
        upload_media(&app, &session, UPLOAD_DOC, pdf("first.pdf")).await,
        upload_media(&app, &session, UPLOAD_DOC, pdf("second.pdf")).await,
    ];
    let taken = upload_media(&app, &session, UPLOAD, image("taken.png")).await;
    create!(Article::factory() { image_media_id: Some(taken) }).await?;

    for (field, refused) in [
        ("image_media_id", taken),
        ("image_media_id", docs[0]),
        ("image_media_id", 999_999),
        ("doc_media_id", images[0]),
        ("doc_media_id", 999_999),
    ] {
        authenticated(app.post(CREATE).json(payload_with(json!({ field: refused }))), &session)
            .await
            .assert_invalid(&[field]);
    }
    app.assert_database_empty("projects").await;

    let both = |image: Value, doc: Value| payload_with(json!({ "image_media_id": image, "doc_media_id": doc }));
    authenticated(app.post(CREATE).json(both(json!(images[0]), json!(docs[0]))), &session)
        .await
        .assert_redirect();
    let id = Project::query().sole().await?.id;
    app.get(edit(id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.image_media_id", images[0])
        .equals("values.doc_media_id", docs[0])
        .equals("fields.7.uploadUrl", absolute(UPLOAD))
        .equals("fields.7.stored.name", "first.png")
        .equals("fields.9.uploadUrl", absolute(UPLOAD_DOC))
        .equals("fields.9.stored.name", "first.pdf")
        .equals("fields.7.extensions", json!(["jpeg", "jpg", "png", "gif", "webp"]))
        .equals("fields.7.maxKilobytes", 2048)
        .equals("fields.7.maxDimension", 3000)
        .equals("fields.9.extensions", json!(["pdf", "zip", "doc"]))
        .equals("fields.9.maxKilobytes", 2048);
    app.get(LIST).with_cookies_from(&session).await.assert_inertia().equals(
        "rows.0.cells.3.value",
        json!({
            "thumbnail": absolute(&format!("/media/images/cache/projects/first.png-{}-admin.jpg", images[0])),
            "url": absolute("/media/images/projects/first.png"),
        }),
    );

    // Omitted, replaced, cleared.
    for (input, expected) in [
        (payload(), (Some(images[0]), Some(docs[0]))),
        (both(json!(images[1]), json!(docs[1])), (Some(images[1]), Some(docs[1]))),
        (both(json!(images[1]), Value::Null), (Some(images[1]), None)),
        (both(Value::Null, Value::Null), (None, None)),
    ] {
        authenticated(app.put(edit(id)).json(input), &session)
            .await
            .assert_redirect_to(edit(id));
        let saved = Project::find_or_fail(id).await?;
        assert_eq!((saved.image_media_id, saved.doc_media_id), expected);
    }

    authenticated(app.put(edit(id)).json(both(json!(images[0]), json!(docs[0]))), &session)
        .await
        .assert_redirect_to(edit(id));
    authenticated(app.delete(row(id)), &session).await.assert_redirect();
    disk.assert_exists("images/projects/first.png").await;
    assert_eq!(Media::query().count().await?, 5);

    let detached = project("Detached", None).await?.id;
    authenticated(
        app.put(edit(detached)).json(both(json!(images[0]), json!(docs[0]))),
        &session,
    )
    .await
    .assert_redirect_to(edit(detached));
    for media in [images[0], docs[0]] {
        Media::find_or_fail(media).await?.delete().await?;
    }
    let saved = Project::find_or_fail(detached).await?;
    assert_eq!((saved.image_media_id, saved.doc_media_id), (None, None));
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn the_list_shows_the_primary_language_whatever_the_admin_speaks(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let rust = tag("Rust").await?;
    let mut shown = project("Launch", Some(1)).await?;
    shown.tags().sync(&[rust]).await?;
    update!(shown {
        category_id: Some(category("Sites").await?)
    })
    .await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("rows.0.label", "Titolo Launch")
        .equals("rows.0.cells.1.value", "Categoria Sites")
        .equals("rows.0.cells.2.value", "Etichetta Rust")
        .equals("rows.0.cells.4.value", "Titolo Launch");
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn a_website_with_one_language_has_no_second_panel(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE).json(payload()), &session)
        .await
        .assert_redirect();
    let created = Project::query().sole().await?;
    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("locales", json!(["en"]))
        .missing("values.secondary");
    assert_eq!(created.translations().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_factory_makes_an_active_project_with_a_position_and_its_text(_app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    assert!(project.is_active);
    assert!(project.sort.is_some_and(|sort| (0..=9).contains(&sort)));
    let text = text(project.id, "en").await?;
    assert!(!text.title.is_empty());
    assert!(text.slug.is_some_and(|slug| !slug.is_empty()));
    assert!(text.subtitle.is_some_and(|subtitle| !subtitle.is_empty()));
    assert!(text.description.is_some_and(|description| !description.is_empty()));
    Ok(())
}

#[laravel::test]
async fn the_category_is_chosen_kept_changed_and_cleared(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let (sites, apps) = (category("Sites").await?, category("Apps").await?);
    let id = project("Filed", None).await?.id;
    for (submitted, expected) in [
        (Some(json!(sites)), Some(sites)),
        (None, Some(sites)),
        (Some(json!(apps)), Some(apps)),
        (Some(json!("")), None),
    ] {
        let mut input = json!({ "title": "Filed", "is_active": true });
        if let Some(category) = submitted {
            input["category_id"] = category;
        }
        authenticated(app.put(edit(id)).json(input), &session)
            .await
            .assert_redirect_to(edit(id));
        assert_eq!(Project::find_or_fail(id).await?.category_id, expected);
    }

    for unknown in [json!(999_999), json!(u64::MAX)] {
        authenticated(
            app.put(edit(id))
                .from(&edit(id))
                .json(payload_with(json!({ "category_id": unknown }))),
            &session,
        )
        .await
        .assert_invalid_messages(&[("category_id", "form.invalidCategory")]);
    }
    assert_eq!(text(id, "en").await?.title, "Filed");
    Ok(())
}

#[laravel::test]
async fn deleting_a_category_leaves_its_projects_without_one(_app: Application) -> laravel::Result<()> {
    let removed = Category::factory().create().await?;
    let mut filed = project("Filed", None).await?;
    update!(filed {
        category_id: Some(removed.id)
    })
    .await?;

    removed.delete().await?;

    assert_eq!(Project::find_or_fail(filed.id).await?.category_id, None);
    assert_eq!(CategoryTranslation::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_blank_permalink_is_generated_and_a_written_one_never_changes(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    authenticated(
        app.post(CREATE).json(json!({
            "title": "Big launch", "is_active": true, "permalink": " ", "secondary": { "it": { "title": "Grande lancio" } }
        })),
        &session,
    )
    .await
    .assert_redirect();
    let id = Project::query().sole().await?.id;
    let permalinks =
        async || -> laravel::Result<_> { Ok((text(id, "en").await?.permalink, text(id, "it").await?.permalink)) };
    let generated = (
        Some("projects/big-launch".to_owned()),
        Some("progetti-di-territorio/grande-lancio".to_owned()),
    );
    assert_eq!(permalinks().await?, generated);

    authenticated(
        app.put(edit(id)).json(json!({
            "title": "Big launch", "is_active": true, "slug": "renamed", "permalink": "projects/big-launch",
            "secondary": { "it": { "title": "Grande lancio", "slug": "rinominato" } }
        })),
        &session,
    )
    .await
    .assert_redirect();
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("renamed"));
    assert_eq!(permalinks().await?, generated);
    Ok(())
}
