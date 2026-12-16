use app::models::AdminUser;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::Value;

const LIST: &str = "/admin-era/list/adminusers";
const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Str0ng!Passw0rd";

async fn login(app: &Application, role: &'static str) -> laravel::Result<(AdminUser, TestResponse)> {
    let actor = create!(AdminUser::factory().role(role) { first_name: "Zoe", password: PASSWORD }).await?;
    let session = app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", actor.email.as_str()), ("password", PASSWORD)])
        .await;
    Ok((actor, session))
}

fn authenticated(request: TestRequest, session: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(session)
        .header("X-CSRF-TOKEN", session.cookie("XSRF-TOKEN").unwrap())
}

#[laravel::test]
async fn admins_see_a_list_without_forms_or_superusers(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "admin").await?;
    AdminUser::factory().su().create().await?;
    let user = create!(AdminUser::factory().role("user") { first_name: "Ada" }).await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section.key", "adminusers")
        .satisfies("sections", |items: Vec<Value>| {
            items
                .iter()
                .any(|s| s["key"] == "adminusers" && s["tool"] == 1 && s["createUrl"].is_null())
        })
        .satisfies("columns", |cols: Vec<Value>| {
            cols.iter().map(|c| &c["key"]).collect::<Vec<_>>()
                == [
                    "id",
                    "roles",
                    "email",
                    "first_name",
                    "last_name",
                    "is_active",
                    "created_at",
                    "updated_at",
                ]
        })
        .equals("pagination.total", 2)
        .equals("rows.0.id", user.id)
        .equals("rows.0.cells.1.value", "user")
        .equals("rows.1.id", actor.id)
        .has_count("actions", 0)
        .has_count("rows.0.actions", 1)
        .equals("rows.0.actions.0.key", "delete");
    let create = "/admin-era/create/adminusers";
    let edit = format!("/admin-era/edit/adminusers/{}", user.id);
    for request in [app.get(create), app.post(create), app.get(&edit), app.put(&edit)] {
        authenticated(request, &session).await.assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn su_sees_self_and_all_other_superusers(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "su").await?;
    let other = AdminUser::factory().su().create().await?;
    let inactive = AdminUser::factory().su().inactive().create().await?;
    let admin = AdminUser::factory().role("admin").create().await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("rows", move |rows: Vec<Value>| {
            [actor.id, other.id, inactive.id, admin.id]
                .iter()
                .all(|id| rows.iter().any(|r| r["id"] == *id))
        });
    Ok(())
}

#[laravel::test]
async fn tools_and_direct_requests_are_restricted_to_admin_and_su(app: Application) -> laravel::Result<()> {
    app.get(LIST).await.assert_redirect_to(LOGIN);
    let (actor, session) = login(&app, "user").await?;
    app.get("/admin-era")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("sections", |items: Vec<Value>| {
            items.iter().all(|s| s["key"] != "adminusers")
        });
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin-era");
    assert_refused(&app, &session, &actor).await
}

async fn assert_refused(app: &Application, session: &TestResponse, target: &AdminUser) -> laravel::Result<()> {
    let path = format!("{LIST}/{}", target.id);
    authenticated(app.patch(&path), session)
        .form([("is_active", "0")])
        .await
        .assert_forbidden();
    authenticated(app.delete(&path), session).await.assert_forbidden();
    authenticated(app.delete(LIST), session)
        .form([("ids[]", target.id.to_string())])
        .await
        .assert_forbidden();
    assert!(AdminUser::find_or_fail(target.id).await?.is_active);
    Ok(())
}

#[laravel::test]
async fn admins_cannot_target_hidden_superusers(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "admin").await?;
    let target = AdminUser::factory().su().create().await?;
    AdminUser::factory().su().create().await?;
    authenticated(app.patch(format!("{LIST}/{}", target.id)), &session)
        .form([("email", "changed@example.org")])
        .await
        .assert_forbidden();
    assert_eq!(AdminUser::find_or_fail(target.id).await?.email, target.email);
    assert_refused(&app, &session, &target).await
}

