use crate::common::{
    PDF, absolute, at, authenticated, ids, login, login_in_italian, primary_italian, send, single_website_locale,
    upload_media,
};
use app::admin_list::ListSection;
use app::config::admin_list::FAQS;
use app::models::{Article, Faq, FaqTranslation, Media, TranslationBuilder};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::{db, storage};
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/faqs";
const CREATE: &str = "/admin-era/create/faqs";
const UPLOAD: &str = "/admin-era/media/faqs/image_media_id";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/faqs/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn payload() -> Value {
    json!({
        "title": "What is it?",
        "description": "<p>A <script>alert(1)</script><strong>CMS</strong></p>",
        "sort": 10,
        "is_active": true,
        "seo_title": "About it",
        "seo_description": "What it is",
        "seo_no_index": true,
        "secondary": { "it": {
            "title": "Che cos'è?",
            "description": "<p>Un <em>CMS</em><script>alert(1)</script></p>",
            "seo_title": "Informazioni",
            "seo_description": "Che cosa è",
            "seo_no_index": false
        } }
    })
}

async fn faq(title: &str, sort: Option<i32>) -> laravel::Result<Faq> {
    let faq = create!(Faq { sort: sort }).await?;
    for (locale, prefix) in [("en", ""), ("it", "Titolo ")] {
        create!(FaqTranslation {
            faq_id: faq.id,
            locale: locale,
            title: format!("{prefix}{title}"),
            description: "<p>Answer</p>",
        })
        .await?;
    }
    Ok(faq)
}

/// Every stored value of the record and its translations.
async fn stored(id: u64) -> laravel::Result<Value> {
    let faq = Faq::find_or_fail(id).await?;
    let texts = faq.translations().order_by(FaqTranslation::locale).get().await?;
    Ok(json!([faq, texts]))
}

async fn text(id: u64, locale: &str) -> laravel::Result<FaqTranslation> {
    let faq = Faq::find_or_fail(id).await?;
    Ok(faq.translation_in(locale).await?.expect("the translation"))
}

#[laravel::test]
async fn the_list_shows_the_columns_actions_and_values(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "user").await?;
    let mut first = faq("First", Some(10)).await?;
    update!(first {
        created_at: at("2026-12-01T08:00:00Z"),
        updated_at: at("2026-12-02T08:00:00Z")
    })
    .await?;

    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section", json!({ "key": "faqs", "label": "section.faqs" }))
        .equals("selectable", true)
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| (column["key"].as_str().unwrap(), column["orderable"] == true))
                .collect::<Vec<_>>()
                == [
                    ("id", true),
                    ("image", false),
                    ("title", true),
                    ("is_active", true),
                    ("sort", true),
                    ("created_at", true),
                    ("updated_at", true),
                ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().map(|column| column["mobile"].as_str().unwrap()).collect::<Vec<_>>()
                == ["meta", "media", "title", "control", "hidden", "hidden", "hidden"]
        })
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells
                .iter()
                .filter(|cell| cell["edit"].is_object())
                .map(|cell| cell["column"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["is_active", "sort"]
        })
        .equals("rows.0.label", "First")
        .equals("rows.0.cells.0.value", first.id)
        .equals("rows.0.cells.1.value", Value::Null)
        .equals("rows.0.cells.2.value", "First")
        .equals("rows.0.cells.3.value", true)
        .equals("rows.0.cells.4.value", 10)
        .equals("rows.0.cells.5.value", "01/12/2026")
        .equals("rows.0.cells.6.value", "02/12/2026")
        .equals(
            "actions",
            json!([{
                "key": "create", "label": "list.new", "icon": "fa-plus", "mode": "link",
                "url": absolute(CREATE), "method": "GET"
            }]),
        )
        .equals(
            "rows.0.actions",
            json!([
                { "key": "edit", "label": "list.edit", "icon": "fa-edit", "mode": "link", "url": absolute(&edit(first.id)), "method": "GET" },
                { "key": "delete", "label": "list.delete", "icon": "fa-trash", "mode": "link", "url": absolute(&row(first.id)), "method": "DELETE" },
            ]),
        );
    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_the_faqs_and_the_list_refuses_an_unlisted_page_size(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "Guest").await?;
    Faq::factory().count(2).create().await?;
    app.get("/admin-era")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("sectionCounts.faqs", 2);
    for (requested, used) in [(5, 5), (7, 25)] {
        app.get(format!("{LIST}?per_page={requested}"))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("pagination.perPage", used);
    }
    Ok(())
}

