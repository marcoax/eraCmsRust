mod common;

use app::admin_form::AdminSection;
use app::models::Country;
use common::{authenticated, login as logged_in_as};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[test]
fn country_declares_its_required_text_and_vat_in_one_spec() {
    let spec = Country::field_spec();
    assert_eq!(spec.required_text("name").unwrap().max_length, Some(255));
    let iso = spec.required_text("iso_code").unwrap();
    assert_eq!(iso.max_length, Some(3));
    assert!(iso.unique.is_some());
    assert_eq!(spec.decimal("vat").unwrap().step(), "0.1");
}

#[laravel::test]
async fn a_country_is_active_by_default_and_requires_vat_even_when_zero(_app: Application) -> laravel::Result<()> {
    db::query!("INSERT INTO countries (name, iso_code, vat, created_at, updated_at) VALUES ('Andorra', 'AD', 0.0, now(), now())")
        .statement()
        .await?;

    let country = Country::query()
        .filter(Country::iso_code.eq("AD"))
        .first_or_fail()
        .await?;
    assert!(!country.eu);
    assert!(country.is_active);
    assert_eq!(country.vat.to_string(), "0.0");

    let updated = db::query!("UPDATE countries SET vat = 4.5 WHERE iso_code = 'AD' RETURNING CAST(vat AS TEXT)")
        .scalar::<String>()
        .await?;
    assert_eq!(updated.as_deref(), Some("4.5"));

    let missing = db::query!("UPDATE countries SET vat = NULL WHERE iso_code = 'AD'")
        .statement()
        .await;
    assert!(missing.is_err(), "a missing VAT rate must be rejected");
    for flag in [
        db::query!("UPDATE countries SET eu = NULL WHERE iso_code = 'AD'"),
        db::query!("UPDATE countries SET is_active = NULL WHERE iso_code = 'AD'"),
    ] {
        assert!(flag.statement().await.is_err(), "a missing flag must be rejected");
    }
    Ok(())
}

