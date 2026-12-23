mod common;

use app::models::{AdminUser, Article, Media, Widget, WidgetTranslation};
use common::{PDF, absolute, authenticated, login_in_italian as login, send, single_website_locale, upload_media};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/widgets";
const CREATE: &str = "/admin-era/create/widgets";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/widgets/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn payload() -> Value {
    json!({
        "code": "hero-banner",
        "date_start": "14-08-2026",
        "date_end": "20-08-2026",
        "title": "Welcome",
        "subtitle": "Demo",
        "btn_title": "Discover",
        "description": "<p>Hello <script>alert(1)</script><strong>there</strong></p>",
        "icon": "gift",
        "link": "https://example.com/promo",
        "is_one_time": true,
        "is_active": true,
        "sort": 10,
        "secondary": {
            "title": "Benvenuto",
            "subtitle": "Demo",
            "btn_title": "Scopri",
            "description": "<p>Ciao <em>qui</em></p>",
            "link": "https://example.com/promo"
        }
    })
}

async fn widget(
    code: Option<&str>,
    active: bool,
    sort: Option<i32>,
    date_start: Option<Date>,
) -> laravel::Result<Widget> {
    let widget = create!(Widget {
        code: code.map(str::to_owned),
        is_active: active,
        is_one_time: false,
        date_start: date_start,
        sort: sort
    })
    .await?;
    let title = code.unwrap_or("untitled");
    for (locale, prefix) in [("en", ""), ("it", "Titolo ")] {
        create!(WidgetTranslation {
            widget_id: widget.id,
            locale: locale,
            title: format!("{prefix}{title}"),
        })
        .await?;
    }
    Ok(widget)
}

async fn stored(id: u64) -> laravel::Result<Widget> {
    Widget::query()
        .with((Widget::translations, Widget::translation))
        .find_or_fail(id)
        .await
}