#[laravel::test]
async fn admins_cannot_reactivate_an_inactive_admin_who_also_has_su(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "admin").await?;
    let target = AdminUser::factory().role("admin").su().inactive().create().await?;
    authenticated(app.patch(format!("{LIST}/{}", target.id)), &session)
        .form([("is_active", "1")])
        .await
        .assert_forbidden();

    let saved = AdminUser::with_roles().find_or_fail(target.id).await?;
    assert!(!saved.is_active);
    assert!(saved.has_role(&["admin"]));
    assert!(saved.is_su());
    Ok(())
}

#[laravel::test]
async fn an_inactive_su_cannot_replace_the_last_active_su(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "su").await?;
    AdminUser::factory().su().inactive().create().await?;
    let other = AdminUser::factory().su().create().await?;
    authenticated(app.patch(format!("{LIST}/{}", other.id)).from(LIST), &session)
        .form([("is_active", "0")])
        .await
        .assert_redirect_to(LIST);
    assert!(!AdminUser::find_or_fail(other.id).await?.is_active);
    assert_refused(&app, &session, &actor).await
}

#[laravel::test]
async fn admins_edit_only_the_declared_cells_and_keep_valid_values_on_errors(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "admin").await?;
    let target = AdminUser::factory().create().await?;
    let path = format!("{LIST}/{}", target.id);
    for cell in [
        ("email", "Ada@Example.org"),
        ("first_name", "Ada"),
        ("last_name", "Lovelace"),
    ] {
        authenticated(app.patch(&path).from(LIST), &session)
            .form([cell])
            .await
            .assert_redirect_to(LIST);
    }
    for (field, value) in [
        ("email", actor.email.to_uppercase()),
        ("email", "bad".into()),
        ("first_name", "".into()),
        ("last_name", " ".into()),
    ] {
        authenticated(app.patch(&path).from(LIST), &session)
            .form([(field, value)])
            .await
            .assert_invalid(&[field]);
    }
    authenticated(app.patch(&path), &session)
        .form([("password", "changed")])
        .await
        .assert_forbidden();
    app.patch(&path)
        .with_cookies_from(&session)
        .header("sec-fetch-site", "same-origin")
        .form([("is_active", "0")])
        .await
        .assert_forbidden();
    let saved = AdminUser::find_or_fail(target.id).await?;
    assert_eq!(saved.full_name(), "Ada Lovelace");
    assert_eq!(saved.email, "ada@example.org");
    assert!(saved.is_active);
    Ok(())
}

#[laravel::test]
async fn admins_delete_one_or_many_but_cannot_include_a_hidden_user(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "admin").await?;
    let hidden = AdminUser::factory().su().create().await?;
    let single = AdminUser::factory().create().await?;
    let bulk = AdminUser::factory().create().await?;
    authenticated(app.delete(LIST), &session)
        .form([("ids[]", bulk.id), ("ids[]", hidden.id)])
        .await
        .assert_forbidden();
    AdminUser::find_or_fail(bulk.id).await?;
    authenticated(app.delete(format!("{LIST}/{}", single.id)).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    authenticated(app.delete(LIST).from(LIST), &session)
        .form([("ids[]", bulk.id)])
        .await
        .assert_redirect_to(LIST);
    assert!(
        !AdminUser::query()
            .filter(AdminUser::id.is_in([single.id, bulk.id]))
            .exists()
            .await?
    );
    Ok(())
}

#[laravel::test]
async fn bulk_delete_cannot_remove_all_active_superusers_even_in_one_selection(
    app: Application,
) -> laravel::Result<()> {
    let (actor, session) = login(&app, "su").await?;
    let other = AdminUser::factory().su().create().await?;
    authenticated(app.delete(LIST), &session)
        .form([("ids[]", actor.id), ("ids[]", other.id)])
        .await
        .assert_forbidden();
    AdminUser::find_or_fail(actor.id).await?;
    AdminUser::find_or_fail(other.id).await?;
    Ok(())
}
