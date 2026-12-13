use app::models::{AdminUser, Domain};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::json;

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/domains";
const PASSWORD: &str = "Str0ng!Passw0rd";

fn authenticated(request: TestRequest, login: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
}

async fn logged_in_as(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().role(role) {
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await?;

    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await)
}

#[laravel::test]
async fn su_sees_the_domain_values_ordered_by_domain(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let template = create!(Domain::factory() { domain: "template" }).await?;
    let imagetype = create!(Domain::factory() { domain: "imagetype" }).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section", json!({ "key": "domains", "label": "section.domains" }))
        .equals("rows.0.id", imagetype.id)
        .equals("rows.1.id", template.id)
        .equals("rows.1.cells.2.value", template.translation.title.clone())
        .equals(
            "rows.1.actions.0.url",
            format!("{}/admin-era/edit/domains/{}", laravel::config().app.url, template.id),
        );

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_open_the_domain_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin-era");

    Ok(())
}

#[laravel::test]
async fn an_admin_does_not_find_domain_in_the_navigation(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;

    app.get("/admin-era")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<serde_json::Value>| {
            sections.iter().all(|section| section["key"] != "domains")
        });

    Ok(())
}

#[laravel::test]
async fn su_saves_value_sort_and_is_active_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = create!(Domain::factory() { value: "old", sort: 1, is_active: false }).await?;
    let row = format!("{LIST}/{}", domain.id);

    for field in [("value", "new"), ("sort", "7"), ("is_active", "true")] {
        authenticated(app.patch(&row), &login)
            .from(LIST)
            .form([field])
            .await
            .assert_redirect_to(LIST);
    }

    let domain = Domain::find_or_fail(domain.id).await?;
    assert_eq!(domain.value, "new");
    assert_eq!(domain.sort, 7);
    assert!(domain.is_active);

    Ok(())
}

#[laravel::test]
async fn an_empty_value_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = create!(Domain::factory() { value: "old" }).await?;

    authenticated(app.patch(format!("{LIST}/{}", domain.id)), &login)
        .from(LIST)
        .form([("value", "")])
        .await
        .assert_invalid_messages(&[("value", "list.valueRequired")]);

    assert_eq!(Domain::find_or_fail(domain.id).await?.value, "old");

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_save_from_the_domain_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let domain = create!(Domain::factory() { value: "old" }).await?;

    authenticated(app.patch(format!("{LIST}/{}", domain.id)), &login)
        .from(LIST)
        .form([("value", "new")])
        .await
        .assert_forbidden();

    assert_eq!(Domain::find_or_fail(domain.id).await?.value, "old");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_read_or_change_domains(app: Application) -> laravel::Result<()> {
    let domain = Domain::factory().create().await?;
    app.get(LIST).await.assert_redirect_to(LOGIN);
    app.patch(format!("{LIST}/{}", domain.id))
        .form([("value", "changed")])
        .await
        .assert_redirect_to(LOGIN);
    app.delete(LIST)
        .form([("ids[]", domain.id.to_string())])
        .await
        .assert_redirect_to(LOGIN);

    assert_eq!(Domain::find_or_fail(domain.id).await?.value, domain.value);
    Ok(())
}

#[laravel::test]
async fn even_su_cannot_delete_domain_values(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = Domain::factory().create().await?;

    authenticated(app.delete(LIST), &login)
        .form([("ids[]", domain.id.to_string())])
        .await
        .assert_forbidden();

    Domain::find_or_fail(domain.id).await?;
    Ok(())
}

#[laravel::test]
async fn domain_edits_require_a_valid_csrf_token_even_on_same_origin(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = Domain::factory().create().await?;

    for token in [None, Some("forged")] {
        let request = app
            .patch(format!("{LIST}/{}", domain.id))
            .with_cookies_from(&login)
            .header("sec-fetch-site", "same-origin")
            .form([("value", "changed")]);
        let request = match token {
            Some(token) => request.header("X-CSRF-TOKEN", token),
            None => request,
        };
        request.await.assert_forbidden();
    }

    assert_eq!(Domain::find_or_fail(domain.id).await?.value, domain.value);
    Ok(())
}
