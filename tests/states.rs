mod common;

use app::models::{Country, State};
use common::{authenticated, login};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/states";
const CREATE: &str = "/admin-era/create/states";
const LOGIN: &str = "/admin-era/login";

#[laravel::test]
async fn only_su_can_see_and_manage_states(app: Application) -> laravel::Result<()> {
    let state = create!(State::factory() { title: "Lazio" }).await?;
    let row = format!("{LIST}/{}", state.id);
    let edit = format!("/admin-era/edit/states/{}", state.id);
    let session = login(&app, "admin").await?;
    app.get("/admin-era")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.iter().all(|section| section["key"] != "states")
        });
    for page in [LIST, CREATE, &edit] {
        app.get(page).await.assert_redirect_to(LOGIN);
        app.get(page)
            .with_cookies_from(&session)
            .await
            .assert_redirect_to("/admin-era");
    }
    let su = login(&app, "su").await?;
    let body = json!({"title":"Molise", "country_id":state.country_id,"is_active":false});
    let writes = || {
        [
            app.post(CREATE).json(body.clone()),
            app.put(&edit).json(body.clone()),
            app.patch(&row).json(json!({"field":"title","value":"Molise"})),
            app.delete(&row),
            app.delete(LIST).json(json!({"ids":[state.id]})),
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
        authenticated(request, &session).await.assert_redirect_to("/admin-era");
    }
    for request in [patch, delete, bulk] {
        authenticated(request, &session).await.assert_forbidden();
    }
    for token in [None, Some("forged")] {
        for request in writes() {
            let request = request.with_cookies_from(&su).header("sec-fetch-site", "same-origin");
            match token {
                Some(value) => request.header("X-CSRF-TOKEN", value),
                None => request,
            }
            .await
            .assert_forbidden();
        }
    }
    assert_eq!(State::query().count().await?, 1);
    assert_eq!(State::find_or_fail(state.id).await?.title, "Lazio");
    Ok(())
}

#[laravel::test]
async fn the_form_saves_the_country_title_and_both_checkbox_values(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let italy = create!(Country::factory() {name: "Italy"}).await?;
    let france = create!(Country::factory() {name: "France"}).await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals(
            "fields.0.options",
            json!([{"value":france.id,"label":"France"},{"value":italy.id,"label":"Italy"}]),
        )
        .equals("values", json!({"country_id":null,"title":"","is_active":true}));
    let body = json!({"country_id":italy.id,"title":"Veneto","is_active":false});
    authenticated(app.post(CREATE), &session)
        .json(body.clone())
        .await
        .assert_redirect();
    let saved = State::query().first_or_fail().await?;
    let edit = format!("/admin-era/edit/states/{}", saved.id);
    app.get(&edit)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", body);
    authenticated(app.put(&edit), &session)
        .json(json!({"country_id":france.id,"title":"Bretagne","is_active":true}))
        .await
        .assert_redirect_to(&edit);
    let saved = State::find_or_fail(saved.id).await?;
    assert_eq!(
        (saved.country_id, saved.title.as_str(), saved.is_active),
        (france.id, "Bretagne", true)
    );
    Ok(())
}

#[laravel::test]
async fn each_state_save_shows_its_notice(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let italy = Country::factory().create().await?;
    authenticated(app.post(CREATE), &session)
        .json(json!({"country_id": italy.id, "title": "Veneto", "is_active": true}))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "Veneto" } }),
        );
    let id = State::query().sole().await?.id;

    for request in [
        app.put(format!("/admin-era/edit/states/{id}"))
            .json(json!({"country_id": italy.id, "title": "Lazio", "is_active": false})),
        app.patch(format!("{LIST}/{id}"))
            .from(LIST)
            .json(json!({"field": "title", "value": "Molise"})),
    ] {
        authenticated(request, &session)
            .follow_redirects()
            .await
            .assert_inertia()
            .flash(
                "notice",
                json!({ "kind": "success", "label": "message.dataUpdated", "params": {} }),
            );
    }
    Ok(())
}