#[laravel::test]
async fn two_countries_cannot_share_an_iso_code(_app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO countries (name, iso_code, vat, created_at, updated_at)
         VALUES ('Italy', 'IT', 22.0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .statement()
    .await?;
    let error = db::query!(
        "INSERT INTO countries (name, iso_code, vat, created_at, updated_at)
         VALUES ('France', 'IT', 20.0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .statement()
    .await
    .expect_err("the ISO code is already assigned");
    assert!(db::is_unique_violation(&error), "unexpected error: {error}");
    Ok(())
}

const LIST: &str = "/admin-era/list/countries";
const CREATE: &str = "/admin-era/create/countries";

fn country(name: &str, iso_code: &str, vat: &str) -> Value {
    json!({"name": name, "iso_code": iso_code, "vat": vat, "eu": true, "is_active": false})
}

#[laravel::test]
async fn a_country_is_created_reopened_and_edited_in_the_form(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .satisfies("fields", |fields: Vec<Value>| {
            let keys: Vec<_> = fields.iter().map(|field| field["key"].clone()).collect();
            keys == ["name", "iso_code", "vat", "eu", "is_active"]
        })
        .equals("fields.0.label", "field.name")
        .equals("fields.1.label", "field.isoCode")
        .equals("fields.2.label", "field.vat")
        .equals("fields.3.label", "field.eu")
        .equals("fields.4.label", "field.isActive")
        .equals("fields.2.kind", "decimal")
        .equals("fields.2.step", "0.1")
        .equals("fields.2.required", true)
        .equals(
            "values",
            json!({"name": "", "iso_code": "", "vat": null, "eu": false, "is_active": true}),
        );

    authenticated(app.post(CREATE), &login)
        .json(country("Italy", "IT", "22.5"))
        .await
        .assert_redirect();
    let saved = Country::query()
        .filter(Country::iso_code.eq("IT"))
        .first_or_fail()
        .await?;
    let edit = format!("/admin-era/edit/countries/{}", saved.id);
    app.get(&edit)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values", country("Italy", "IT", "22.5"));

    authenticated(app.put(&edit), &login)
        .json(json!({"name": "Italia", "iso_code": "IT", "vat": 0, "eu": false, "is_active": true}))
        .await
        .assert_redirect_to(&edit);
    let saved = Country::find_or_fail(saved.id).await?;
    assert_eq!((saved.name.as_str(), saved.iso_code.as_str()), ("Italia", "IT"));
    assert_eq!(saved.vat.to_string(), "0.0");
    assert!(!saved.eu && saved.is_active);
    Ok(())
}

#[laravel::test]
async fn each_country_save_shows_its_notice(app: Application) -> laravel::Result<()> {
    let session = logged_in_as(&app, "su").await?;
    authenticated(app.post(CREATE), &session)
        .json(country("Italy", "it", "22"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "Italy" } }),
        );
    let id = Country::query().sole().await?.id;

    for request in [
        app.put(format!("/admin-era/edit/countries/{id}"))
            .json(country("Italia", "it", "4")),
        app.patch(format!("{LIST}/{id}"))
            .from(LIST)
            .json(json!({"field": "name", "value": "Italy"})),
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
async fn the_form_and_list_refuse_invalid_country_values(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    create!(Country::factory() { iso_code: "FR" }).await?;
    let italy = create!(Country::factory() { name: "Italy", iso_code: "IT" }).await?;
    let vat = italy.vat.to_string();
    let edit = format!("/admin-era/edit/countries/{}", italy.id);
    let row = format!("{LIST}/{}", italy.id);

    for (field, value) in [
        ("name", ""),
        ("iso_code", ""),
        ("iso_code", "FR"),
        ("iso_code", "ITAL"),
        ("vat", ""),
        ("vat", "abc"),
        ("vat", "-1"),
        ("vat", "22.55"),
        ("vat", "1000"),
    ] {
        let mut body = country("Italia", "ITA", "4");
        body[field] = json!(value);
        authenticated(app.post(CREATE).from(CREATE), &login)
            .json(body.clone())
            .await
            .assert_invalid(&[field]);
        authenticated(app.put(&edit).from(&edit), &login)
            .json(body)
            .await
            .assert_invalid(&[field]);
        authenticated(app.patch(&row).from(LIST), &login)
            .json(json!({"field": field, "value": value}))
            .await
            .assert_invalid(&[field]);
    }

    for (field, value, message) in [
        ("iso_code", "fr", "list.isoCodeTaken"),
        ("vat", "abc", "list.vatInvalid"),
        ("vat", "22,5", "list.vatInvalid"),
    ] {
        let mut body = country("Italia", "ITA", "4");
        body[field] = json!(value);
        for request in [app.post(CREATE).from(CREATE), app.put(&edit).from(&edit)] {
            authenticated(request, &login)
                .json(body.clone())
                .await
                .assert_invalid_messages(&[(field, message)]);
        }
        authenticated(app.patch(&row).from(LIST), &login)
            .json(json!({"field": field, "value": value}))
            .await
            .assert_invalid_messages(&[(field, message)]);
    }

    assert_eq!(Country::query().count().await?, 2);
    let saved = Country::find_or_fail(italy.id).await?;
    assert_eq!((saved.name.as_str(), saved.iso_code.as_str()), ("Italy", "IT"));
    assert_eq!(saved.vat.to_string(), vat);
    Ok(())
}

#[laravel::test]
async fn omitted_and_null_vat_never_overwrite_a_country(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let italy = create!(Country::factory() { name: "Italy", iso_code: "IT" }).await?;
    let edit = format!("/admin-era/edit/countries/{}", italy.id);
    let row = format!("{LIST}/{}", italy.id);
    let mut body = country("Italia", "ITA", "22");
    body.as_object_mut().unwrap().remove("vat");
    let mut null_vat = body.clone();
    null_vat["vat"] = Value::Null;
    for input in [body, null_vat] {
        authenticated(app.put(&edit).from(&edit), &login)
            .json(input)
            .await
            .assert_invalid(&["vat"]);
    }
    authenticated(app.patch(&row).from(LIST), &login)
        .json(json!({"field": "vat"}))
        .await
        .assert_forbidden();
    authenticated(app.patch(&row).from(LIST), &login)
        .json(json!({"field": "vat", "value": null}))
        .await
        .assert_invalid(&["vat"]);
    let saved = Country::find_or_fail(italy.id).await?;
    assert_eq!(saved.name, "Italy");
    assert_eq!(saved.iso_code, "IT");
    assert_eq!(saved.vat, italy.vat);
    Ok(())
}

#[laravel::test]
async fn iso_codes_are_saved_in_upper_case(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    authenticated(app.post(CREATE), &login)
        .json(country("Italy", "it", "22"))
        .await
        .assert_redirect();
    let italy = Country::query().first_or_fail().await?;
    assert_eq!(italy.iso_code, "IT");
    let edit = format!("/admin-era/edit/countries/{}", italy.id);
    let row = format!("{LIST}/{}", italy.id);

    // "it" keeps the country's own code, "ita" changes it.
    for (typed, saved) in [("it", "IT"), ("ita", "ITA")] {
        authenticated(app.put(&edit), &login)
            .json(country("Italy", typed, "22"))
            .await
            .assert_redirect_to(&edit);
        assert_eq!(Country::find_or_fail(italy.id).await?.iso_code, saved);
    }
    for (typed, saved) in [("ita", "ITA"), ("it", "IT")] {
        authenticated(app.patch(&row).from(LIST), &login)
            .json(json!({"field": "iso_code", "value": typed}))
            .await
            .assert_redirect_to(LIST);
        assert_eq!(Country::find_or_fail(italy.id).await?.iso_code, saved);
    }
    Ok(())
}

#[laravel::test]
async fn only_su_can_open_or_change_countries(app: Application) -> laravel::Result<()> {
    let italy = create!(Country::factory() { name: "Italy", iso_code: "IT" }).await?;
    let edit = format!("/admin-era/edit/countries/{}", italy.id);
    let row = format!("{LIST}/{}", italy.id);
    app.get(LIST).await.assert_redirect_to("/admin-era/login");

    for role in ["admin", "editor"] {
        let login = logged_in_as(&app, role).await?;
        app.get("/admin-era")
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .satisfies("sections", |sections: Vec<Value>| {
                sections.iter().all(|section| section["key"] != "countries")
            });
        for page in [LIST, CREATE, &edit] {
            app.get(page)
                .with_cookies_from(&login)
                .await
                .assert_redirect_to("/admin-era");
        }
        for request in [app.post(CREATE), app.put(&edit)] {
            authenticated(request, &login)
                .json(country("France", "FR", "20"))
                .await
                .assert_redirect_to("/admin-era");
        }
        authenticated(app.patch(&row), &login)
            .json(json!({"field": "name", "value": "Italia"}))
            .await
            .assert_forbidden();
    }
    assert_eq!(Country::query().count().await?, 1);
    assert_eq!(Country::find_or_fail(italy.id).await?.name, "Italy");
    Ok(())
}

#[laravel::test]
async fn su_sees_countries_by_name_and_can_filter_by_name_or_iso_code(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let italy = create!(Country::factory() { name: "Italy", iso_code: "IT" }).await?;
    let swiss = create!(Country::factory() { name: "Switzerland", iso_code: "CH" }).await?;
    let france = create!(Country::factory() { name: "France", iso_code: "FR" }).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            let keys: Vec<_> = columns.iter().map(|column| column["key"].clone()).collect();
            keys == ["id", "name", "iso_code", "vat", "eu", "is_active", "updated_at"]
                && columns.iter().all(|column| column["orderable"] == true)
        })
        .equals("columns.0.type", "text")
        .equals("columns.1.type", "editable")
        .equals("columns.2.type", "editable")
        .equals("columns.3.type", "editable")
        .equals("columns.4.type", "boolean")
        .equals("columns.5.type", "boolean")
        .equals("columns.6.type", "date")
        .equals("rows.0.id", france.id)
        .equals("rows.1.id", italy.id)
        .equals("rows.2.id", swiss.id)
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            let fields: Vec<_> = cells.iter().filter_map(|cell| cell["edit"]["field"].as_str()).collect();
            fields == ["name", "iso_code", "vat", "eu", "is_active"]
        })
        .has_count("actions", 1)
        .equals("actions.0.key", "create")
        .has_count("rows.0.actions", 1)
        .equals("rows.0.actions.0.key", "edit")
        .equals("selectable", false)
        .has_count("search.fields", 2)
        .equals("search.fields.0.key", "name")
        .equals("search.fields.0.type", "text")
        .equals("search.fields.1.key", "iso_code")
        .equals("search.fields.1.type", "text");

    for (filter, id) in [("name=tal", italy.id), ("iso_code=FR", france.id)] {
        app.get(format!("{LIST}?{filter}"))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .has_count("rows", 1)
            .equals("rows.0.id", id);
    }
    Ok(())
}

