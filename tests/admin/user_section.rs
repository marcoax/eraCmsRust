use crate::common::authenticated;
use app::models::{AdminUser, AdminUserBuilder, Role};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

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

#[laravel::test]
async fn admins_see_form_actions_but_no_superusers(app: Application) -> laravel::Result<()> {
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
            items.iter().any(|s| {
                s["key"] == "adminusers"
                    && s["tool"] == 1
                    && s["createUrl"].as_str().is_some_and(|url| url.ends_with(CREATE))
            })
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
        .has_count("actions", 1)
        .equals("actions.0.mode", "modal")
        .equals("rows.0.actions.0.key", "edit")
        .equals("rows.0.actions.0.mode", "modal")
        .equals("rows.0.actions.1.key", "delete");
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
    let other = AdminUser::factory().role("user").create().await?;
    let edit = format!("/admin-era/edit/adminusers/{}", other.id);
    for url in [CREATE, &edit] {
        app.get(url).await.assert_redirect_to(LOGIN);
        app.get(url)
            .with_cookies_from(&session)
            .await
            .assert_redirect_to("/admin-era");
    }
    for request in [app.post(CREATE), app.put(&edit)] {
        authenticated(request, &session).await.assert_redirect_to("/admin-era");
    }
    assert_refused(&app, &session, &other, true).await?;
    assert_refused(&app, &session, &actor, true).await
}

#[laravel::test]
async fn the_user_menu_leads_every_role_to_their_own_profile(app: Application) -> laravel::Result<()> {
    for (role, manages_users) in [("user", false), ("admin", true), ("su", true)] {
        let (actor, session) = login(&app, role).await?;
        let profile = format!("{}/admin-era/edit/adminusers/{}", laravel::config().app.url, actor.id);
        app.get("/admin-era")
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("adminProfileUrl", &profile)
            .equals("adminProfileOpensModal", true);
        app.get(&profile)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .component("Admin/Edit")
            .equals("values.email", &actor.email)
            .satisfies("listUrl", |url: Option<String>| url.is_some() == manages_users)
            .satisfies("createUrl", |url: Option<String>| url.is_some() == manages_users)
            .satisfies("fields", |fields: Vec<Value>| {
                fields.iter().any(|field| field["key"] == "role") == manages_users
            });
    }
    Ok(())
}

#[laravel::test]
async fn a_user_saves_their_own_profile_but_never_their_roles(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let (actor, session) = login(&app, "user").await?;
    let su = Role::su().first_or_fail().await?;
    let url = format!("/admin-era/edit/adminusers/{}", actor.id);
    let new_password = "N3w!Str0ngPassw0rd";
    let mut form = user_form(su.id);
    form["password"] = json!(new_password);
    form["password_confirmation"] = json!(new_password);

    let saved_page = authenticated(app.put(&url), &session)
        .json(&form)
        .header("Accept", "text/html")
        .await;

    saved_page.assert_redirect_to(&url);
    let saved = AdminUser::query().with_roles().find_or_fail(actor.id).await?;
    assert_eq!(saved.first_name, "Ada");
    assert!(laravel::hash::check(new_password, &saved.password).await);
    assert!(saved.has_role(&["user"]) && !saved.is_su());
    app.get(&url).with_cookies_from(&saved_page).await.assert_ok();

    form.as_object_mut().unwrap().remove("role");
    form["first_name"] = json!("Grace");
    authenticated(app.put(&url), &saved_page)
        .json(&form)
        .header("Accept", "text/html")
        .await
        .assert_redirect_to(&url);
    let saved = AdminUser::query().with_roles().find_or_fail(actor.id).await?;
    assert_eq!(saved.first_name, "Grace");
    assert!(saved.has_role(&["user"]) && !saved.is_su());
    Ok(())
}