#[laravel::test]
async fn invalid_states_are_not_saved(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let state = create!(State::factory() {title:"Molise"}).await?;
    let edit = format!("/admin-era/edit/states/{}", state.id);
    let row = format!("{LIST}/{}", state.id);
    for (field, value) in [
        ("country_id", Value::Null),
        ("country_id", json!(state.country_id + 1)),
        ("title", json!(" ")),
        ("title", json!("x".repeat(256))),
    ] {
        let mut body = json!({"country_id":state.country_id,"title":"Lazio","is_active":false});
        body[field] = value.clone();
        for request in [app.post(CREATE).from(CREATE), app.put(&edit).from(&edit)] {
            authenticated(request, &session)
                .json(body.clone())
                .await
                .assert_invalid(&[field]);
        }
        if field == "title" {
            authenticated(app.patch(&row).from(LIST), &session)
                .json(json!({"field":field,"value":value}))
                .await
                .assert_invalid(&[field]);
        }
    }
    assert_eq!(State::query().count().await?, 1);
    let saved = State::find_or_fail(state.id).await?;
    assert_eq!(
        (saved.country_id, saved.title.as_str(), saved.is_active),
        (state.country_id, "Molise", true)
    );
    Ok(())
}

#[laravel::test]
async fn a_missing_or_unknown_country_reports_its_message(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let state = State::factory().create().await?;
    let edit = format!("/admin-era/edit/states/{}", state.id);
    for country_id in [Value::Null, json!(state.country_id + 1)] {
        for request in [app.post(CREATE).from(CREATE), app.put(&edit).from(&edit)] {
            authenticated(request, &session)
                .json(json!({"country_id":country_id,"title":"Lazio","is_active":false}))
                .await
                .assert_invalid_messages(&[("country_id", "form.invalidCountry")]);
        }
    }
    Ok(())
}

#[laravel::test]
async fn states_are_listed_by_title_and_only_title_and_active_are_inline(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let italy = create!(Country::factory() {name:"Italy"}).await?;
    let veneto = create!(State::factory() {country: &italy, title:"Veneto"}).await?;
    let lazio = create!(State::factory() {country: &italy, title:"Lazio"}).await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().map(|c| &c["key"]).collect::<Vec<_>>()
                == ["id", "country", "title", "is_active", "created_at", "updated_at"]
        })
        .equals("rows.0.id", lazio.id)
        .equals("rows.1.id", veneto.id)
        .equals("rows.0.cells.1.value", "Italy")
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells
                .iter()
                .filter_map(|cell| cell["edit"]["field"].as_str())
                .collect::<Vec<_>>()
                == ["title", "is_active"]
        })
        .equals("selectable", true);
    let row = format!("{LIST}/{}", lazio.id);
    for (field, value, active) in [("title", json!("Puglia"), true), ("is_active", json!(false), false)] {
        authenticated(app.patch(&row).from(LIST), &session)
            .json(json!({"field":field,"value":value}))
            .await
            .assert_redirect_to(LIST);
        let saved = State::find_or_fail(lazio.id).await?;
        assert_eq!(
            (saved.title.as_str(), saved.is_active, saved.country_id),
            ("Puglia", active, italy.id)
        );
    }
    assert_eq!(State::find_or_fail(veneto.id).await?.title, "Veneto");
    Ok(())
}

#[laravel::test]
async fn deleting_states_singly_and_in_bulk_keeps_their_country(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let country = Country::factory().create().await?;
    let first = create!(State::factory() {country:&country}).await?;
    let second = create!(State::factory() {country:&country}).await?;
    let third = create!(State::factory() {country:&country}).await?;
    authenticated(app.delete(format!("{LIST}/{}", first.id)).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    assert!(State::find(first.id).await?.is_none());
    assert_eq!(State::query().count().await?, 2);
    authenticated(app.delete(LIST).from(LIST), &session)
        .json(json!({"ids":[second.id,third.id]}))
        .await
        .assert_redirect_to(LIST);
    assert_eq!(State::query().count().await?, 0);
    assert!(Country::find(country.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn a_country_in_use_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    let state = State::factory().create().await?;
    let country = Country::find_or_fail(state.country_id).await?;
    assert!(country.delete().await.is_err());
    Ok(())
}
