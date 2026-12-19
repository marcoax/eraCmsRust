use app::models::{AdminUser, Newsletter};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::Timestamp;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/newsletters";
const CREATE: &str = "/admin-era/create/newsletters";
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

fn ids(page: &TestResponse) -> Vec<u64> {
    let page = page.assert_inertia();
    let rows = page.prop("rows").and_then(Value::as_array).unwrap();
    rows.iter().map(|row| row["id"].as_u64().unwrap()).collect()
}

#[laravel::test]
async fn only_su_and_admin_open_and_delete_the_subscriptions(app: Application) -> laravel::Result<()> {
    let newsletter = Newsletter::factory().create().await?;
    let row = format!("{LIST}/{}", newsletter.id);
    let deletions = || [app.delete(&row), app.delete(LIST).form([("ids[]", newsletter.id)])];
    app.get(LIST).await.assert_redirect_to(LOGIN);
    for request in deletions() {
        request.await.assert_redirect_to(LOGIN);
    }
    for role in ["user", "Guest"] {
        let refused = login(&app, role).await?;
        app.get(LIST)
            .with_cookies_from(&refused)
            .await
            .assert_redirect_to(DASHBOARD);
        for request in deletions() {
            authenticated(request, &refused).await.assert_forbidden();
        }
        app.get(DASHBOARD)
            .with_cookies_from(&refused)
            .await
            .assert_inertia()
            .satisfies("sections", |sections: Vec<Value>| {
                sections.iter().all(|section| section["key"] != "newsletters")
            });
    }
    assert!(Newsletter::find(newsletter.id).await?.is_some());

    for role in ["su", "admin"] {
        let allowed = login(&app, role).await?;
        app.get(LIST).with_cookies_from(&allowed).await.assert_ok();
        app.get(DASHBOARD)
            .with_cookies_from(&allowed)
            .await
            .assert_inertia()
            .equals("sectionCounts.newsletters", 1);
        let own = Newsletter::factory().create().await?;
        authenticated(app.delete(format!("{LIST}/{}", own.id)).from(LIST), &allowed)
            .await
            .assert_redirect_to(LIST);
        assert!(Newsletter::find(own.id).await?.is_none());
    }
    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_latest_subscriptions_first(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let newest = create!(Newsletter::factory() {
        locale: "en",
        email: "ada@example.org",
        coupon_code: Some("WELCOME10".to_owned()),
        created_at: at("2026-03-02T10:00:00Z")
    })
    .await?;
    let oldest = create!(Newsletter::factory() { created_at: at("2026-01-01T10:00:00Z") }).await?;
    let middle = create!(Newsletter::factory() { created_at: at("2026-02-01T10:00:00Z") }).await?;
    let tied = create!(Newsletter::factory() { created_at: at("2026-02-01T10:00:00Z") }).await?;

    let page = app.get(LIST).with_cookies_from(&session).await;
    assert_eq!(ids(&page), [newest.id, middle.id, tied.id, oldest.id]);
    page.assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            let shown: Vec<_> = columns
                .iter()
                .map(|column| (column["key"].as_str().unwrap(), column["label"].as_str().unwrap()))
                .collect();
            shown
                == [
                    ("id", "column.id"),
                    ("locale", "column.locale"),
                    ("email", "column.email"),
                    ("coupon", "column.coupon"),
                    ("created_at", "column.createdAt"),
                ]
                && columns.iter().all(|column| column["orderable"] == true)
        })
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells.iter().map(|cell| cell["value"].clone()).collect::<Vec<_>>()
                == [
                    json!(newest.id),
                    json!("en"),
                    json!("ada@example.org"),
                    json!("WELCOME10"),
                    json!("02/03/2026"),
                ]
                && cells.iter().all(|cell| cell["edit"].is_null())
        })
        .equals("rows.1.cells.3.value", Value::Null)
        .equals("rows.0.label", "ada@example.org")
        .has_count("rows.0.actions", 1)
        .equals("rows.0.actions.0.key", "delete")
        .has_count("actions", 0)
        .has_count("search.fields", 0)
        .equals("selectable", true)
        .equals("pagination.perPage", 25);
    Ok(())
}