/// The answer to the modal, which asks for JSON.
async fn modal(request: TestRequest, session: &TestResponse) -> TestResponse {
    authenticated(request, session)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn the_modal_creates_and_edits_admin_users(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    for role in ["admin", "su"] {
        let (_, session) = login(&app, role).await?;
        let user_role = Role::query().filter(Role::name.eq("user")).first_or_fail().await?;
        let email = format!("{role}-new@example.com");
        let mut form = user_form(user_role.id);
        form["email"] = json!(email);

        let shown = modal(app.get(CREATE), &session).await;
        shown.assert_ok();
        let fields = shown.json()["fields"].as_array().unwrap().clone();
        assert!(fields.iter().any(|field| field["key"] == "role"));

        let refused = modal(app.post(CREATE).json(json!({"is_active": true})), &session).await;
        refused.assert_unprocessable();
        assert_eq!(refused.json()["errors"]["first_name"][0], "list.firstNameRequired");

        let saved = modal(app.post(CREATE).json(&form), &session).await;
        saved.assert_ok();
        assert_eq!(
            saved.json(),
            json!({"kind": "success", "label": "message.itemCreated", "params": {"record": email}})
        );
        let user = AdminUser::query()
            .with_roles()
            .filter(AdminUser::email.eq(&email))
            .first_or_fail()
            .await?;
        assert!(user.has_role(&["user"]));

        let url = format!("/admin-era/edit/adminusers/{}", user.id);
        let values = modal(app.get(&url), &session).await.json()["values"].clone();
        assert_eq!(values["email"], json!(email));
        assert!(values.get("password").is_none());
        form["first_name"] = json!("Grace");
        modal(app.put(&url).json(&form), &session).await.assert_ok();
        assert_eq!(AdminUser::find_or_fail(user.id).await?.first_name, "Grace");

        app.get(format!("{CREATE}?copy_from={}", user.id))
            .with_cookies_from(&session)
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn the_profile_modal_hides_and_ignores_roles_and_keeps_the_session(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let (actor, session) = login(&app, "user").await?;
    let su = Role::su().first_or_fail().await?;
    let url = format!("/admin-era/edit/adminusers/{}", actor.id);

    let shown = modal(app.get(&url), &session).await;
    shown.assert_ok();
    let form = shown.json();
    assert_eq!(form["values"]["email"], json!(actor.email));
    assert!(form["values"].get("role").is_none());
    assert!(
        form["fields"]
            .as_array()
            .unwrap()
            .iter()
            .all(|field| field["key"] != "role")
    );

    let new_password = "N3w!Str0ngPassw0rd";
    let mut changes = user_form(su.id);
    changes["password"] = json!(new_password);
    changes["password_confirmation"] = json!(new_password);
    let saved = modal(app.put(&url).json(&changes), &session).await;
    saved.assert_ok();
    assert_eq!(saved.json()["label"], "message.dataUpdated");

    let stored = AdminUser::query().with_roles().find_or_fail(actor.id).await?;
    assert_eq!(stored.first_name, "Ada");
    assert!(laravel::hash::check(new_password, &stored.password).await);
    assert!(stored.has_role(&["user"]) && !stored.is_su());
    app.get("/admin-era").with_cookies_from(&saved).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_modal_refuses_what_the_pages_refuse(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let user_role = Role::query().filter(Role::name.eq("user")).first_or_fail().await?;
    let other = AdminUser::factory().role("user").create().await?;
    let (last_su, su_session) = login(&app, "su").await?;
    let edit = |id: u64| format!("/admin-era/edit/adminusers/{id}");

    let (_, session) = login(&app, "user").await?;
    for request in [
        app.get(CREATE),
        app.get(edit(other.id)),
        app.post(CREATE).json(user_form(user_role.id)),
        app.put(edit(other.id)).json(user_form(user_role.id)),
    ] {
        let refused = modal(request, &session).await;
        refused.assert_redirect_to("/admin-era");
        assert!(!refused.text().contains(&other.email));
    }

    let (_, session) = login(&app, "admin").await?;
    modal(app.get(edit(last_su.id)), &session).await.assert_forbidden();
    modal(app.put(edit(last_su.id)).json(user_form(user_role.id)), &session)
        .await
        .assert_forbidden();
    modal(app.put(edit(last_su.id)).json(user_form(user_role.id)), &su_session)
        .await
        .assert_forbidden();

    assert_eq!(AdminUser::find_or_fail(other.id).await?.email, other.email);
    let stored = AdminUser::query().with_roles().find_or_fail(last_su.id).await?;
    assert!(stored.is_su() && stored.email == last_su.email);
    Ok(())
}

/// `forbidden`: the Admin User may not touch the target at all, so a selection that holds it is refused as a whole.
async fn assert_refused(
    app: &Application,
    session: &TestResponse,
    target: &AdminUser,
    forbidden: bool,
) -> laravel::Result<()> {
    let path = format!("{LIST}/{}", target.id);
    authenticated(app.patch(&path), session)
        .form([("is_active", "0")])
        .await
        .assert_forbidden();
    authenticated(app.delete(&path), session).await.assert_forbidden();
    let bulk = authenticated(app.delete(LIST).from(LIST), session).form([("ids[]", target.id.to_string())]);
    if forbidden {
        bulk.await.assert_forbidden();
    } else {
        bulk.await.assert_redirect_to(LIST);
    }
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
    assert_refused(&app, &session, &target, true).await
}

#[laravel::test]
async fn admins_cannot_reactivate_an_inactive_admin_who_also_has_su(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "admin").await?;
    let target = AdminUser::factory().role("admin").su().inactive().create().await?;
    authenticated(app.patch(format!("{LIST}/{}", target.id)), &session)
        .form([("is_active", "1")])
        .await
        .assert_forbidden();

    let saved = AdminUser::query().with_roles().find_or_fail(target.id).await?;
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
    assert_refused(&app, &session, &actor, false).await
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
async fn bulk_delete_of_every_active_superuser_leaves_one(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "su").await?;
    let other = AdminUser::factory().su().create().await?;
    authenticated(app.delete(LIST).from(LIST), &session)
        .form([("ids[]", actor.id), ("ids[]", other.id)])
        .await
        .assert_redirect_to(LIST);
    let left = AdminUser::query()
        .filter(AdminUser::id.is_in([actor.id, other.id]))
        .get()
        .await?;
    assert_eq!(left.len(), 1);
    Ok(())
}

/// The trigger takes `su` away between the two deletions, as another superuser could.
#[laravel::test]
async fn a_bulk_delete_stops_once_the_admin_user_may_no_longer_delete(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "su").await?;
    let (first, second) = (
        AdminUser::factory().create().await?,
        AdminUser::factory().create().await?,
    );
    for statement in [
        format!(
            "CREATE FUNCTION demote() RETURNS trigger LANGUAGE plpgsql AS \
             'BEGIN DELETE FROM admin_user_role WHERE admin_user_id = {}; RETURN NULL; END'",
            actor.id
        ),
        "CREATE TRIGGER demote AFTER DELETE ON admin_users EXECUTE FUNCTION demote()".to_owned(),
    ] {
        laravel::db::default_connection()?
            .query(laravel::db::AssertSqlSafe(statement))
            .statement()
            .await?;
    }

    authenticated(app.delete(LIST).from(LIST), &session)
        .form([("ids[]", first.id), ("ids[]", second.id)])
        .await
        .assert_forbidden();

    let left = AdminUser::query()
        .filter(AdminUser::id.is_in([first.id, second.id]))
        .count()
        .await?;
    assert_eq!(left, 1);
    Ok(())
}

#[laravel::test]
async fn a_bulk_delete_with_the_own_record_deletes_the_others_too(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "su").await?;
    AdminUser::factory().su().create().await?;
    let other = AdminUser::factory().create().await?;
    authenticated(app.delete(LIST).from(LIST), &session)
        .form([("ids[]", actor.id), ("ids[]", other.id)])
        .await
        .assert_redirect_to(LIST);
    assert!(
        !AdminUser::query()
            .filter(AdminUser::id.is_in([actor.id, other.id]))
            .exists()
            .await?
    );
    Ok(())
}

const CREATE: &str = "/admin-era/create/adminusers";

fn user_form(role: u64) -> Value {
    json!({"first_name":"Ada","last_name":"Byron","email":"ADA@example.com","locale":"it","role":[role,role],"is_active":true,"password":PASSWORD,"password_confirmation":PASSWORD})
}

fn admin_locale_options() -> Vec<Value> {
    let languages: Vec<Value> = serde_json::from_str(include_str!("../../resources/languages.json")).unwrap();
    let catalogs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js/i18n");
    let locale_options: Vec<_> = languages
        .iter()
        .filter_map(|language| {
            let code = language["code"].as_str().unwrap();
            if code.len() != 2 || !catalogs.join(code).join("admin.json").is_file() {
                return None;
            }
            let label = AdminUser::locale_name(code).expect("a listed language with an admin catalog");
            Some(json!({"value": code, "label": label}))
        })
        .collect();
    assert!(locale_options.contains(&json!({"value": "en", "label": "English"})));
    assert!(locale_options.contains(&json!({"value": "it", "label": "Italiano"})));
    locale_options
}

#[laravel::test]
async fn admins_create_reopen_and_edit_users_with_roles(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "admin").await?;
    create!(Role::factory() { name: Role::SU }).await?;
    let admin = Role::query().filter(Role::name.eq(Role::ADMIN)).first_or_fail().await?;
    let editor = create!(Role::factory(){name:"editor", display_name:Some("Editor")}).await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .satisfies("fields", |fields: Vec<Value>| {
            fields
                .iter()
                .map(|field| {
                    let text = |key: &str| field[key].as_str().unwrap_or_default().to_owned();
                    (text("key"), text("kind"), text("label"), field["row"].as_u64())
                })
                .eq([
                    ("first_name", "input", "column.firstName", Some(0)),
                    ("last_name", "input", "column.lastName", Some(0)),
                    ("role", "multipleSelect", "field.role", None),
                    ("email", "email", "column.email", None),
                    ("locale", "textSelect", "form.locale", None),
                    ("password", "password", "field.password", None),
                    ("password_confirmation", "password", "field.passwordConfirmation", None),
                    ("is_active", "checkbox", "field.isActive", None),
                ]
                .map(|(key, kind, label, row)| (key.into(), kind.into(), label.into(), row)))
        })
        .has_count("fields.2.options", 2)
        .equals("fields.2.options.1.label", "Editor")
        .equals("fields.4.options", json!(admin_locale_options()))
        .equals("fields.5.required", true)
        .equals("fields.5.minLength", 10);
    let mut form = user_form(editor.id);
    let response = authenticated(app.post(CREATE), &session)
        .json(&form)
        .header("Accept", "text/html")
        .await;
    response.assert_redirect();
    let user = AdminUser::query()
        .filter(AdminUser::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;
    let url = format!("/admin-era/edit/adminusers/{}", user.id);
    response.assert_redirect_to(&url);
    assert!(laravel::hash::check(PASSWORD, &user.password).await);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.role", json!([editor.id]))
        .equals("values.locale", "it")
        .equals("fields.0.key", "first_name")
        .equals("fields.5.key", "password")
        .equals("fields.5.required", false)
        .satisfies("values", |v: Value| {
            v.get("id").is_none() && v.get("password").is_none() && v.get("password_confirmation").is_none()
        });
    form["role"] = json!([admin.id, editor.id]);
    form["locale"] = json!("en");
    form["password"] = json!("");
    form["password_confirmation"] = json!("");
    authenticated(app.put(&url), &session)
        .json(&form)
        .header("Accept", "text/html")
        .await
        .assert_redirect_to(&url);
    let saved = AdminUser::query().with_roles().find_or_fail(user.id).await?;
    assert_eq!(saved.locale, "en");
    assert!(saved.has_role(&["admin"]) && saved.has_role(&["editor"]));
    assert_eq!(saved.password.as_ref(), user.password.as_ref());
    Ok(())
}

#[laravel::test]
async fn forged_user_changes_leave_the_user_and_roles_untouched(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let (actor, session) = login(&app, "admin").await?;
    let su = Role::su().first_or_fail().await?;
    let target = AdminUser::factory().role("editor").create().await?;
    let admin = actor.roles().query().first_or_fail().await?;
    let url = format!("/admin-era/edit/adminusers/{}", target.id);
    for (field, bad) in [
        ("first_name", json!("")),
        ("last_name", json!("")),
        ("email", json!("invalid")),
        ("role", json!([])),
        ("role", json!([admin.id, su.id])),
        ("role", json!([999999])),
        ("locale", json!("xx")),
        ("locale", json!("it-CH")),
        ("locale", json!("ace")),
        ("password", json!("wrong")),
        ("email", json!(actor.email.to_uppercase())),
    ] {
        let mut form = user_form(admin.id);
        form[field] = bad;
        authenticated(app.put(&url), &session)
            .json(form)
            .await
            .assert_invalid(&[field]);
    }
    let saved = AdminUser::query().with_roles().find_or_fail(target.id).await?;
    assert_eq!(saved.email, target.email);
    assert_eq!(saved.password.as_ref(), target.password.as_ref());
    assert!(saved.has_role(&["editor"]) && !saved.has_role(&["admin", "su"]));
    let hidden = AdminUser::factory().su().create().await?;
    let url = format!("/admin-era/edit/adminusers/{}", hidden.id);
    app.get(&url).with_cookies_from(&session).await.assert_forbidden();
    authenticated(app.put(&url), &session)
        .json(user_form(admin.id))
        .await
        .assert_forbidden();
    let saved = AdminUser::query().with_roles().find_or_fail(hidden.id).await?;
    assert!(saved.is_su());
    assert_eq!(saved.email, hidden.email);
    Ok(())
}

#[laravel::test]
async fn who_assigns_roles_cannot_leave_them_out(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let (_, session) = login(&app, "admin").await?;
    let target = AdminUser::factory().role("user").create().await?;
    let mut form = user_form(0);
    form.as_object_mut().unwrap().remove("role");

    authenticated(app.put(format!("/admin-era/edit/adminusers/{}", target.id)), &session)
        .json(form)
        .await
        .assert_invalid(&["role"]);

    let saved = AdminUser::query().with_roles().find_or_fail(target.id).await?;
    assert_eq!(saved.email, target.email);
    assert!(saved.has_role(&["user"]));
    Ok(())
}

#[laravel::test]
async fn the_last_active_su_cannot_be_demoted_or_disabled_by_form(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let (actor, session) = login(&app, "su").await?;
    let admin = Role::query().filter(Role::name.eq("admin")).first_or_fail().await?;
    let su = Role::su().first_or_fail().await?;
    let url = format!("/admin-era/edit/adminusers/{}", actor.id);
    for (role, active) in [(admin.id, true), (su.id, false)] {
        let mut form = user_form(role);
        form["is_active"] = json!(active);
        authenticated(app.put(&url), &session)
            .json(form)
            .await
            .assert_forbidden();
    }
    let saved = AdminUser::query().with_roles().find_or_fail(actor.id).await?;
    assert!(saved.is_su() && saved.is_active);
    assert_eq!(saved.email, actor.email);
    Ok(())
}

#[laravel::test]
async fn password_and_role_rules_apply_before_creating_a_user(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let (actor, session) = login(&app, "admin").await?;
    let admin = actor.roles().query().first_or_fail().await?;
    let su = Role::su().first_or_fail().await?;
    for (password, confirmation) in [("", ""), ("weak", "weak"), (PASSWORD, "different")] {
        let mut form = user_form(admin.id);
        form["password"] = json!(password);
        form["password_confirmation"] = json!(confirmation);
        authenticated(app.post(CREATE), &session)
            .json(form)
            .await
            .assert_invalid(&["password"]);
    }
    let mut form = user_form(su.id);
    authenticated(app.post(CREATE), &session)
        .json(&form)
        .await
        .assert_invalid(&["role"]);
    form["role"] = json!([admin.id]);
    form.as_object_mut().unwrap().remove("password");
    authenticated(app.post(CREATE), &session)
        .json(form)
        .await
        .assert_invalid(&["password"]);
    assert_eq!(AdminUser::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_refused_save_reports_every_invalid_field_at_once(app: Application) -> laravel::Result<()> {
    let (actor, session) = login(&app, "admin").await?;
    let fields = ["first_name", "last_name", "role", "email", "locale", "password"];
    let empty = json!({"first_name":"","last_name":"","role":[],"email":"","locale":"","password":"",
        "password_confirmation":"","is_active":true});
    let wrong = json!({"first_name":"","last_name":"","role":[999999],"email":actor.email.to_uppercase(),
        "locale":"xx","password":"weak","password_confirmation":"weak","is_active":true});
    for form in [empty, wrong] {
        authenticated(app.post(CREATE), &session)
            .json(form)
            .await
            .assert_invalid(&fields)
            .assert_invalid_messages(&[
                ("first_name", "list.firstNameRequired"),
                ("last_name", "list.lastNameRequired"),
            ]);
    }
    assert_eq!(AdminUser::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_superuser_can_assign_su_and_change_a_password(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "su").await?;
    let target = AdminUser::factory().role("admin").create().await?;
    let su = Role::su().first_or_fail().await?;
    let url = format!("/admin-era/edit/adminusers/{}", target.id);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("fields.2.options", move |options: Vec<Value>| {
            options.iter().any(|o| o["value"] == su.id)
        });
    authenticated(app.put(&url), &session)
        .json(user_form(su.id))
        .header("Accept", "text/html")
        .await
        .assert_redirect_to(&url);
    let saved = AdminUser::query().with_roles().find_or_fail(target.id).await?;
    assert!(saved.is_su() && !saved.has_role(&["admin"]));
    assert!(laravel::hash::check(PASSWORD, &saved.password).await);
    Ok(())
}

#[laravel::test]
async fn a_failed_role_sync_rolls_back_the_user_and_previous_memberships(app: Application) -> laravel::Result<()> {
    let (_, session) = login(&app, "su").await?;
    let target = AdminUser::factory().role("admin").create().await?;
    let editor = create!(Role::factory(){name:"editor"}).await?;
    laravel::db::query!("ALTER TABLE admin_user_role ADD CONSTRAINT existing_roles_only CHECK (false) NOT VALID")
        .statement()
        .await?;
    let url = format!("/admin-era/edit/adminusers/{}", target.id);
    for request in [app.post(CREATE), app.put(&url)] {
        authenticated(request, &session)
            .json(user_form(editor.id))
            .await
            .assert_status(500);
    }
    assert_eq!(AdminUser::query().count().await?, 2);
    let saved = AdminUser::query().with_roles().find_or_fail(target.id).await?;
    assert_eq!(saved.email, target.email);
    assert_eq!(saved.password.as_ref(), target.password.as_ref());
    assert!(saved.has_role(&["admin"]) && !saved.has_role(&["editor"]));
    Ok(())
}

/// The page every Admin User gets for the edit form of `url`, as the JSON the browser receives.
async fn edit_page(app: &Application, session: &TestResponse, url: &str) -> String {
    let page = app.get(url).with_cookies_from(session).await;
    page.assert_ok();
    page.text()
}

#[laravel::test]
async fn roles_are_shown_with_their_options_and_values_only_to_who_may_assign_them(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let secret = create!(Role::factory() { name: "secret-role", display_name: Some("Secret Role Name") }).await?;
    let su = Role::su().first_or_fail().await?;

    let (admin, admin_session) = login(&app, "admin").await?;
    let (member, member_session) = login(&app, "user").await?;
    member.roles().attach(secret.id).await?;
    let member_url = format!("/admin-era/edit/adminusers/{}", member.id);
    let admin_edit = format!("/admin-era/edit/adminusers/{}", admin.id);

    for url in [CREATE, admin_edit.as_str()] {
        let page = app.get(url).with_cookies_from(&admin_session).await;
        page.assert_inertia().satisfies("fields", |fields: Vec<Value>| {
            fields.iter().find(|field| field["key"] == "role").is_some_and(|role| {
                let labels = role["options"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|option| option["label"].clone());
                labels.clone().any(|label| label == "Secret Role Name")
                    && !role["options"].to_string().contains(&format!("\"value\":{}", su.id))
            })
        });
    }
    app.get(&member_url)
        .with_cookies_from(&admin_session)
        .await
        .assert_inertia()
        .satisfies("values.role", |ids: Vec<u64>| {
            ids.contains(&secret.id) && ids.len() == 2
        });

    // Not even the profile of who holds the role: no control, no options, no stored value, and no `role` key at all.
    let profile = format!("/admin-era/edit/adminusers/{}", member.id);
    let page = edit_page(&app, &member_session, &profile).await;
    assert!(
        !page.contains("Secret Role Name") && !page.contains("multipleSelect"),
        "{page}"
    );
    app.get(&profile)
        .with_cookies_from(&member_session)
        .await
        .assert_inertia()
        .satisfies("values", |values: Value| values.get("role").is_none())
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().all(|field| field["key"] != "role")
        });

    // A refused save leaves the page as hidden as before, and the roles unchanged.
    let mut form = user_form(su.id);
    form["first_name"] = json!("");
    let refused = authenticated(app.put(&profile), &member_session).json(&form).await;
    refused.assert_invalid(&["first_name"]);
    let reopened = app.get(&profile).with_cookies_from(&refused).await;
    reopened
        .assert_inertia()
        .satisfies("values", |values: Value| values.get("role").is_none())
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().all(|field| field["key"] != "role")
        });
    assert!(!reopened.text().contains("Secret Role Name"));
    let stored = AdminUser::query().with_roles().find_or_fail(member.id).await?;
    assert!(stored.has_role(&["user", "secret-role"]) && !stored.is_su());
    Ok(())
}