#[laravel::test]
async fn even_su_cannot_delete_countries(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let country = Country::factory().create().await?;
    authenticated(app.delete(format!("{LIST}/{}", country.id)), &login)
        .await
        .assert_forbidden();
    authenticated(app.delete(LIST), &login)
        .form([("ids[]", country.id.to_string())])
        .await
        .assert_forbidden();
    Country::find_or_fail(country.id).await?;
    Ok(())
}

#[laravel::test]
async fn inline_edits_change_only_the_selected_country_field(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let vat = "22.0".parse::<laravel::numeric::Decimal>()?;
    let italy = create!(Country::factory() { name: "Italy", iso_code: "IT", vat: vat }).await?;
    let row = format!("{LIST}/{}", italy.id);
    let mut expected = json!({"name": "Italy", "iso_code": "IT", "vat": "22.0", "eu": false, "is_active": true});
    for (field, value) in [
        ("name", json!("Italia")),
        ("iso_code", json!("ITA")),
        ("vat", json!("999.9")),
        ("eu", json!(true)),
        ("is_active", json!(false)),
    ] {
        authenticated(app.patch(&row).from(LIST), &login)
            .json(json!({"field": field, "value": value}))
            .await
            .assert_redirect_to(LIST);
        expected[field] = value;
        let saved = Country::find_or_fail(italy.id).await?;
        assert_eq!(saved.name, expected["name"]);
        assert_eq!(saved.iso_code, expected["iso_code"]);
        assert_eq!(saved.vat.to_string(), expected["vat"]);
        assert_eq!(saved.eu, expected["eu"]);
        assert_eq!(saved.is_active, expected["is_active"]);
    }
    Ok(())
}
