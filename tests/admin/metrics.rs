use crate::common::{authenticated, login_in_italian as login, single_website_locale};
use app::models::{Metric, MetricTranslation, SortedBuilder};
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/metrics";
const CREATE: &str = "/admin-era/create/metrics";
const LOGIN: &str = "/admin-era/login";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/metrics/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn body() -> Value {
    json!({"title":"Websites","value":100,"unit":"+","sort":10,"is_active":true,"secondary":{ "it": {"title":"Siti"} }})
}

async fn title_in(id: u64, locale: &str) -> laravel::Result<Option<String>> {
    Ok(MetricTranslation::query()
        .filter(MetricTranslation::metric_id.eq(id) & MetricTranslation::locale.eq(locale))
        .first()
        .await?
        .map(|text| text.title))
}

async fn metric_with_italian(title: &str, italian: &str) -> laravel::Result<Metric> {
    let metric = create!(Metric::factory() { value: 13, unit: Some("k".to_owned()), sort: Some(20) }).await?;
    let mut english = metric.translations().first_or_fail().await?;
    laravel::model::update!(english { title: title }).await?;
    create!(MetricTranslation {
        metric_id: metric.id,
        locale: "it",
        title: italian,
    })
    .await?;
    Ok(metric)
}

#[laravel::test]
async fn the_user_role_manages_metrics_and_other_roles_are_refused(app: Application) -> laravel::Result<()> {
    let metric = metric_with_italian("Laravel", "Laravel IT").await?;
    let (row, edit) = (row(metric.id), edit(metric.id));
    let guest = login(&app, "Guest").await?;
    for page in [LIST, CREATE, &edit] {
        app.get(page).await.assert_redirect_to(LOGIN);
        app.get(page)
            .with_cookies_from(&guest)
            .await
            .assert_redirect_to("/admin-era");
    }
    let writes = || {
        [
            app.post(CREATE).json(body()),
            app.put(&edit).json(body()),
            app.patch(&row).json(json!({"field":"title","value":"Websites"})),
            app.delete(&row),
            app.delete(LIST).json(json!({"ids":[metric.id]})),
        ]
    };
    for request in [
        app.post(CREATE),
        app.put(&edit),
        app.patch(&row),
        app.delete(&row),
        app.delete(LIST),
    ] {
        request.await.assert_redirect_to(LOGIN);
    }
    let [store, update, patch, delete, bulk] = writes();
    for request in [store, update] {
        authenticated(request, &guest).await.assert_redirect_to("/admin-era");
    }
    for request in [patch, delete, bulk] {
        authenticated(request, &guest).await.assert_forbidden();
    }
    assert_eq!(Metric::query().count().await?, 1);
    assert_eq!(title_in(metric.id, "en").await?.as_deref(), Some("Laravel"));

    let admin = login(&app, "admin").await?;
    app.get(LIST).with_cookies_from(&admin).await.assert_ok();

    let user = login(&app, "user").await?;
    // Metrics belong nested under Pages in the sidebar (#227): no dashboard box, no top-level entry.
    app.get("/admin-era")
        .with_cookies_from(&user)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections
                .iter()
                .any(|s| s["key"] == "metrics" && s["home"] == false && s["topBar"] == false)
        })
        .satisfies("sectionCounts", |counts: Value| counts.get("metrics").is_none());
    for page in [LIST, CREATE, &edit] {
        app.get(page).with_cookies_from(&user).await.assert_ok();
    }
    let [store, update, patch, delete, bulk] = writes();
    for request in [store, update, patch] {
        authenticated(request, &user).await.assert_redirect();
    }
    assert_eq!(Metric::query().count().await?, 2);
    assert_eq!(title_in(metric.id, "en").await?.as_deref(), Some("Websites"));
    authenticated(delete, &user).await.assert_redirect();
    assert!(Metric::find(metric.id).await?.is_none());
    authenticated(bulk, &user).await.assert_redirect();
    Ok(())
}

