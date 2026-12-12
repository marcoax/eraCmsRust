use app::models::{AdminUser, Domain};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/domains";
const PASSWORD: &str = "Str0ng!Passw0rd";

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
        .equals("rows.1.actions.0.url", json!(null));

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
