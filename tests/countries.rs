use app::models::{AdminUser, Country};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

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
    Ok(())
}

#[laravel::test]
async fn two_countries_cannot_share_an_iso_code(_app: Application) -> laravel::Result<()> {
    db::query!("INSERT INTO countries (name, iso_code, vat) VALUES ('Italy', 'IT', 22.0)")
        .statement()
        .await?;
    let error = db::query!("INSERT INTO countries (name, iso_code, vat) VALUES ('France', 'IT', 20.0)")
        .statement()
        .await
        .expect_err("the ISO code is already assigned");
    assert!(db::is_unique_violation(&error), "unexpected error: {error}");
    Ok(())
}

const LIST: &str = "/admin-era/list/countries";
const CREATE: &str = "/admin-era/create/countries";
const PASSWORD: &str = "Str0ng!Passw0rd";

async fn su_login(app: &Application) -> laravel::Result<TestResponse> {
    let user = create!(AdminUser::factory().su() { password: PASSWORD }).await?;
    Ok(app
        .post("/admin-era/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await)
}

fn authenticated(request: TestRequest, login: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
}

fn country(name: &str, iso_code: &str, vat: &str) -> Value {
    json!({"name": name, "iso_code": iso_code, "vat": vat, "eu": true, "is_active": false})
}

#[laravel::test]
async fn a_country_is_created_reopened_and_edited_in_the_form(app: Application) -> laravel::Result<()> {
    let login = su_login(&app).await?;
    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .satisfies("fields", |fields: Vec<Value>| {
            let keys: Vec<_> = fields.iter().map(|field| field["key"].clone()).collect();
            keys == ["name", "iso_code", "vat", "eu", "is_active"]
        })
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
async fn the_form_and_list_refuse_invalid_country_values(app: Application) -> laravel::Result<()> {
    let login = su_login(&app).await?;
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

    assert_eq!(Country::query().count().await?, 2);
    let saved = Country::find_or_fail(italy.id).await?;
    assert_eq!((saved.name.as_str(), saved.iso_code.as_str()), ("Italy", "IT"));
    assert_eq!(saved.vat.to_string(), vat);
    Ok(())
}