#[laravel::test]
async fn a_metric_is_created_reopened_and_edited_with_its_translations(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().map(|field| &field["key"]).collect::<Vec<_>>()
                == ["title", "value", "unit", "sort", "is_active"]
        })
        .equals("fields.0.perLocale", true)
        .equals("fields.0.required", true)
        .equals("fields.1.required", true)
        .equals("fields.1.label", "field.value")
        .equals("fields.2.required", false)
        .equals("fields.2.label", "field.unit")
        .equals(
            "values",
            json!({"title":"","value":null,"unit":null,"sort":null,"is_active":false,"secondary":{ "it": {"title":null} }}),
        );

    authenticated(app.post(CREATE), &session)
        .json(body())
        .await
        .assert_redirect();
    let saved = Metric::query().sole().await?;
    assert_eq!(
        (saved.value, saved.unit.as_deref(), saved.sort, saved.is_active),
        (100, Some("+"), Some(10), true)
    );
    assert_eq!(title_in(saved.id, "en").await?.as_deref(), Some("Websites"));
    assert_eq!(title_in(saved.id, "it").await?.as_deref(), Some("Siti"));

    let url = edit(saved.id);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", body());

    authenticated(app.put(&url), &session)
        .json(json!({"title":"Sites","value":8,"is_active":true}))
        .await
        .assert_redirect_to(&url);
    assert_eq!(title_in(saved.id, "it").await?.as_deref(), Some("Siti"));
    authenticated(app.put(&url), &session)
        .json(json!({"title":"Sites","value":8,"is_active":true,"secondary":{ "it": {} }}))
        .await
        .assert_redirect_to(&url);
    assert_eq!(title_in(saved.id, "it").await?.as_deref(), Some("Siti"));
    authenticated(app.patch(row(saved.id)), &session)
        .from(LIST)
        .form([("value", "12")])
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Metric::find_or_fail(saved.id).await?.value, 12);
    assert_eq!(title_in(saved.id, "it").await?.as_deref(), Some("Siti"));

    authenticated(app.put(&url), &session)
        .json(json!({"title":"Sites","value":-7,"unit":null,"is_active":false,"secondary":{ "it": {"title":""} }}))
        .await
        .assert_redirect_to(&url);
    let saved = Metric::find_or_fail(saved.id).await?;
    assert_eq!(
        (saved.value, saved.unit.as_deref(), saved.sort, saved.is_active),
        (-7, None, Some(10), false),
        "unit cleared, omitted sort kept"
    );
    assert_eq!(title_in(saved.id, "en").await?.as_deref(), Some("Sites"));
    assert_eq!(title_in(saved.id, "it").await?, None);

    authenticated(app.put(&url), &session)
        .json(json!({"title":"Sites","value":8,"unit":".5","sort":null,"is_active":true}))
        .await
        .assert_redirect_to(&url);
    authenticated(app.put(&url), &session)
        .json(json!({"title":"Sites","value":8,"is_active":true}))
        .await
        .assert_redirect_to(&url);
    let saved = Metric::find_or_fail(saved.id).await?;
    assert_eq!(
        (saved.value, saved.unit.as_deref(), saved.sort),
        (8, Some(".5"), None),
        "omitted unit kept, sort cleared"
    );
    Ok(())
}