#[laravel::test]
async fn the_admin_user_form_draws_the_field_spec_and_keeps_its_rules(app: Application) -> laravel::Result<()> {
    let (admin, session) = login(&app, "admin").await?;
    let (member, member_session) = login(&app, "user").await?;
    let roles = Role::query().order_by(Role::name.asc()).get().await?;
    let options: Vec<Value> = roles
        .iter()
        .map(|role| json!({"value": role.id, "label": role.name}))
        .collect();
    let locale_options = admin_locale_options();
    let field = |key: &str, kind: &str, label: &str, required: bool| {
        json!({
            "key": key, "kind": kind, "label": label, "required": required, "perLocale": false,
            "width": null, "modalWidth": null, "tab": "content",
        })
    };
    let with = |mut field: Value, extra: Value| {
        field
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        field
    };
    let name = |key, label| with(field(key, "input", label, true), json!({"row": 0, "span": 6}));
    let fields = |is_new: bool| {
        vec![
            name("first_name", "column.firstName"),
            name("last_name", "column.lastName"),
            with(
                field("role", "multipleSelect", "field.role", true),
                json!({"options": options}),
            ),
            field("email", "email", "column.email", true),
            with(
                field("locale", "textSelect", "form.locale", true),
                json!({"options": locale_options}),
            ),
            with(
                field("password", "password", "field.password", is_new),
                json!({"minLength": 10}),
            ),
            with(
                field(
                    "password_confirmation",
                    "password",
                    "field.passwordConfirmation",
                    is_new,
                ),
                json!({"minLength": null}),
            ),
            field("is_active", "checkbox", "field.isActive", false),
        ]
    };
    let edit = format!("/admin-era/edit/adminusers/{}", admin.id);
    let profile = format!("/admin-era/edit/adminusers/{}", member.id);
    let mut own_fields = fields(false);
    own_fields.remove(2);
    for (url, session, expected) in [
        (CREATE, &session, fields(true)),
        (&edit, &session, fields(false)),
        (&profile, &member_session, own_fields),
    ] {
        app.get(url)
            .with_cookies_from(session)
            .await
            .assert_inertia()
            .equals("fields", json!(expected));
    }
    app.get(CREATE).with_cookies_from(&session).await.assert_inertia().equals(
        "values",
        json!({"first_name": null, "last_name": null, "role": [], "email": null, "locale": null, "is_active": false}),
    );

    let long = "a".repeat(256);
    let long_email = format!("{long}@example.org");
    let too_long = |field: &str| format!("The {field} field must not be greater than 255 characters.");
    let refused = [
        ("first_name", json!(""), "list.firstNameRequired".to_owned()),
        ("first_name", json!(long), too_long("first name")),
        ("last_name", json!(" "), "list.lastNameRequired".to_owned()),
        ("last_name", json!(long), too_long("last name")),
        ("role", json!([]), "form.invalidRoles".to_owned()),
        ("role", json!([999999]), "form.invalidRoles".to_owned()),
        ("email", json!(""), "list.emailInvalid".to_owned()),
        ("email", json!("invalid"), "list.emailInvalid".to_owned()),
        ("email", json!(long_email), "list.emailInvalid".to_owned()),
        ("email", json!(admin.email.to_uppercase()), "list.emailTaken".to_owned()),
        ("locale", json!(""), "form.invalidLocale".to_owned()),
        ("locale", json!("xx"), "form.invalidLocale".to_owned()),
    ];
    for (field, value, message) in refused {
        for request in [app.post(CREATE), app.put(&profile)] {
            let mut form = user_form(roles[0].id);
            form[field] = value.clone();
            authenticated(request, &session)
                .json(form)
                .await
                .assert_invalid_messages(&[(field, message.as_str())]);
        }
    }
    let mut form = user_form(roles[0].id);
    form["password"] = json!("");
    form["password_confirmation"] = json!("");
    authenticated(app.post(CREATE), &session)
        .json(form)
        .await
        .assert_invalid_messages(&[("password", "form.passwordRequired")]);
    for (value, message) in [
        ("invalid", "list.emailInvalid"),
        (long_email.as_str(), "list.emailInvalid"),
    ] {
        authenticated(app.patch(format!("{LIST}/{}", member.id)).from(LIST), &session)
            .form([("email", value)])
            .await
            .assert_invalid_messages(&[("email", message)]);
    }
    assert_eq!(AdminUser::query().count().await?, 2);
    assert_eq!(AdminUser::find_or_fail(member.id).await?.email, member.email);
    Ok(())
}