#[laravel::test]
async fn su_lists_widgets_with_the_configured_columns_and_actions(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let first = widget(Some("first"), true, Some(10), Some(date(2026, 8, 14))).await?;
    let second = widget(Some("second"), false, None, None).await?;

    let page = app.get(LIST).with_cookies_from(&session).await.assert_inertia();
    page.component("Admin/List")
        .equals("section", json!({ "key": "widgets", "label": "section.widgets" }))
        .equals("selectable", false)
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().map(|column| &column["key"]).collect::<Vec<_>>()
                == [
                    "id",
                    "image",
                    "code",
                    "title",
                    "date_start",
                    "date_end",
                    "is_active",
                    "sort",
                ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            let orderable: Vec<_> = columns
                .iter()
                .filter(|column| column["orderable"] == true)
                .map(|column| column["key"].clone())
                .collect();
            orderable == ["id", "code", "title", "date_start", "date_end", "is_active", "sort"]
        })
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            let editable: Vec<_> = cells
                .iter()
                .filter(|cell| cell["edit"].is_object())
                .map(|cell| cell["column"].clone())
                .collect();
            editable == [json!("is_active"), json!("sort")]
        })
        .equals("rows.0.id", first.id)
        .equals("rows.1.id", second.id)
        .equals("rows.0.label", "first")
        .equals("rows.0.cells.2.value", "first")
        .equals("rows.0.cells.3.value", "first")
        .equals("rows.0.cells.4.value", "14/08/2026")
        .equals("rows.0.cells.5.value", Value::Null)
        .equals("rows.0.cells.6.value", true)
        .equals("rows.0.cells.7.value", 10)
        .equals("rows.1.cells.6.value", false)
        .equals("rows.1.cells.7.value", Value::Null)
        .equals(
            "actions",
            json!([{
                "key": "create",
                "label": "list.new",
                "icon": "fa-plus",
                "mode": "link",
                "url": format!("{}{CREATE}", laravel::config().app.url),
                "method": "GET"
            }]),
        )
        .equals(
            "rows.0.actions",
            json!([
                { "key": "edit", "label": "list.edit", "icon": "fa-edit", "mode": "link", "url": format!("{}{}", laravel::config().app.url, edit(first.id)), "method": "GET" },
                { "key": "copy", "label": "list.copy", "icon": "fa-copy", "mode": "link", "url": null, "method": "POST" },
                { "key": "delete", "label": "list.delete", "icon": "fa-trash", "mode": "link", "url": format!("{}{}", laravel::config().app.url, row(first.id)), "method": "DELETE" },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn widgets_filter_exactly_by_active_code_title_and_start_date(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    widget(Some("alpha"), true, Some(1), Some(date(2026, 5, 1))).await?;
    widget(Some("beta"), false, Some(2), Some(date(2026, 5, 2))).await?;
    widget(Some("gamma"), true, Some(3), Some(date(2026, 5, 3))).await?;
    widget(Some("delta"), false, Some(4), Some(date(2026, 5, 4))).await?;

    for (query, expected) in [
        ("is_active=1", vec!["alpha", "gamma"]),
        ("is_active=0", vec!["beta", "delta"]),
        ("code=amm", vec!["gamma"]),
        ("title=bet", vec!["beta"]),
        ("from_date=2026-05-02", vec!["beta"]),
        ("to_date=2026-05-02", vec!["beta"]),
        ("from_date=2026-05-02&to_date=2026-05-03", vec!["beta", "gamma"]),
        ("from_date=2026-05-02&to_date=2026-05-03&is_active=1", vec!["gamma"]),
        ("from_date=2026-05-02&to_date=2026-05-03&is_active=0", vec!["beta"]),
        (
            "from_date=2026-05-02&to_date=2026-05-03&order_by[]=sort&order_type[]=desc",
            vec!["gamma", "beta"],
        ),
        (
            "order_by[]=sort&order_type[]=desc",
            vec!["delta", "gamma", "beta", "alpha"],
        ),
        (
            "order_by[]=title&order_type[]=desc",
            vec!["gamma", "delta", "beta", "alpha"],
        ),
    ] {
        let labels: Vec<String> = app
            .get(format!("{LIST}?{query}"))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .prop("rows")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .map(|row| row["label"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(labels, expected, "{query}");
    }

    app.get(format!("{LIST}?is_active=0&from_date=2026-05-02&to_date=2026-05-02"))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("search.activeCount", 3);
    Ok(())
}

/// eraCms PHP orders on MySQL, where a missing date sorts below every date.
#[laravel::test]
async fn widgets_without_dates_sort_first_ascending_and_last_descending(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    for (code, day) in [
        ("early", Some(date(2026, 5, 1))),
        ("none", None),
        ("late", Some(date(2026, 5, 3))),
    ] {
        let mut widget = widget(Some(code), true, None, day).await?;
        update!(widget { date_end: day }).await?;
    }

    for column in ["date_start", "date_end"] {
        for (direction, expected) in [("asc", ["none", "early", "late"]), ("desc", ["late", "early", "none"])] {
            app.get(format!("{LIST}?order_by[]={column}&order_type[]={direction}"))
                .with_cookies_from(&session)
                .await
                .assert_inertia()
                .satisfies("rows", |rows: Vec<Value>| {
                    rows.iter().map(|row| &row["label"]).collect::<Vec<_>>() == expected
                });
        }
    }
    Ok(())
}

#[laravel::test]
async fn roles_follow_the_section_create_copy_delete_and_selection_rules(app: Application) -> laravel::Result<()> {
    let existing = widget(Some("existing"), true, Some(1), None).await?;
    let guest = login(&app, "Guest").await?;
    for page in [LIST.to_owned(), CREATE.to_owned(), edit(existing.id)] {
        app.get(&page).await.assert_redirect_to(LOGIN);
        app.get(page)
            .with_cookies_from(&guest)
            .await
            .assert_redirect_to("/admin-era");
    }
    app.get("/admin-era")
        .with_cookies_from(&guest)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.iter().all(|section| section["key"] != "widgets")
        });
    let create_body = payload();
    let writes = || {
        [
            app.post(CREATE).json(create_body.clone()),
            app.put(edit(existing.id)).json(create_body.clone()),
            app.patch(row(existing.id)).json(json!({"field":"sort","value":9})),
            app.patch(row(existing.id))
                .json(json!({"field":"is_active","value":false})),
            app.delete(row(existing.id)),
            app.delete(LIST).json(json!({"ids":[existing.id]})),
        ]
    };
    for request in [
        app.post(CREATE),
        app.put(edit(existing.id)),
        app.patch(row(existing.id)),
        app.delete(row(existing.id)),
        app.delete(LIST),
    ] {
        request.await.assert_redirect_to(LOGIN);
    }
    let [store, update, patch, toggle, delete, bulk] = writes();
    for request in [store, update] {
        authenticated(request, &guest).await.assert_redirect_to("/admin-era");
    }
    for request in [patch, toggle, delete, bulk] {
        authenticated(request, &guest).await.assert_forbidden();
    }

    for role in ["admin", "user"] {
        let session = login(&app, role).await?;
        app.get(LIST).with_cookies_from(&session).await.assert_ok();
        app.get(edit(existing.id)).with_cookies_from(&session).await.assert_ok();
        app.get(CREATE).with_cookies_from(&session).await.assert_forbidden();
        let page = app.get(LIST).with_cookies_from(&session).await.assert_inertia();
        page.equals("selectable", false)
            .equals("actions", json!([]))
            .satisfies("rows.0.actions", |actions: Vec<Value>| {
                actions.iter().map(|action| action["key"].clone()).collect::<Vec<_>>() == ["edit"]
            });
        authenticated(app.post(CREATE).json(create_body.clone()), &session)
            .await
            .assert_forbidden();
        authenticated(
            app.put(edit(existing.id)).json(json!({
                "code": "ignored-by-role",
                "title": format!("Updated by {role}"),
                "is_one_time": false,
                "is_active": true
            })),
            &session,
        )
        .await
        .assert_redirect_to(edit(existing.id));
        let updated = stored(existing.id).await?;
        assert_eq!(updated.code.as_deref(), Some("existing"));
        assert_eq!(updated.translation.title, format!("Updated by {role}"));
        authenticated(
            app.patch(row(existing.id)).json(json!({"field":"sort","value":9})),
            &session,
        )
        .await
        .assert_redirect_to(LIST);
        authenticated(app.delete(row(existing.id)), &session)
            .await
            .assert_forbidden();
        authenticated(app.delete(LIST).json(json!({"ids":[existing.id]})), &session)
            .await
            .assert_forbidden();
        assert_eq!(stored(existing.id).await?.sort, Some(9));
    }

    let su = login(&app, "su").await?;
    authenticated(app.delete("/admin-era/list/widgets/999999"), &su)
        .await
        .assert_not_found();
    app.get(edit(existing.id))
        .with_cookies_from(&su)
        .await
        .assert_inertia()
        .equals("fields.0.kind", "input");
    authenticated(app.delete(LIST).json(json!({"ids":[existing.id]})), &su)
        .await
        .assert_forbidden();
    assert!(
        WidgetTranslation::query()
            .filter(WidgetTranslation::widget_id.eq(existing.id))
            .exists()
            .await?
    );
    authenticated(app.delete(row(existing.id)), &su).await.assert_redirect();
    assert!(Widget::find(existing.id).await?.is_none());
    assert!(
        !WidgetTranslation::query()
            .filter(WidgetTranslation::widget_id.eq(existing.id))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn the_widget_form_declares_its_fields_creates_and_reopens_both_locales(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let page = app.get(CREATE).with_cookies_from(&session).await.assert_inertia();
    page.component("Admin/Edit")
        .equals("section", "widgets")
        .equals("values.is_active", true)
        .equals("values.is_one_time", false)
        .equals("values.code", Value::Null)
        .satisfies("fields", |fields: Vec<Value>| {
            fields
                .iter()
                .map(|field| (field["key"].as_str().unwrap(), field["kind"].as_str().unwrap()))
                .collect::<Vec<_>>()
                == [
                    ("code", "input"),
                    ("date_start", "date"),
                    ("date_end", "date"),
                    ("title", "input"),
                    ("subtitle", "input"),
                    ("btn_title", "input"),
                    ("description", "richText"),
                    ("icon", "input"),
                    ("image_media_id", "imageUpload"),
                    ("link", "input"),
                    ("is_one_time", "checkbox"),
                    ("is_active", "checkbox"),
                    ("sort", "integer"),
                ]
        })
        .equals("fields.0.width", "col-span-12 md:col-span-4")
        .equals("fields.1.row", 1)
        .equals("fields.2.row", 1)
        .equals("fields.1.span", 6)
        .equals("fields.2.span", 6)
        .equals("fields.3.required", true)
        .equals("fields.3.perLocale", true)
        .equals("fields.4.label", "field.subtitle")
        .equals("fields.5.label", "field.btnTitle")
        .equals("fields.6.label", "field.description")
        .equals("fields.7.label", "field.icon")
        .equals("fields.8.label", "field.image")
        .equals("fields.9.label", "field.link")
        .equals("fields.9.extraMsg", "form.linkOrArticleHelp")
        .equals("fields.10.label", "field.isOneTime")
        .equals("fields.11.label", "field.isActive");

    let mut payload = payload();
    payload["seo_no_index"] = json!(true);
    let response = authenticated(app.post(CREATE).json(payload.clone()), &session).await;
    let created = Widget::query().sole().await?;
    response.assert_redirect_to(edit(created.id));

    let saved = stored(created.id).await?;
    assert_eq!(
        (
            saved.code.as_deref(),
            saved.date_start,
            saved.date_end,
            saved.icon.as_deref(),
            saved.is_one_time,
            saved.is_active,
            saved.sort
        ),
        (
            Some("hero-banner"),
            Some(date(2026, 8, 14)),
            Some(date(2026, 8, 20)),
            Some("gift"),
            true,
            true,
            Some(10)
        )
    );
    let en = saved.translation_in("en").await?.expect("the English translation");
    assert!(en.seo_no_index);
    assert_eq!(
        (
            en.title.as_str(),
            en.subtitle.as_deref(),
            en.btn_title.as_deref(),
            en.link.as_deref()
        ),
        (
            "Welcome",
            Some("Demo"),
            Some("Discover"),
            Some("https://example.com/promo")
        )
    );
    let description = en.description.expect("the description");
    assert!(description.contains("<strong>there</strong>"), "{description}");
    assert!(!description.contains("<script"), "{description}");
    let it = saved.translation_in("it").await?.expect("the Italian translation");
    assert_eq!(
        (
            it.title.as_str(),
            it.subtitle.as_deref(),
            it.btn_title.as_deref(),
            it.link.as_deref()
        ),
        (
            "Benvenuto",
            Some("Demo"),
            Some("Scopri"),
            Some("https://example.com/promo")
        )
    );

    let url = edit(saved.id);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.code", "hero-banner")
        .equals("values.date_start", "14-08-2026")
        .equals("values.date_end", "20-08-2026")
        .equals("values.title", "Welcome")
        .equals("values.subtitle", "Demo")
        .equals("values.btn_title", "Discover")
        .equals("values.link", "https://example.com/promo")
        .equals("values.icon", "gift")
        .equals("values.is_one_time", true)
        .equals("values.is_active", true)
        .equals("values.sort", 10)
        .equals("values.secondary.title", "Benvenuto");

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised",
            "btn_title": "",
            "is_one_time": false,
            "is_active": false,
            "secondary": { "title": "Rivisto", "subtitle": "" }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let revised = stored(saved.id).await?;
    assert_eq!(
        (
            revised.code.as_deref(),
            revised.date_start,
            revised.date_end,
            revised.icon.as_deref(),
            revised.is_one_time,
            revised.is_active,
            revised.sort
        ),
        (
            Some("hero-banner"),
            Some(date(2026, 8, 14)),
            Some(date(2026, 8, 20)),
            Some("gift"),
            false,
            false,
            Some(10)
        ),
        "omitted optional columns keep their values"
    );
    let en = revised.translation_in("en").await?.expect("the English translation");
    assert!(en.seo_no_index);
    assert_eq!(
        (
            en.title.as_str(),
            en.subtitle.as_deref(),
            en.btn_title.as_deref(),
            en.description.as_deref(),
            en.link.as_deref()
        ),
        (
            "Revised",
            Some("Demo"),
            None,
            Some("<p>Hello <strong>there</strong></p>"),
            Some("https://example.com/promo")
        ),
        "an omitted Primary Locale field keeps its text and an empty one clears it"
    );
    let it = revised.translation_in("it").await?.unwrap();
    assert_eq!(it.title, "Rivisto");
    assert_eq!(it.subtitle, None);
    assert_eq!(it.btn_title.as_deref(), Some("Scopri"));

    authenticated(
        app.put(&url).json(json!({
            "code": null,
            "date_start": null,
            "date_end": null,
            "icon": null,
            "sort": null,
            "title": "Empty",
            "seo_no_index": false,
            "is_one_time": false,
            "is_active": true,
            "secondary": { "title": "" }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let emptied = stored(saved.id).await?;
    assert!(!emptied.translation_in("en").await?.unwrap().seo_no_index);
    assert_eq!(
        (
            emptied.code.as_deref(),
            emptied.date_start,
            emptied.date_end,
            emptied.icon.as_deref(),
            emptied.sort
        ),
        (None, None, None, None, None)
    );
    assert!(emptied.translation_in("it").await?.is_none());
    Ok(())
}

#[laravel::test]
async fn a_widget_code_is_unique_and_only_su_changes_it_on_an_existing_record(app: Application) -> laravel::Result<()> {
    let su = login(&app, "su").await?;
    let first = widget(Some("alpha"), true, None, None).await?;
    let second = widget(Some("beta"), true, None, None).await?;
    let url = edit(second.id);

    authenticated(
        app.put(&url).json(json!({
            "code": "alpha",
            "title": "Valid",
            "is_one_time": false,
            "is_active": true
        })),
        &su,
    )
    .await
    .assert_invalid_messages(&[("code", "list.codeTaken")]);
    authenticated(
        app.put(&url).json(json!({
            "code": "x".repeat(256),
            "title": "Valid",
            "is_one_time": false,
            "is_active": true
        })),
        &su,
    )
    .await
    .assert_invalid(&["code"]);
    assert_eq!(stored(second.id).await?.code.as_deref(), Some("beta"));
    assert_eq!(stored(first.id).await?.code.as_deref(), Some("alpha"));

    authenticated(
        app.post(CREATE).json(json!({
            "title": "No code",
            "is_one_time": false,
            "is_active": true
        })),
        &su,
    )
    .await
    .assert_redirect();
    let created = Widget::query().order_by(Widget::id.desc()).first_or_fail().await?;
    assert_eq!(created.code, None);

    authenticated(
        app.post(CREATE).json(json!({
            "code": "",
            "title": "Another without code",
            "is_one_time": false,
            "is_active": true
        })),
        &su,
    )
    .await
    .assert_redirect();
    assert_eq!(Widget::query().count().await?, 4);

    authenticated(
        app.put(&url).json(json!({
            "code": "gamma",
            "title": "Beta",
            "is_one_time": false,
            "is_active": true
        })),
        &su,
    )
    .await
    .assert_redirect_to(&url);
    assert_eq!(stored(second.id).await?.code.as_deref(), Some("gamma"));

    authenticated(
        app.put(&url).json(json!({
            "code": "gamma",
            "title": "Beta kept",
            "is_one_time": false,
            "is_active": true
        })),
        &su,
    )
    .await
    .assert_redirect_to(&url);
    assert_eq!(stored(second.id).await?.code.as_deref(), Some("gamma"));

    let admin = login(&app, "admin").await?;
    app.get(&url)
        .with_cookies_from(&admin)
        .await
        .assert_inertia()
        .equals("fields.0.kind", "readOnly")
        .equals("values.code", "gamma");
    authenticated(
        app.put(&url).json(json!({
            "code": "changed-by-admin",
            "title": "Renamed by admin",
            "is_one_time": false,
            "is_active": true
        })),
        &admin,
    )
    .await
    .assert_redirect_to(&url);
    let saved = stored(second.id).await?;
    assert_eq!(saved.code.as_deref(), Some("gamma"));
    assert_eq!(saved.translation.title, "Renamed by admin");
    Ok(())
}

#[laravel::test]
async fn invalid_widgets_are_refused_and_leave_the_record_and_translations_unchanged(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let created = widget(Some("beta"), true, Some(5), None).await?;
    let url = edit(created.id);
    for (field, value) in [
        ("title", json!(" ")),
        ("title", json!("x".repeat(256))),
        ("subtitle", json!("x".repeat(256))),
        ("btn_title", json!("x".repeat(256))),
        ("link", json!("x".repeat(256))),
        ("icon", json!("x".repeat(256))),
        ("date_start", json!("31-02-2026")),
        ("date_end", json!("not-a-date")),
        ("sort", json!(-1)),
    ] {
        let body = json!({
            "code": "beta",
            "title": "Valid",
            "subtitle": "Sub",
            "btn_title": "Go",
            "link": "https://example.com/promo",
            "icon": "gift",
            "date_start": "14-08-2026",
            "date_end": "20-08-2026",
            "is_one_time": false,
            "is_active": true,
            "sort": 3,
            "secondary": { "title": "Valido" }
        });
        let mut body = body;
        body[field] = value;
        authenticated(app.post(CREATE).from(CREATE).json(body.clone()), &session)
            .await
            .assert_invalid(&[field]);
        authenticated(app.put(&url).from(&url).json(body), &session)
            .await
            .assert_invalid(&[field]);
    }
    authenticated(
        app.put(&url).json(json!({
            "title": "Valid",
            "is_one_time": false,
            "is_active": true,
            "secondary": { "title": "", "subtitle": "Senza titolo" }
        })),
        &session,
    )
    .await
    .assert_invalid(&["secondary.title"]);
    authenticated(
        app.put(&url).json(json!({
            "title": "Valid",
            "is_one_time": false,
            "is_active": true,
            "secondary": { "title": "x".repeat(256) }
        })),
        &session,
    )
    .await
    .assert_invalid(&["secondary.title"]);

    assert_eq!(Widget::query().count().await?, 1);
    let saved = stored(created.id).await?;
    assert_eq!(
        (saved.code.as_deref(), saved.sort, saved.is_active),
        (Some("beta"), Some(5), true)
    );
    assert_eq!(saved.translation.title, "beta");
    assert_eq!(saved.translation_in("it").await?.unwrap().title, "Titolo beta");
    Ok(())
}

#[laravel::test]
async fn inline_edits_change_only_the_writable_column_and_refuse_the_others(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let created = widget(Some("inline"), true, Some(1), Some(date(2026, 8, 14))).await?;
    let row_url = row(created.id);
    for (field, value, active, sort) in [
        ("is_active", json!(false), false, Some(1)),
        ("sort", json!(7), false, Some(7)),
        ("is_active", json!(true), true, Some(7)),
    ] {
        authenticated(
            app.patch(&row_url)
                .from(LIST)
                .json(json!({"field": field, "value": value})),
            &session,
        )
        .await
        .assert_redirect_to(LIST);
        let saved = stored(created.id).await?;
        assert_eq!((saved.is_active, saved.sort), (active, sort));
        assert_eq!(saved.code.as_deref(), Some("inline"));
        assert_eq!(saved.date_start, Some(date(2026, 8, 14)));
        assert_eq!(saved.translation.title, "inline");
        assert_eq!(saved.translation_in("it").await?.unwrap().title, "Titolo inline");
    }
    for (field, value, message) in [
        ("sort", json!(-1), "list.sortInvalid"),
        ("sort", json!(""), "list.sortInvalid"),
        ("is_active", json!("maybe"), "list.booleanInvalid"),
    ] {
        authenticated(
            app.patch(&row_url)
                .from(LIST)
                .json(json!({"field": field, "value": value})),
            &session,
        )
        .await
        .assert_invalid_messages(&[(field, message)]);
    }
    for field in ["code", "title", "date_start", "icon"] {
        authenticated(
            app.patch(&row_url)
                .from(LIST)
                .json(json!({"field": field, "value": "x"})),
            &session,
        )
        .await
        .assert_forbidden();
    }
    let saved = stored(created.id).await?;
    assert_eq!((saved.is_active, saved.sort), (true, Some(7)));
    Ok(())
}

#[laravel::test]
async fn the_widget_list_shows_the_thumbnail_of_stored_media(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = login(&app, "su").await?;
    let media_id = common::upload_media(
        &app,
        &session,
        "/admin-era/media/articles/image_media_id",
        Attachment::fake_image("foto.png", 640, 480),
    )
    .await;
    let mut created = widget(Some("with-image"), true, Some(1), None).await?;
    update!(created {
        image_media_id: Some(media_id)
    })
    .await?;

    app.get(LIST).with_cookies_from(&session).await.assert_inertia().equals(
        "rows.0.cells.1.value",
        json!({
            "thumbnail": format!(
                "{}/media/images/cache/articles/foto.png-{media_id}-admin.jpg",
                laravel::config().app.url
            ),
            "url": format!("{}/media/images/articles/foto.png", laravel::config().app.url),
        }),
    );

    Ok(())
}

#[laravel::test]
async fn invalid_widget_queries_are_ignored_and_a_page_past_the_end_redirects(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    widget(Some("one"), true, Some(1), None).await?;
    let labels = |rows: &Value| -> Vec<String> {
        rows.as_array()
            .unwrap()
            .iter()
            .map(|row| row["label"].as_str().unwrap().to_owned())
            .collect()
    };
    let page = app
        .get(format!("{LIST}?is_active=x&from_date=2026-02-30&sort=x"))
        .with_cookies_from(&session)
        .await
        .assert_inertia();
    assert_eq!(labels(page.prop("rows").unwrap()), ["one"]);
    app.get(format!("{LIST}?page=99"))
        .with_cookies_from(&session)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn widget_dates_are_optional_and_independent_of_the_start_date(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    authenticated(
        app.post(CREATE).json(json!({
            "date_start": "20-08-2026",
            "date_end": "14-08-2026",
            "title": "Reversed window",
            "is_one_time": false,
            "is_active": true
        })),
        &session,
    )
    .await
    .assert_redirect();
    let widget = Widget::query().sole().await?;
    assert_eq!(widget.date_start, Some(date(2026, 8, 20)));
    assert_eq!(widget.date_end, Some(date(2026, 8, 14)));
    Ok(())
}

/// Widgets have no slug, so a title that could not make one is saved.
#[laravel::test]
async fn a_widget_title_may_have_no_letters_or_digits(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    authenticated(
        app.post(CREATE).json(json!({
            "title": "!!!",
            "is_one_time": false,
            "is_active": true,
            "secondary": { "title": "???" }
        })),
        &session,
    )
    .await
    .assert_redirect();
    let widget = Widget::query().with(Widget::translation).sole().await?;
    assert_eq!(widget.translation.title, "!!!");
    assert_eq!(widget.translation_in("it").await?.unwrap().title, "???");
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn unconfigured_secondary_input_is_ignored_before_decoding(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let mut input = payload();
    input["secondary"] = json!({"title": false});
    authenticated(app.post(CREATE), &session)
        .json(input.clone())
        .await
        .assert_redirect();
    let saved = Widget::query().sole().await?;
    let url = edit(saved.id);
    input["title"] = json!("Edited");
    input["secondary"] = json!({"title": "a".repeat(256)});
    authenticated(app.put(&url), &session)
        .json(input)
        .await
        .assert_redirect_to(&url);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("locales", json!(["en"]))
        .equals("values.title", "Edited")
        .missing("values.secondary");
    assert_eq!(saved.translations().count().await?, 1);
    Ok(())
}

fn widgets_with(spec: fn() -> app::field_spec::FieldSpec) -> Application {
    use app::admin_list::{ActionAvailability, ListSection};
    use app::config::admin_list::WIDGETS;
    let mut section = WIDGETS;
    section.actions.create = ActionAvailability::Enabled;
    section.routes.field_spec = spec;
    let section: &'static ListSection = Box::leak(Box::new(section));
    app::testing::with_sections(Box::leak(Box::new([section]))).create()
}

/// An empty spec of the section, for a test to declare one field with its own access.
fn widget_spec() -> app::field_spec::FieldSpec {
    use app::admin_form::AdminSection;
    app::field_spec::FieldSpec::translated(Widget::SECTION, Widget::TRANSLATED_ATTRIBUTES)
}

fn restricted_button_title() -> Application {
    use app::admin_fields::TextField;
    use app::field_spec::Field;
    widgets_with(|| {
        widget_spec().add(
            Field::text("btn_title", TextField { max_length: Some(255) })
                .readable_by(AdminUser::is_su)
                .writable_by(AdminUser::is_su),
        )
    })
}

#[laravel::test(app = restricted_button_title)]
async fn translated_access_applies_to_both_panels_after_errors_and_direct_writes(
    app: Application,
) -> laravel::Result<()> {
    let su = login(&app, "su").await?;
    authenticated(app.post(CREATE), &su)
        .json(payload())
        .await
        .assert_redirect();
    let saved = Widget::query().sole().await?;
    let url = edit(saved.id);
    let session = login(&app, "user").await?;
    let mut input = payload();
    input["btn_title"] = json!("x".repeat(300));
    input["secondary"]["btn_title"] = json!("Injected");
    input["title"] = json!("");
    authenticated(app.put(&url), &session)
        .from(&url)
        .json(input.clone())
        .await
        .assert_invalid(&["title"]);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().all(|field| field["key"] != "btn_title")
        })
        .missing("values.btn_title")
        .missing("values.secondary.btn_title")
        .equals("values.secondary.title", "Benvenuto");
    input["title"] = json!("Updated");
    input["secondary"]["title"] = json!("Aggiornato");
    authenticated(app.put(&url), &session)
        .json(input)
        .await
        .assert_redirect_to(&url);
    app.get(&url)
        .with_cookies_from(&su)
        .await
        .assert_inertia()
        .equals("values.title", "Updated")
        .equals("values.secondary.title", "Aggiornato")
        .equals("values.btn_title", "Discover")
        .equals("values.secondary.btn_title", "Scopri");

    let mut injected = payload();
    injected["code"] = json!("injected");
    authenticated(app.post(CREATE), &session)
        .json(injected)
        .await
        .assert_redirect();
    let created = Widget::query().filter(Widget::code.eq("injected")).sole().await?;
    let texts = created.translations().get().await?;
    assert_eq!(texts.len(), 2);
    assert!(texts.iter().all(|text| text.btn_title.is_none()));
    Ok(())
}

#[laravel::test(app = restricted_button_title)]
async fn a_protected_translated_key_is_neither_written_nor_cleared_in_either_panel(
    app: Application,
) -> laravel::Result<()> {
    let su = login(&app, "su").await?;
    authenticated(app.post(CREATE), &su)
        .json(payload())
        .await
        .assert_redirect();
    let saved = Widget::query().sole().await?;
    let url = edit(saved.id);
    let session = login(&app, "user").await?;

    let mut input = payload();
    input["btn_title"] = json!("");
    input["secondary"]["btn_title"] = json!(null);
    authenticated(app.put(&url), &session)
        .json(input)
        .await
        .assert_redirect_to(&url);
    let en = saved.translation_in("en").await?.unwrap();
    let it = saved.translation_in("it").await?.unwrap();
    assert_eq!(en.btn_title.as_deref(), Some("Discover"));
    assert_eq!(it.btn_title.as_deref(), Some("Scopri"));

    // The user emptied the panel: the Secondary Locale text goes, protected value included, as in eraCms PHP.
    let mut blanked = payload();
    blanked["secondary"] = json!({ "title": "", "subtitle": "", "description": "", "link": "" });
    authenticated(app.put(&url), &session)
        .json(blanked)
        .await
        .assert_redirect_to(&url);
    assert!(saved.translation_in("it").await?.is_none());

    Ok(())
}

#[laravel::test(app = restricted_button_title)]
async fn a_restricted_field_is_on_the_create_form_only_for_who_may_read_it(app: Application) -> laravel::Result<()> {
    for (role, shown) in [("su", true), ("user", false)] {
        let session = login(&app, role).await?;
        app.get(CREATE)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .satisfies("fields", |fields: Vec<Value>| {
                fields.iter().any(|field| field["key"] == "btn_title") == shown
            })
            .satisfies("values", |values: Value| values.get("btn_title").is_some() == shown);
    }
    Ok(())
}

fn su_writes_button_title() -> Application {
    use app::admin_fields::TextField;
    use app::field_spec::Field;
    widgets_with(|| {
        widget_spec().add(Field::text("btn_title", TextField { max_length: Some(255) }).writable_by(AdminUser::is_su))
    })
}

#[laravel::test(app = su_writes_button_title)]
async fn a_read_only_field_is_shown_but_a_direct_write_keeps_it(app: Application) -> laravel::Result<()> {
    let su = login(&app, "su").await?;
    authenticated(app.post(CREATE), &su)
        .json(payload())
        .await
        .assert_redirect();
    let url = edit(Widget::query().sole().await?.id);
    let session = login(&app, "user").await?;
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().any(|field| field["key"] == "btn_title")
        })
        .equals("values.btn_title", "Discover")
        .equals("values.secondary.btn_title", "Scopri");

    let mut input = payload();
    input["btn_title"] = json!("Forged");
    input["secondary"]["btn_title"] = json!("Falso");
    input["title"] = json!("Updated");
    authenticated(app.put(&url), &session)
        .json(input)
        .await
        .assert_redirect_to(&url);
    app.get(&url)
        .with_cookies_from(&su)
        .await
        .assert_inertia()
        .equals("values.title", "Updated")
        .equals("values.btn_title", "Discover")
        .equals("values.secondary.btn_title", "Scopri");
    Ok(())
}

fn su_writes_icon() -> Application {
    use app::admin_fields::TextField;
    use app::field_spec::Field;
    widgets_with(|| {
        widget_spec().add(Field::text("icon", TextField { max_length: Some(255) }).writable_by(AdminUser::is_su))
    })
}

#[laravel::test(app = su_writes_icon)]
async fn a_field_only_su_may_write_keeps_its_value_against_direct_writes(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut input = payload();
    input["icon"] = json!("forged");
    authenticated(app.post(CREATE), &session)
        .json(input.clone())
        .await
        .assert_redirect();
    let created = Widget::query().sole().await?;
    assert_eq!(created.icon, None);

    let su = login(&app, "su").await?;
    let url = edit(created.id);
    input["icon"] = json!("gift");
    authenticated(app.put(&url), &su)
        .json(input.clone())
        .await
        .assert_redirect_to(&url);
    input["icon"] = json!("forged");
    input["title"] = json!("Updated");
    authenticated(app.put(&url), &session)
        .json(input)
        .await
        .assert_redirect_to(&url);
    assert_eq!(Widget::find_or_fail(created.id).await?.icon.as_deref(), Some("gift"));
    app.get(&url)
        .with_cookies_from(&su)
        .await
        .assert_inertia()
        .equals("values.title", "Updated");
    Ok(())
}

fn su_writes_dates() -> Application {
    use app::field_spec::{DateRange, Field};
    widgets_with(|| widget_spec().add(Field::date_range(DateRange::new()).writable_by(AdminUser::is_su)))
}

#[laravel::test(app = su_writes_dates)]
async fn a_compound_field_only_su_may_write_keeps_both_keys_against_direct_writes(
    app: Application,
) -> laravel::Result<()> {
    let su = login(&app, "su").await?;
    authenticated(app.post(CREATE), &su)
        .json(payload())
        .await
        .assert_redirect();
    let saved = Widget::query().sole().await?;
    assert_eq!(
        saved.date_start.map(|date| date.to_string()).as_deref(),
        Some("2026-08-14")
    );
    let session = login(&app, "user").await?;
    let mut input = payload();
    input["date_start"] = json!("01-01-2026");
    input["date_end"] = json!("02-01-2026");
    input["title"] = json!("Updated");
    authenticated(app.put(edit(saved.id)), &session)
        .json(input)
        .await
        .assert_redirect_to(edit(saved.id));
    let stored = Widget::find_or_fail(saved.id).await?;
    assert_eq!(
        stored.date_start.map(|date| date.to_string()).as_deref(),
        Some("2026-08-14")
    );
    assert_eq!(
        stored.date_end.map(|date| date.to_string()).as_deref(),
        Some("2026-08-20")
    );
    assert_eq!(stored.translation_in("en").await?.unwrap().title, "Updated");
    Ok(())
}

#[laravel::test]
async fn a_widget_link_is_a_full_url_or_the_id_of_an_article_in_both_locales(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let article = app::models::Article::factory().create().await?;
    let created = widget(None, true, None, None).await?;
    let url = edit(created.id);
    let with_links = |primary: &str, secondary: &str| {
        let mut input = payload();
        input["link"] = json!(primary);
        input["secondary"]["link"] = json!(secondary);
        input
    };

    for link in [
        "99999",
        "99999999999999999999999",
        "-1",
        "/it/chi-siamo",
        "example.com",
        "https:example.com",
        "https://",
        "https://example.com/a b",
        "ftp://example.com",
        "javascript:alert(1)",
        "javascript://example.com",
    ] {
        authenticated(app.put(&url).from(&url).json(with_links(link, link)), &session)
            .await
            .assert_invalid_messages(&[
                ("link", "form.invalidPageLink"),
                ("secondary.link", "form.invalidPageLink"),
            ]);
    }

    for link in [
        article.id.to_string().as_str(),
        "http://example.com",
        "https://example.com/a?b=c#d",
        "",
    ] {
        authenticated(app.put(&url).from(&url).json(with_links(link, link)), &session)
            .await
            .assert_valid(&[]);
        let texts = WidgetTranslation::query()
            .filter(WidgetTranslation::widget_id.eq(created.id))
            .get()
            .await?;
        assert_eq!(texts.len(), 2);
        assert!(
            texts
                .iter()
                .all(|text| text.link.as_deref().unwrap_or_default() == link)
        );
    }
    Ok(())
}

#[laravel::test]
async fn a_missing_title_and_a_taken_code_are_reported_with_the_other_errors(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    widget(Some("beta"), true, None, None).await?;
    let mut input = payload();
    input["code"] = json!("beta");
    input["sort"] = json!(-1);
    input.as_object_mut().expect("the payload is an object").remove("title");

    authenticated(app.post(CREATE).from(CREATE).json(input), &session)
        .await
        .assert_invalid_messages(&[
            ("title", "list.titleRequired"),
            ("code", "list.codeTaken"),
            ("sort", "Ordinamento deve essere almeno 0."),
        ]);
    Ok(())
}

#[laravel::test]
async fn the_widget_form_attaches_keeps_replaces_and_clears_its_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, "su").await?;
    let upload = "/admin-era/media/widgets/image_media_id";
    send(
        &app,
        &session,
        upload,
        Attachment::from_data(PDF.to_vec(), "scheda.pdf"),
    )
    .await
    .assert_invalid(&["file"]);
    let first = upload_media(&app, &session, upload, Attachment::fake_image("first.png", 64, 48)).await;
    let second = upload_media(&app, &session, upload, Attachment::fake_image("second.png", 64, 48)).await;
    let taken = upload_media(&app, &session, upload, Attachment::fake_image("taken.png", 64, 48)).await;
    let document = upload_media(
        &app,
        &session,
        "/admin-era/media/articles/doc_media_id",
        Attachment::from_data(PDF.to_vec(), "scheda.pdf"),
    )
    .await;
    create!(Article::factory() { image_media_id: Some(taken) }).await?;

    let mut body = payload();
    for refused in [taken, document, 999_999] {
        body["image_media_id"] = json!(refused);
        authenticated(app.post(CREATE), &session)
            .json(body.clone())
            .await
            .assert_invalid(&["image_media_id"]);
    }
    assert_eq!(Widget::query().count().await?, 0);

    body["image_media_id"] = json!(first);
    authenticated(app.post(CREATE), &session)
        .json(body.clone())
        .await
        .assert_redirect();
    let id = Widget::query().sole().await?.id;
    let edit = format!("/admin-era/edit/widgets/{id}");
    app.get(&edit)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.image_media_id", first)
        .equals("fields.8.kind", "imageUpload")
        .equals("fields.8.label", "field.image")
        .equals("fields.8.uploadUrl", absolute(upload))
        .equals("fields.8.stored.name", "first.png");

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
        authenticated(app.put(&edit), &session)
            .json(body)
            .await
            .assert_redirect_to(&edit);
        assert_eq!(Widget::find_or_fail(id).await?.image_media_id, expected);
    }

    body["image_media_id"] = json!(taken);
    authenticated(app.put(&edit), &session)
        .json(body)
        .await
        .assert_invalid(&["image_media_id"]);
    assert_eq!(Widget::find_or_fail(id).await?.image_media_id, None);
    for name in ["first", "second"] {
        disk.assert_exists(&format!("images/widgets/{name}.png")).await;
    }
    assert_eq!(Media::query().count().await?, 4);
    Ok(())
}

#[laravel::test]
async fn a_save_that_fails_on_its_texts_writes_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let id = widget(Some("beta"), true, Some(5), None).await?.id;
    db::query!("ALTER TABLE widget_translations ADD CONSTRAINT not_refused CHECK (title <> 'Refused')")
        .statement()
        .await?;

    let mut input = payload();
    input["secondary"]["title"] = json!("Refused");
    for request in [app.post(CREATE), app.put(edit(id))] {
        authenticated(request.json(input.clone()), &session)
            .await
            .assert_status(500);
    }

    assert_eq!(Widget::query().count().await?, 1);
    let saved = stored(id).await?;
    assert_eq!(
        (saved.code.as_deref(), saved.sort, saved.date_start),
        (Some("beta"), Some(5), None)
    );
    assert_eq!(saved.translation.title, "beta");
    assert_eq!(saved.translation_in("it").await?.unwrap().title, "Titolo beta");
    Ok(())
}