#[laravel::test]
async fn an_omitted_unit_and_sort_are_saved_empty(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE), &session)
        .json(json!({"title":"Laravel","value":13,"is_active":false}))
        .await
        .assert_redirect();
    let saved = Metric::query().sole().await?;
    assert_eq!((saved.unit, saved.sort, saved.is_active), (None, None, false));
    assert_eq!(MetricTranslation::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn invalid_metrics_are_not_saved(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let metric = metric_with_italian("Laravel", "Framework").await?;
    let url = edit(metric.id);
    for (field, value) in [
        ("title", json!(" ")),
        ("title", json!("x".repeat(256))),
        ("value", json!("")),
        ("value", Value::Null),
        ("value", json!("12.5")),
        ("value", json!("abc")),
        ("value", json!(2_147_483_648_i64)),
        ("unit", json!("x".repeat(11))),
        ("sort", json!(-1)),
    ] {
        let mut body =
            json!({"title":"PHP","value":8,"unit":"%","sort":5,"is_active":false,"secondary":{ "it": {"title":"X"} }});
        body[field] = value.clone();
        for request in [app.post(CREATE).from(CREATE), app.put(&url).from(&url)] {
            authenticated(request, &session)
                .json(body.clone())
                .await
                .assert_invalid(&[field]);
        }
        authenticated(app.patch(row(metric.id)).from(LIST), &session)
            .json(json!({"field":field,"value":value}))
            .await
            .assert_invalid(&[field]);
    }
    for value in [json!("12.5"), json!("abc"), json!("")] {
        authenticated(app.patch(row(metric.id)).from(LIST), &session)
            .json(json!({"field":"value","value":value}))
            .await
            .assert_invalid_messages(&[("value", "list.metricValueInvalid")]);
    }
    let long_italian = json!({"title":"PHP","value":8,"secondary":{ "it": {"title":"x".repeat(256)} }});
    for request in [app.post(CREATE).from(CREATE), app.put(&url).from(&url)] {
        authenticated(request, &session)
            .json(long_italian.clone())
            .await
            .assert_invalid(&["secondary.it.title"]);
    }

    assert_eq!(Metric::query().count().await?, 1);
    let saved = Metric::find_or_fail(metric.id).await?;
    assert_eq!(
        (saved.value, saved.unit.as_deref(), saved.sort, saved.is_active),
        (13, Some("k"), Some(20), metric.is_active)
    );
    assert_eq!(title_in(metric.id, "en").await?.as_deref(), Some("Laravel"));
    assert_eq!(title_in(metric.id, "it").await?.as_deref(), Some("Framework"));
    Ok(())
}

/// An inline edit: the field, the value sent and the change it makes to the stored row.
type Edit = (&'static str, Value, fn(&mut Stored));

/// Every stored column of a Metric and its titles, but `updated_at`, which each save moves.
#[derive(Debug, PartialEq)]
struct Stored {
    id: u64,
    value: i32,
    unit: Option<String>,
    sort: Option<i32>,
    is_active: bool,
    created_at: Timestamp,
    english: Option<String>,
    italian: Option<String>,
}

impl Stored {
    async fn of(id: u64) -> laravel::Result<Self> {
        let metric = Metric::find_or_fail(id).await?;
        Ok(Self {
            id,
            value: metric.value,
            unit: metric.unit,
            sort: metric.sort,
            is_active: metric.is_active,
            created_at: metric.created_at,
            english: title_in(id, "en").await?,
            italian: title_in(id, "it").await?,
        })
    }
}

#[laravel::test]
async fn metrics_are_listed_by_id_and_each_column_but_dates_is_inline(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let first = metric_with_italian("Laravel", "Framework Laravel").await?;
    let second = metric_with_italian("PHP", "Versione PHP").await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().map(|c| &c["key"]).collect::<Vec<_>>()
                == [
                    "id",
                    "title",
                    "value",
                    "unit",
                    "sort",
                    "is_active",
                    "created_at",
                    "updated_at",
                ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().all(|column| column["orderable"] == true)
        })
        .equals("rows.0.id", first.id)
        .equals("rows.1.id", second.id)
        .equals("rows.0.cells.1.value", "Laravel")
        .equals("rows.0.cells.3.value", "k")
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells
                .iter()
                .filter_map(|cell| cell["edit"]["field"].as_str())
                .collect::<Vec<_>>()
                == ["title", "value", "unit", "sort", "is_active"]
        })
        .satisfies("rows.0.actions", |actions: Vec<Value>| {
            actions
                .iter()
                .map(|a| (&a["key"], &a["url"]))
                .any(|(key, url)| key == "copy" && url.is_null())
        })
        .equals("selectable", true)
        .equals("pagination.perPage", 25)
        .equals("pagination.pageSizes", json!([5, 25, 50, 100, 250, 500]));

    let row = row(first.id);
    let mut expected = Stored::of(first.id).await?;
    let edits: [Edit; 6] = [
        ("title", json!("Laravel 13"), |s| s.english = Some("Laravel 13".into())),
        ("value", json!("42"), |s| s.value = 42),
        ("unit", json!("%"), |s| s.unit = Some("%".into())),
        ("unit", json!(""), |s| s.unit = None),
        ("sort", json!(50), |s| s.sort = Some(50)),
        ("is_active", json!(!first.is_active), |s| s.is_active = !s.is_active),
    ];
    for (field, value, change) in edits {
        authenticated(app.patch(&row).from(LIST), &session)
            .json(json!({"field":field,"value":value}))
            .await
            .assert_redirect_to(LIST);
        change(&mut expected);
        assert_eq!(
            Stored::of(first.id).await?,
            expected,
            "the {field} edit writes only {field}"
        );
    }
    authenticated(app.patch(&row).from(LIST), &session)
        .json(json!({"field":"value","value":"7"}))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.dataUpdated", "params": {} }),
        );
    let untouched = Stored::of(second.id).await?;
    assert_eq!(
        (
            untouched.english.as_deref(),
            untouched.italian.as_deref(),
            untouched.value
        ),
        (Some("PHP"), Some("Versione PHP"), 13)
    );
    Ok(())
}