/// A missing position sorts below every number.
#[laravel::test]
async fn the_list_sorts_by_position_first_and_by_every_orderable_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut b = faq("B", Some(20)).await?;
    let mut c = faq("C", None).await?;
    let mut a = faq("A", Some(10)).await?;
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
    Ok(())
}

const PAGES_OF_TWO: ListSection = ListSection {
    page_sizes: &[2],
    default_page_size: 2,
    ..FAQS
};

fn with_pages_of_two() -> Application {
    app::testing::with_sections(&[&PAGES_OF_TWO]).create()
}

/// Two translations each would double the rows of a join that did not name the locale.
#[laravel::test(app = with_pages_of_two)]
async fn the_list_counts_each_faq_once_and_pages_by_primary_title(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "user").await?;
    let c = faq("C", Some(1)).await?.id;
    let a = faq("A", Some(2)).await?.id;
    let b = faq("B", Some(3)).await?.id;
    let mut inactive = Faq::find_or_fail(b).await?;
    update!(inactive { is_active: false }).await?;
    let untitled = create!(Faq { sort: Some(4) }).await?.id;
    create!(FaqTranslation {
        faq_id: untitled,
        locale: "it",
        title: "Senza"
    })
    .await?;

    for (page, expected) in [(1, vec![a, b]), (2, vec![c])] {
        let list = app
            .get(format!("{LIST}?order_by[]=title&order_type[]=asc&page={page}"))
            .with_cookies_from(&session)
            .await;
        assert_eq!(ids(&list), expected);
        list.assert_inertia().equals("pagination.total", 3);
    }

    let filtered = Faq::query()
        .join_translation()
        .filter(FaqTranslation::title.eq("B"))
        .get()
        .await?;
    assert_eq!(filtered.iter().map(|faq| faq.id).collect::<Vec<_>>(), [b]);
    assert_eq!(filtered[0].translation.title, "B");
    Ok(())
}

#[laravel::test]
async fn guests_of_the_website_are_sent_to_the_login(app: Application) -> laravel::Result<()> {
    let id = faq("Kept", Some(1)).await?.id;
    let before = stored(id).await?;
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
    assert_eq!(stored(id).await?, before);
    Ok(())
}

/// The section names no role, so it opens to every Admin User.
#[laravel::test]
async fn every_role_may_do_every_action(app: Application) -> laravel::Result<()> {
    for role in ["su", "admin", "user", "Guest"] {
        let session = login(&app, role).await?;
        for page in [LIST, CREATE] {
            app.get(page).with_cookies_from(&session).await.assert_ok();
        }
        authenticated(app.post(CREATE).json(payload()), &session)
            .await
            .assert_redirect();
        let id = Faq::query().sole().await?.id;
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
        assert_eq!(Faq::find_or_fail(id).await?.sort, Some(3), "{role}");
        authenticated(app.delete(row(id)).from(LIST), &session)
            .await
            .assert_redirect_to(LIST);
        let selected = [faq("One", None).await?.id, faq("Two", None).await?.id];
        authenticated(app.delete(LIST).from(LIST).json(json!({ "ids": selected })), &session)
            .await
            .assert_redirect_to(LIST);
        app.assert_database_empty("faqs").await;
        app.assert_database_empty("faq_translations").await;
    }
    Ok(())
}

#[laravel::test]
async fn a_missing_faq_is_not_found_and_deleting_leaves_the_others(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let kept = faq("Kept", Some(1)).await?.id;
    let before = stored(kept).await?;
    let single = faq("Single", Some(2)).await?.id;
    let selected = [faq("One", None).await?.id, faq("Two", None).await?.id];

    for request in [
        app.get(edit(999_999)),
        app.put(edit(999_999)).json(payload()),
        app.delete(row(999_999)),
    ] {
        authenticated(request, &session).await.assert_not_found();
    }
    authenticated(app.delete(row(single)), &session).await.assert_redirect();
    assert_eq!(Faq::query().count().await?, 3);
    authenticated(app.delete(LIST).json(json!({ "ids": selected })), &session)
        .await
        .assert_redirect();

    assert_eq!(Faq::query().sole().await?.id, kept);
    assert_eq!(stored(kept).await?, before);
    Ok(())
}

