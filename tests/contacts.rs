use app::models::{AdminUser, Contact};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::Timestamp;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/contacts";
const CREATE: &str = "/admin-era/create/contacts";
const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";

async fn login(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    let password = "Str0ng!Passw0rd";
    let user = create!(AdminUser::factory().role(role) { password: password }).await?;
    Ok(app
        .post(LOGIN)
        .form([("email", user.email.as_str()), ("password", password)])
        .await)
}

fn authenticated(request: TestRequest, session: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(session)
        .header("sec-fetch-site", "same-origin")
        .header("X-CSRF-TOKEN", session.cookie("XSRF-TOKEN").unwrap())
}

fn at(moment: &str) -> Timestamp {
    moment.parse().expect("a valid timestamp")
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

fn ids(page: &TestResponse) -> Vec<u64> {
    let page = page.assert_inertia();
    let rows = page.prop("rows").and_then(Value::as_array).unwrap();
    rows.iter().map(|row| row["id"].as_u64().unwrap()).collect()
}

/// Everything the admin must leave alone.
fn content(contact: Contact) -> impl PartialEq + std::fmt::Debug {
    (
        (contact.id, contact.subject, contact.message, contact.created_at),
        (contact.name, contact.surname, contact.company),
        (contact.email, contact.phone),
    )
}

#[laravel::test]
async fn su_admin_and_user_open_the_requests_and_mark_them_as_read(app: Application) -> laravel::Result<()> {
    let contact = Contact::factory().create().await?;
    let row = format!("{LIST}/{}", contact.id);
    let mark = || app.patch(&row).from(LIST);
    app.get(LIST).await.assert_redirect_to(LOGIN);
    mark()
        .form([("field", "status"), ("value", "1")])
        .await
        .assert_redirect_to(LOGIN);

    let refused = login(&app, "Guest").await?;
    app.get(LIST)
        .with_cookies_from(&refused)
        .await
        .assert_redirect_to(DASHBOARD);
    authenticated(mark(), &refused)
        .json(json!({ "field": "status", "value": true }))
        .await
        .assert_forbidden();
    app.get(DASHBOARD)
        .with_cookies_from(&refused)
        .await
        .assert_inertia()
        .has_count("sections", 0);
    assert!(!Contact::find_or_fail(contact.id).await?.status);

    for role in ["su", "admin", "user"] {
        let allowed = login(&app, role).await?;
        app.get(DASHBOARD)
            .with_cookies_from(&allowed)
            .await
            .assert_inertia()
            .equals("sectionCounts.contacts", 1);
        for (value, read) in [(json!(true), true), (json!("0"), false)] {
            authenticated(mark(), &allowed)
                .json(json!({ "field": "status", "value": value }))
                .await
                .assert_redirect_to(LIST);
            assert_eq!(Contact::find_or_fail(contact.id).await?.status, read, "{role}");
            app.get(LIST)
                .with_cookies_from(&allowed)
                .await
                .assert_inertia()
                .equals("rows.0.cells.6.value", read);
        }
    }
    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_latest_request_first(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let older = create!(Contact::factory() { name: None, surname: None, email: None }).await?;
    let message = "First line\nSecond line ".repeat(40);
    let newer = create!(Contact::factory() {
        email: some("ada@example.org"),
        name: some("Ada"),
        surname: some("Lovelace"),
        company: some("Analytical Engines"),
        message: message.clone(),
        status: true,
        created_at: at("2026-03-02T10:00:00Z"),
        updated_at: at("2026-03-04T10:00:00Z")
    })
    .await?;

    let page = app.get(LIST).with_cookies_from(&session).await;
    assert_eq!(ids(&page), [newer.id, older.id]);
    page.assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            let shown: Vec<_> = columns
                .iter()
                .map(|column| {
                    (
                        column["key"].as_str().unwrap(),
                        column["label"].as_str().unwrap(),
                        column["orderable"].as_bool().unwrap(),
                    )
                })
                .collect();
            shown
                == [
                    ("id", "column.id", true),
                    ("email", "column.email", true),
                    ("name", "column.name", true),
                    ("surname", "column.lastName", true),
                    ("company", "column.company", true),
                    ("message", "column.message", false),
                    ("status", "column.status", true),
                    ("created_at", "column.createdAt", true),
                    ("updated_at", "column.updatedAt", true),
                ]
        })
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells.iter().map(|cell| cell["value"].clone()).collect::<Vec<_>>()
                == [
                    json!(newer.id),
                    json!("ada@example.org"),
                    json!("Ada"),
                    json!("Lovelace"),
                    json!("Analytical Engines"),
                    json!(message),
                    json!(true),
                    json!("02/03/2026"),
                    json!("04/03/2026"),
                ]
                && cells
                    .iter()
                    .all(|cell| cell["edit"].is_null() != (cell["column"] == "status"))
        })
        .equals("rows.1.cells.2.value", Value::Null)
        .equals("rows.1.cells.6.value", false)
        .has_count("rows.0.actions", 0)
        .has_count("actions", 0)
        .has_count("search.fields", 0)
        .equals("selectable", false)
        .equals("pagination.perPage", 25);
    Ok(())
}