#[laravel::test]
async fn titles_sort_in_the_primary_locale_and_missing_positions_as_on_mysql(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut beta = metric_with_italian("Beta", "Alfa").await?;
    let alpha = metric_with_italian("Alpha", "Zeta").await?;
    let unpositioned = create!(Metric::factory() { sort: None }).await?;
    laravel::model::update!(beta { sort: Some(i32::MIN) }).await?;
    let ids = |page: TestResponse| -> Vec<u64> {
        let rows = page
            .assert_inertia()
            .prop("rows")
            .and_then(Value::as_array)
            .cloned()
            .unwrap();
        rows.iter().map(|row| row["id"].as_u64().unwrap()).collect()
    };
    let page = app
        .get(format!("{LIST}?order_by[]=sort&order_type[]=asc"))
        .with_cookies_from(&session)
        .await;
    assert_eq!(ids(page), [unpositioned.id, beta.id, alpha.id]);
    let page = app
        .get(format!("{LIST}?order_by[]=sort&order_type[]=desc"))
        .with_cookies_from(&session)
        .await;
    assert_eq!(ids(page), [alpha.id, beta.id, unpositioned.id]);
    let page = app
        .get(format!("{LIST}?order_by[]=title&order_type[]=asc&order_by[]=id"))
        .with_cookies_from(&session)
        .await;
    let ordered = ids(page);
    assert!(
        ordered.iter().position(|id| *id == alpha.id) < ordered.iter().position(|id| *id == beta.id),
        "Alpha before Beta, whatever the Italian titles"
    );
    Ok(())
}