/// eraCms PHP orders on MySQL, where a missing coupon sorts below every code.
#[laravel::test]
async fn every_column_sorts_both_ways(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let first = create!(Newsletter::factory() {
        locale: "it",
        email: "bob@example.org",
        created_at: at("2026-01-03T10:00:00Z")
    })
    .await?
    .id;
    let second = create!(Newsletter::factory() {
        locale: "en",
        email: "cleo@example.org",
        coupon_code: Some("BBB".to_owned()),
        created_at: at("2026-01-01T10:00:00Z")
    })
    .await?
    .id;
    let third = create!(Newsletter::factory() {
        locale: "fr",
        email: "ada@example.org",
        coupon_code: Some("AAA".to_owned()),
        created_at: at("2026-01-02T10:00:00Z")
    })
    .await?
    .id;
    for (column, ascending) in [
        ("id", [first, second, third]),
        ("locale", [second, third, first]),
        ("email", [third, first, second]),
        ("coupon", [first, third, second]),
        ("created_at", [second, third, first]),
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
    Ok(())
}

#[laravel::test]
async fn a_missing_coupon_sorts_below_an_empty_one(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let empty = create!(Newsletter::factory() { coupon_code: Some(String::new()) })
        .await?
        .id;
    let missing = Newsletter::factory().create().await?.id;
    for (direction, expected) in [("asc", [missing, empty]), ("desc", [empty, missing])] {
        let page = app
            .get(format!("{LIST}?order_by[]=coupon&order_type[]={direction}"))
            .with_cookies_from(&session)
            .await;
        assert_eq!(ids(&page), expected, "{direction}");
    }
    Ok(())
}

#[laravel::test]
async fn subscriptions_are_deleted_with_and_without_a_coupon(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let coupon = || Some("WELCOME10".to_owned());
    let single = create!(Newsletter::factory() { coupon_code: coupon() }).await?;
    let plain = Newsletter::factory().create().await?;
    let with_coupon = create!(Newsletter::factory() { coupon_code: coupon() }).await?;
    let without_coupon = Newsletter::factory().create().await?;
    let kept = create!(Newsletter::factory() { coupon_code: coupon() }).await?;
    for id in [single.id, plain.id] {
        authenticated(app.delete(format!("{LIST}/{id}")).from(LIST), &session)
            .await
            .assert_redirect_to(LIST);
        assert!(Newsletter::find(id).await?.is_none());
    }
    assert_eq!(Newsletter::query().count().await?, 3);
    authenticated(app.delete(LIST).from(LIST), &session)
        .json(json!({ "ids": [with_coupon.id, without_coupon.id] }))
        .await
        .assert_redirect_to(LIST);
    let left = Newsletter::query().sole().await?;
    assert_eq!((left.id, left.coupon_code), (kept.id, coupon()));
    Ok(())
}

#[laravel::test]
async fn subscriptions_have_no_form_and_no_inline_edit(app: Application) -> laravel::Result<()> {
    let newsletter = create!(Newsletter::factory() { email: "ada@example.org" }).await?;
    let edit = format!("/admin-era/edit/newsletters/{}", newsletter.id);
    for role in ["su", "admin"] {
        let session = login(&app, role).await?;
        for request in [app.get(CREATE), app.post(CREATE), app.get(&edit), app.put(&edit)] {
            authenticated(request, &session).await.assert_not_found();
        }
        for field in ["id", "locale", "email", "coupon", "coupon_code", "created_at"] {
            authenticated(app.patch(format!("{LIST}/{}", newsletter.id)), &session)
                .json(json!({ "field": field, "value": "xx" }))
                .await
                .assert_forbidden();
        }
    }
    let saved = Newsletter::query().sole().await?;
    assert_eq!(
        (saved.email.as_str(), saved.locale, saved.coupon_code),
        ("ada@example.org", newsletter.locale, None)
    );
    Ok(())
}