/// eraCms PHP orders on MySQL, where a missing value sorts below every text, the empty one included.
#[laravel::test]
async fn every_orderable_column_sorts_both_ways(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let first = create!(Contact::factory() {
        email: some("bob@example.org"),
        name: None,
        surname: some(""),
        company: some("Beta"),
        created_at: at("2026-01-03T10:00:00Z"),
        updated_at: at("2026-02-01T10:00:00Z")
    })
    .await?
    .id;
    let second = create!(Contact::factory() {
        email: None,
        name: some("Cleo"),
        surname: some("Rossi"),
        company: some(""),
        created_at: at("2026-01-01T10:00:00Z"),
        updated_at: at("2026-02-03T10:00:00Z")
    })
    .await?
    .id;
    let third = create!(Contact::factory() {
        email: some("ada@example.org"),
        name: some(""),
        surname: None,
        company: None,
        status: true,
        created_at: at("2026-01-02T10:00:00Z"),
        updated_at: at("2026-02-02T10:00:00Z")
    })
    .await?
    .id;
    for (column, ascending) in [
        ("id", [first, second, third]),
        ("email", [second, third, first]),
        ("name", [first, third, second]),
        ("surname", [third, first, second]),
        ("company", [third, second, first]),
        ("created_at", [second, third, first]),
        ("updated_at", [first, third, second]),
    ] {
        let mut expected = ascending.to_vec();
        for direction in ["asc", "desc"] {
            let page = app
                .get(format!("{LIST}?order_by[]={column}&order_type[]={direction}"))
                .with_cookies_from(&session)
                .await;
            assert_eq!(ids(&page), expected, "{column} {direction}");
            expected.reverse();
        }
    }
    for (direction, position) in [("asc", 2), ("desc", 0)] {
        let page = app
            .get(format!("{LIST}?order_by[]=status&order_type[]={direction}"))
            .with_cookies_from(&session)
            .await;
        assert_eq!(ids(&page)[position], third, "status {direction}");
    }
    Ok(())
}

#[laravel::test]
async fn only_the_status_is_written_and_only_with_a_boolean(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let contact = create!(Contact::factory() { company: some("Acme") }).await?;
    let sibling = Contact::factory().create().await?;
    let before = content(Contact::find_or_fail(contact.id).await?);
    let row = format!("{LIST}/{}", contact.id);
    let change = |field: &str, value: Value| {
        authenticated(app.patch(&row).from(LIST), &session).json(json!({ "field": field, "value": value }))
    };

    for field in [
        "id",
        "email",
        "name",
        "surname",
        "company",
        "message",
        "subject",
        "phone",
        "product",
        "request_product_id",
        "created_at",
        "updated_at",
    ] {
        change(field, json!("1")).await.assert_forbidden();
    }
    for value in [json!("maybe"), Value::Null] {
        change("status", value).await.assert_invalid(&["status"]);
    }
    let saved = Contact::find_or_fail(contact.id).await?;
    assert!(!saved.status);
    assert_eq!(content(saved), before);

    change("status", json!(true))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/List")
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.dataUpdated", "params": {} }),
        );
    let saved = Contact::find_or_fail(contact.id).await?;
    assert!(saved.status);
    assert_eq!(content(saved), before);
    assert!(!Contact::find_or_fail(sibling.id).await?.status);

    authenticated(app.patch(format!("{LIST}/999999")), &session)
        .json(json!({ "field": "status", "value": true }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn requests_have_no_form_and_are_never_deleted(app: Application) -> laravel::Result<()> {
    let contact = Contact::factory().create().await?;
    let edit = format!("/admin-era/edit/contacts/{}", contact.id);
    for role in ["su", "admin", "user"] {
        let session = login(&app, role).await?;
        for request in [app.get(CREATE), app.post(CREATE), app.get(&edit), app.put(&edit)] {
            authenticated(request, &session).await.assert_not_found();
        }
        for request in [
            app.delete(format!("{LIST}/{}", contact.id)),
            app.delete(LIST).form([("ids[]", contact.id)]),
        ] {
            authenticated(request, &session).await.assert_forbidden();
        }
    }
    assert_eq!(Contact::query().count().await?, 1);
    Ok(())
}

/// As the website form may leave it out: PHP stores an empty surname and an unread request.
#[laravel::test]
async fn a_request_without_optional_values_is_unread(_app: Application) -> laravel::Result<()> {
    let id = create!(Contact {
        subject: "Quote",
        message: "Hello"
    })
    .await?
    .id;
    let saved = Contact::find_or_fail(id).await?;
    assert!(!saved.status);
    assert_eq!((saved.name, saved.surname, saved.company), (None, some(""), None));
    Ok(())
}