#[laravel::test]
async fn metrics_and_their_translations_are_deleted_singly_and_in_bulk(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let first = metric_with_italian("One", "Uno").await?;
    let second = metric_with_italian("Two", "Due").await?;
    let third = metric_with_italian("Three", "Tre").await?;
    authenticated(app.delete(row(first.id)).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    assert!(Metric::find(first.id).await?.is_none());
    assert_eq!(MetricTranslation::query().count().await?, 4);
    authenticated(app.delete(LIST).from(LIST), &session)
        .json(json!({"ids":[second.id,third.id]}))
        .await
        .assert_redirect_to(LIST);
    app.assert_database_empty("metrics").await;
    app.assert_database_empty("metric_translations").await;
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn unconfigured_secondary_input_is_ignored_before_decoding(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut input = body();
    input["secondary"] = json!({"it": {"title": false}});
    authenticated(app.post(CREATE), &session)
        .json(input.clone())
        .await
        .assert_redirect();
    let saved = Metric::query().sole().await?;
    let url = edit(saved.id);
    input["title"] = json!("Edited");
    input["secondary"] = json!({"it": {"title": "a".repeat(256)}});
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

#[laravel::test]
async fn sorted_metrics_are_the_active_ones_by_position_with_a_missing_one_first(
    _app: Application,
) -> laravel::Result<()> {
    let second = create!(Metric::factory() { sort: Some(2), is_active: true }).await?;
    let unpositioned = create!(Metric::factory() { sort: None, is_active: true }).await?;
    let first = create!(Metric::factory() { sort: Some(1), is_active: true }).await?;
    create!(Metric::factory() { sort: Some(0), is_active: false }).await?;

    let ids: Vec<u64> = Metric::query()
        .sorted()
        .get()
        .await?
        .iter()
        .map(|metric| metric.id)
        .collect();

    assert_eq!(ids, [unpositioned.id, first.id, second.id]);

    Ok(())
}

#[laravel::test]
async fn the_metric_form_draws_the_field_spec(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let metric = Metric::factory().create().await?;
    let expected = json!([
        {
            "key": "title", "kind": "input", "label": "field.title", "required": true, "perLocale": true,
            "width": null, "modalWidth": null, "tab": "content",
        },
        {
            "key": "value", "kind": "integer", "min": null, "max": null, "label": "field.value", "required": true,
            "perLocale": false, "width": "col-span-12 md:col-span-2",
            "modalWidth": "col-span-4 sm:col-span-2 lg:col-span-1", "tab": "content",
        },
        {
            "key": "unit", "kind": "input", "label": "field.unit", "required": false, "perLocale": false,
            "width": null, "modalWidth": null, "tab": "content",
        },
        {
            "key": "sort", "kind": "integer", "min": 0, "max": null, "label": "field.sort", "required": false,
            "perLocale": false, "width": "col-span-12 sm:col-span-9 lg:col-span-10",
            "modalWidth": "col-span-4 sm:col-span-2 lg:col-span-1", "class": "w-[80px] min-w-[80px]", "tab": "content",
        },
        {
            "key": "is_active", "kind": "checkbox", "label": "field.isActive", "required": false, "perLocale": false,
            "width": null, "modalWidth": null, "tab": "content",
        },
    ]);
    for url in [CREATE.to_string(), edit(metric.id)] {
        app.get(&url)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("fields", expected.clone());
    }
    Ok(())
}

#[laravel::test]
async fn a_save_that_fails_on_its_texts_writes_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let kept = metric_with_italian("Kept", "Tenuta").await?;
    db::query!("ALTER TABLE metric_translations ADD CONSTRAINT not_refused CHECK (title <> 'Refused')")
        .statement()
        .await?;

    let mut input = body();
    input["secondary"]["it"]["title"] = json!("Refused");
    for request in [app.post(CREATE), app.put(edit(kept.id))] {
        authenticated(request.json(input.clone()), &session)
            .await
            .assert_status(500);
    }

    assert_eq!(Metric::query().count().await?, 1);
    let saved = Metric::find_or_fail(kept.id).await?;
    assert_eq!(
        (saved.value, saved.unit.as_deref(), saved.sort),
        (13, Some("k"), Some(20))
    );
    assert_eq!(title_in(kept.id, "en").await?.as_deref(), Some("Kept"));
    assert_eq!(title_in(kept.id, "it").await?.as_deref(), Some("Tenuta"));
    Ok(())
}