#[laravel::test]
async fn the_form_draws_the_field_spec(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "faqs")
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
                    json!(["title", "input", "field.title", true, true, "content"]),
                    json!(["description", "richText", "field.description", true, true, "content"]),
                    json!(["image_media_id", "imageUpload", "field.image", false, false, "content"]),
                    json!(["sort", "integer", "field.sort", false, false, "content"]),
                    json!(["is_active", "checkbox", "field.isActive", false, false, "content"]),
                    json!(["seo_title", "countedText", "seo.title", false, true, "seo"]),
                    json!(["seo_description", "countedText", "seo.description", false, true, "seo"]),
                    json!(["seo_no_index", "switch", "seo.noIndex", false, true, "seo"]),
                ]
        })
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().all(|field| field["requiredInSecondary"] != true)
        })
        .equals("values.title", "")
        .equals("values.description", Value::Null)
        .equals("values.sort", Value::Null)
        .equals("values.is_active", true)
        .equals("values.seo_no_index", false);
    Ok(())
}

#[laravel::test]
async fn a_faq_is_created_and_reopened_with_both_languages_and_no_slug(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let mut input = payload();
    input["slug"] = json!("chosen");
    let response = authenticated(app.post(CREATE).json(input), &session).await;
    let created = Faq::query().sole().await?;
    response.assert_redirect_to(edit(created.id));
    assert_eq!(
        (created.sort, created.is_active, created.image_media_id),
        (Some(10), true, None)
    );

    for locale in ["en", "it"] {
        assert_eq!(text(created.id, locale).await?.slug, None);
    }
    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("title", "What is it?")
        .equals("values.title", "What is it?")
        .equals("values.description", "<p>A <strong>CMS</strong></p>")
        .equals("values.sort", 10)
        .equals("values.is_active", true)
        .equals("values.seo_title", "About it")
        .equals("values.seo_description", "What it is")
        .equals("values.seo_no_index", true)
        .equals("values.secondary.it.title", "Che cos'è?")
        .equals("values.secondary.it.description", "<p>Un <em>CMS</em></p>")
        .equals("values.secondary.it.seo_title", "Informazioni")
        .equals("values.secondary.it.seo_description", "Che cosa è")
        .equals("values.secondary.it.seo_no_index", false);
    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_what_it_omits_and_clears_what_it_empties(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    authenticated(app.post(CREATE).json(payload()), &session)
        .await
        .assert_redirect();
    let id = Faq::query().sole().await?.id;
    let url = edit(id);

    authenticated(
        app.put(&url)
            .json(json!({ "title": "Revised", "description": "<p>New</p>", "is_active": false })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let saved = Faq::find_or_fail(id).await?;
    assert_eq!((saved.sort, saved.is_active), (Some(10), false));
    let en = text(id, "en").await?;
    assert_eq!(
        (en.title.as_str(), en.description.as_deref(), en.seo_title.as_deref()),
        ("Revised", Some("<p>New</p>"), Some("About it"))
    );
    assert_eq!(
        (en.seo_description.as_deref(), en.seo_no_index),
        (Some("What it is"), true)
    );
    assert_eq!(text(id, "it").await?.title, "Che cos'è?");

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised", "description": "<p>New</p>", "is_active": true, "sort": null,
            "seo_title": "", "seo_description": "", "seo_no_index": false,
            "secondary": { "it": {
                "title": "Rivista", "description": "", "seo_title": "", "seo_description": "", "seo_no_index": true
            } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let saved = Faq::find_or_fail(id).await?;
    assert_eq!((saved.sort, saved.is_active), (None, true));
    let (en, it) = (text(id, "en").await?, text(id, "it").await?);
    assert_eq!((en.seo_title, en.seo_description, en.seo_no_index), (None, None, false));
    assert_eq!(it.title, "Rivista");
    assert!(
        it.description.is_none_or(|html| html.is_empty()),
        "optional in the Secondary Locale"
    );
    assert_eq!((it.seo_title, it.seo_description, it.seo_no_index), (None, None, true));

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised", "description": "<p>New</p>", "is_active": true,
            "secondary": { "it": { "title": "", "description": "", "seo_title": "", "seo_description": "", "seo_no_index": false } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    assert!(Faq::find_or_fail(id).await?.translation_in("it").await?.is_none());
    assert_eq!(text(id, "en").await?.title, "Revised");
    Ok(())
}

#[laravel::test]
async fn editing_one_language_leaves_the_other_unchanged(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let id = faq("Question", Some(1)).await?.id;
    let (en, it) = (text(id, "en").await?, text(id, "it").await?);

    authenticated(
        app.put(edit(id))
            .json(json!({ "title": "Changed", "description": "<p>Changed</p>", "is_active": true })),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    let kept = text(id, "it").await?;
    assert_eq!((kept.title, kept.description), (it.title, it.description));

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
    assert_eq!((kept.title, kept.description), (en.title, en.description));
    assert_eq!(text(id, "it").await?.title, "Cambiata");
    Ok(())
}

#[laravel::test]
async fn invalid_values_are_refused_and_change_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let id = faq("Kept", Some(5)).await?.id;
    let before = stored(id).await?;
    let long = json!("x".repeat(256));

    for (field, value) in [
        ("title", Value::Null),
        ("title", json!(" ")),
        ("title", long.clone()),
        ("description", Value::Null),
        ("description", json!("")),
        ("sort", json!(-1)),
        ("sort", json!("first")),
        ("seo_title", long.clone()),
        ("seo_description", long.clone()),
    ] {
        let mut input = payload();
        input[field] = value;
        for request in [app.post(CREATE).from(CREATE), app.put(edit(id)).from(&edit(id))] {
            authenticated(request.json(input.clone()), &session)
                .await
                .assert_invalid(&[field]);
        }
    }
    let mut input = payload();
    input.as_object_mut().unwrap().remove("description");
    authenticated(app.put(edit(id)).from(&edit(id)).json(input), &session)
        .await
        .assert_invalid(&["description"]);
    for (secondary, field) in [
        (
            json!({ "title": "", "description": "<p>Senza</p>" }),
            "secondary.it.title",
        ),
        (json!({ "title": long }), "secondary.it.title"),
        (
            json!({ "title": "Titolo", "seo_title": long }),
            "secondary.it.seo_title",
        ),
        (
            json!({ "title": "Titolo", "seo_description": long }),
            "secondary.it.seo_description",
        ),
    ] {
        let mut input = payload();
        input["secondary"] = json!({ "it": secondary });
        authenticated(app.put(edit(id)).from(&edit(id)).json(input), &session)
            .await
            .assert_invalid(&[field]);
    }

    assert_eq!(Faq::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn each_save_shows_its_notice(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let created = json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "What is it?" } });
    let updated = json!({ "kind": "success", "label": "message.dataUpdated", "params": {} });

    authenticated(app.post(CREATE).json(payload()), &session)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .flash("notice", created);
    let id = Faq::query().sole().await?.id;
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
async fn a_save_that_fails_on_its_texts_writes_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = faq("Kept", Some(5)).await?.id;
    let before = stored(id).await?;
    db::query!("ALTER TABLE faq_translations ADD CONSTRAINT not_refused CHECK (title <> 'Refused')")
        .statement()
        .await?;

    storage::fake("media")?;
    let image = upload_media(&app, &session, UPLOAD, Attachment::fake_image("kept-free.png", 64, 48)).await;
    let mut input = payload();
    input["title"] = json!("Refused");
    input["image_media_id"] = json!(image);
    for request in [app.post(CREATE), app.put(edit(id))] {
        authenticated(request.json(input.clone()), &session)
            .await
            .assert_status(500);
    }

    assert_eq!(Faq::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);

    // The failed saves claimed nothing: the image is still free.
    input["title"] = json!("Accepted");
    authenticated(app.put(edit(id)).json(input), &session)
        .await
        .assert_redirect()
        .assert_valid(&["image_media_id"]);
    assert_eq!(Faq::find_or_fail(id).await?.image_media_id, Some(image));
    Ok(())
}

#[laravel::test]
async fn inline_edits_change_only_their_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = faq("Inline", Some(1)).await?.id;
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
    for field in ["title", "description", "image_media_id", "created_at"] {
        patch(field, json!("x")).await.assert_forbidden();
    }
    assert_eq!(stored(id).await?, expected);
    Ok(())
}

#[laravel::test]
async fn the_form_attaches_keeps_replaces_and_clears_the_image_the_list_shows(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, "user").await?;
    let pdf = || Attachment::from_data(PDF.to_vec(), "scheda.pdf");
    send(&app, &session, UPLOAD, pdf()).await.assert_invalid(&["file"]);
    let image = |name: &str| Attachment::fake_image(name, 64, 48);
    let first = upload_media(&app, &session, UPLOAD, image("first.png")).await;
    let second = upload_media(&app, &session, UPLOAD, image("second.png")).await;
    let taken = upload_media(&app, &session, UPLOAD, image("taken.png")).await;
    let document = upload_media(&app, &session, "/admin-era/media/articles/doc_media_id", pdf()).await;
    create!(Article::factory() { image_media_id: Some(taken) }).await?;

    let mut body = payload();
    for refused in [taken, document, 999_999] {
        body["image_media_id"] = json!(refused);
        authenticated(app.post(CREATE).json(body.clone()), &session)
            .await
            .assert_invalid(&["image_media_id"]);
    }
    app.assert_database_empty("faqs").await;

    body["image_media_id"] = json!(first);
    authenticated(app.post(CREATE).json(body.clone()), &session)
        .await
        .assert_redirect();
    let id = Faq::query().sole().await?.id;
    app.get(edit(id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.image_media_id", first)
        .equals("fields.2.uploadUrl", absolute(UPLOAD))
        .equals("fields.2.stored.name", "first.png")
        .equals("fields.2.extensions", json!(["jpeg", "jpg", "png", "gif", "webp"]))
        .equals("fields.2.maxKilobytes", 2048)
        .equals("fields.2.maxDimension", 3000);
    app.get(LIST).with_cookies_from(&session).await.assert_inertia().equals(
        "rows.0.cells.1.value",
        json!({
            "thumbnail": absolute(&format!("/media/images/cache/faqs/first.png-{first}-admin.jpg")),
            "url": absolute("/media/images/faqs/first.png"),
        }),
    );

    // Kept, omitted, replaced, cleared.
    for (submitted, expected) in [
        (Some(json!(first)), Some(first)),
        (None, Some(first)),
        (Some(json!(second)), Some(second)),
        (Some(Value::Null), None),
    ] {
        let mut body = body.clone();
        match submitted {
            Some(image) => body["image_media_id"] = image,
            None => drop(body.as_object_mut().unwrap().remove("image_media_id")),
        }
        authenticated(app.put(edit(id)).json(body), &session)
            .await
            .assert_redirect_to(edit(id));
        assert_eq!(Faq::find_or_fail(id).await?.image_media_id, expected);
    }
    for name in ["first", "second"] {
        disk.assert_exists(&format!("images/faqs/{name}.png")).await;
    }
    assert_eq!(Media::query().count().await?, 4);
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn the_list_shows_the_primary_language_whatever_the_admin_speaks(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    faq("Question", Some(1)).await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("rows.0.label", "Titolo Question")
        .equals("rows.0.cells.2.value", "Titolo Question");
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn a_website_with_one_language_has_no_second_panel(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE).json(payload()), &session)
        .await
        .assert_redirect();
    let created = Faq::query().sole().await?;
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
async fn the_factory_makes_an_active_faq_with_a_position(_app: Application) -> laravel::Result<()> {
    for made in Faq::factory().count(5).create().await? {
        assert!(made.is_active);
        assert!(made.sort.is_some_and(|sort| (1..=10).contains(&sort)));
        let text = text(made.id, "en").await?;
        assert!(!text.title.is_empty());
        assert!(text.description.is_some_and(|description| !description.is_empty()));
    }
    Ok(())
}
