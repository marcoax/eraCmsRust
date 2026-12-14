use app::models::{AdminUser, Role};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/roles";
const PASSWORD: &str = "Str0ng!Passw0rd";

fn authenticated(request: TestRequest, login: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
}

async fn logged_in_as(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().role(role) { email: "ada@example.com", password: PASSWORD }).await?;
    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await)
}

#[laravel::test]
async fn su_saves_name_display_name_and_level(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor" }).await?;
    let row = format!("{LIST}/{}", role.id);

    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("name", "writer")])
        .await
        .assert_redirect_to(LIST);
    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("display_name", "Writer")])
        .await
        .assert_redirect_to(LIST);
    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("level", "7")])
        .await
        .assert_redirect_to(LIST);

    let role = Role::find_or_fail(role.id).await?;
    assert_eq!(role.name, "writer");
    assert_eq!(role.display_name.as_deref(), Some("Writer"));
    assert_eq!(role.level, Some(7));
    Ok(())
}

#[laravel::test]
async fn a_taken_name_and_a_bad_level_are_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", level: 3 }).await?;
    let row = format!("{LIST}/{}", role.id);

    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("name", "su")])
        .await
        .assert_invalid_messages(&[("name", "list.nameTaken")]);
    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("name", "editor")])
        .await
        .assert_redirect_to(LIST);
    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("name", "")])
        .await
        .assert_invalid_messages(&[("name", "list.nameRequired")]);
    authenticated(app.patch(&row), &login)
        .from(LIST)
        .form([("level", "high")])
        .await
        .assert_invalid_messages(&[("level", "list.levelInvalid")]);

    let role = Role::find_or_fail(role.id).await?;
    assert_eq!(role.name, "editor");
    assert_eq!(role.level, Some(3));
    Ok(())
}

#[laravel::test]
async fn other_sections_refuse_the_role_columns(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = create!(app::models::Domain::factory() { value: "old" }).await?;

    authenticated(app.patch(format!("/admin-era/list/domains/{}", domain.id)), &login)
        .from("/admin-era/list/domains")
        .form([("level", "3")])
        .await
        .assert_forbidden();
    Ok(())
}
