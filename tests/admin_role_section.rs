//! The Roles Admin Section (#144): `su` only, in the Tool Menu after Country, with its list, inline edits and form.

use app::admin_form::AdminSection;
use app::models::{AdminUser, Domain, Role};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/roles";
const CREATE: &str = "/admin-era/create/roles";
const PASSWORD: &str = "Str0ng!Passw0rd";

#[test]
fn role_declares_its_text_and_level_constraints_in_one_spec() {
    let spec = Role::field_spec();
    assert!(spec.required_text("name").unwrap().unique.is_some());
    assert!(spec.required_text("display_name").unwrap().unique.is_none());
    assert_eq!(spec.textarea("description").unwrap().max_length, Some(255));
    assert_eq!(spec.integer("level").unwrap().min, Some(1));
}

fn edit(id: u64) -> String {
    format!("/admin-era/edit/roles/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn authenticated(request: TestRequest, login: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
}

async fn logged_in_as(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    let user = create!(AdminUser::factory().role(role) { password: PASSWORD }).await?;

    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await)
}

fn filled_in() -> Vec<(&'static str, &'static str)> {
    vec![
        ("name", "editor"),
        ("display_name", "Editor"),
        ("description", "Writes the pages"),
        ("level", "5"),
    ]
}

#[laravel::test]
async fn su_finds_roles_in_the_tool_menu_after_country(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    app.get("/admin-era")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections
                .iter()
                .any(|section| section["key"] == "roles" && section["tool"] == 5 && section["home"] == false)
        });

    Ok(())
}

#[laravel::test]
async fn other_roles_neither_see_nor_open_roles(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let role = create!(Role::factory() { name: "writer", level: 2 }).await?;

    let before = Role::query().count().await?;
    app.get("/admin-era")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.iter().all(|section| section["key"] != "roles")
        });
    for page in [LIST.to_owned(), CREATE.to_owned(), edit(role.id)] {
        app.get(&page)
            .with_cookies_from(&login)
            .await
            .assert_redirect_to("/admin-era");
    }
    authenticated(app.post(CREATE), &login)
        .form(filled_in())
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.put(edit(role.id)), &login)
        .form(filled_in())
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.patch(row(role.id)), &login)
        .form([("level", "9")])
        .await
        .assert_forbidden();
    authenticated(app.delete(row(role.id)), &login).await.assert_forbidden();
    authenticated(app.delete(LIST), &login)
        .form([("ids[]", role.id.to_string())])
        .await
        .assert_forbidden();

    let role = Role::find_or_fail(role.id).await?;
    assert_eq!(Role::query().count().await?, before);
    assert_eq!((role.name.as_str(), role.level), ("writer", Some(2)));
    Ok(())
}

#[laravel::test]
async fn the_list_is_ordered_by_id_with_its_columns_and_actions(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let su = Role::su().first_or_fail().await?;
    let admin = create!(Role::factory() { name: Role::ADMIN }).await?;
    let editor = create!(Role::factory() { name: "editor", level: 5 }).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section", json!({ "key": "roles", "label": "section.roles" }))
        .satisfies("columns", |columns: Vec<Value>| {
            let keys: Vec<_> = columns.iter().map(|column| column["key"].clone()).collect();
            keys == [
                "id",
                "name",
                "display_name",
                "description",
                "level",
                "created_at",
                "updated_at",
            ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().all(|column| column["orderable"] == true)
        })
        .satisfies("columns", |columns: Vec<Value>| {
            let editable: Vec<_> = columns
                .iter()
                .filter(|column| column["type"] == "editable")
                .map(|column| column["key"].clone())
                .collect();
            editable == ["name", "display_name", "level"]
        })
        .equals("rows.0.id", su.id)
        .equals("rows.1.id", admin.id)
        .equals("rows.2.id", editor.id)
        .equals("rows.2.cells.4.value", 5)
        .equals("actions.0.key", "create")
        .satisfies("rows.2.actions", |actions: Vec<Value>| {
            let keys: Vec<_> = actions.iter().map(|action| action["key"].clone()).collect();
            keys == ["edit", "delete"]
        });

    Ok(())
}

#[laravel::test]
async fn roles_are_deleted_one_at_a_time_and_in_bulk(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let [single, first, second, kept] = [
        Role::factory().create().await?,
        Role::factory().create().await?,
        Role::factory().create().await?,
        Role::factory().create().await?,
    ];

    authenticated(app.delete(row(single.id)), &login)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    authenticated(app.delete(LIST), &login)
        .from(LIST)
        .form([("ids[]", first.id.to_string()), ("ids[]", second.id.to_string())])
        .await
        .assert_redirect_to(LIST);

    for gone in [single.id, first.id, second.id] {
        assert!(Role::find(gone).await?.is_none());
    }
    Role::find_or_fail(kept.id).await?;
    Ok(())
}

#[laravel::test]
async fn name_display_name_and_level_are_saved_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role =
        create!(Role::factory() { name: "editor", display_name: "Editor", level: 2, description: "Pages" }).await?;

    for (change, name, display_name, level) in [
        (("name", "writer"), "writer", "Editor", 2),
        (("display_name", "Writer"), "writer", "Writer", 2),
        (("level", "7"), "writer", "Writer", 7),
    ] {
        authenticated(app.patch(row(role.id)), &login)
            .from(LIST)
            .form([change])
            .await
            .assert_redirect_to(LIST);
        let saved = Role::find_or_fail(role.id).await?;
        assert_eq!(saved.name, name);
        assert_eq!(saved.display_name.as_deref(), Some(display_name));
        assert_eq!(saved.level, Some(level));
        assert_eq!(saved.description.as_deref(), Some("Pages"));
    }
    Ok(())
}

#[laravel::test]
async fn role_names_are_limited_to_255_characters_in_the_form_and_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", display_name: "Editor", level: 3 }).await?;
    let too_long = "è".repeat(256);

    authenticated(app.patch(row(role.id)).from(LIST), &login)
        .form([("name", too_long.as_str())])
        .await
        .assert_invalid(&["name"]);
    assert_eq!(Role::find_or_fail(role.id).await?.name, "editor");

    authenticated(app.put(edit(role.id)).from(&edit(role.id)), &login)
        .form([("name", too_long.as_str()), ("display_name", "Writer"), ("level", "6")])
        .await
        .assert_invalid(&["name"]);
    let saved = Role::find_or_fail(role.id).await?;
    assert_eq!(saved.name, "editor");
    assert_eq!(saved.display_name.as_deref(), Some("Editor"));
    assert_eq!(saved.level, Some(3));

    let form_limit = "à".repeat(255);
    authenticated(app.put(edit(role.id)).from(&edit(role.id)), &login)
        .form([
            ("name", form_limit.as_str()),
            ("display_name", "Editor"),
            ("level", "3"),
        ])
        .await
        .assert_redirect_to(edit(role.id));
    assert_eq!(Role::find_or_fail(role.id).await?.name, form_limit);

    let limit = "è".repeat(255);
    authenticated(app.patch(row(role.id)).from(LIST), &login)
        .form([("name", limit.as_str())])
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Role::find_or_fail(role.id).await?.name, limit);
    Ok(())
}

#[laravel::test]
async fn display_names_are_required_and_limited_to_255_characters_in_the_form_and_list(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", display_name: "Editor", level: 3 }).await?;
    let url = edit(role.id);
    let too_long = "è".repeat(256);

    for refused in ["", too_long.as_str()] {
        authenticated(app.patch(row(role.id)).from(LIST), &login)
            .form([("display_name", refused)])
            .await
            .assert_invalid(&["display_name"]);
        let response = authenticated(app.put(&url).from(&url), &login)
            .form([("name", "writer"), ("display_name", refused), ("level", "6")])
            .await;
        response.assert_invalid(&["display_name"]);
        if refused.is_empty() {
            response.assert_invalid_messages(&[("display_name", "list.displayNameRequired")]);
        }

        let saved = Role::find_or_fail(role.id).await?;
        assert_eq!(saved.display_name.as_deref(), Some("Editor"));
        assert_eq!((saved.name.as_str(), saved.level), ("editor", Some(3)));
    }
    authenticated(app.patch(row(role.id)).from(LIST), &login)
        .form([("display_name", "")])
        .await
        .assert_invalid_messages(&[("display_name", "list.displayNameRequired")]);

    let form_limit = "à".repeat(255);
    authenticated(app.put(&url).from(&url), &login)
        .form([
            ("name", "editor"),
            ("display_name", form_limit.as_str()),
            ("level", "3"),
        ])
        .await
        .assert_redirect_to(&url);
    assert_eq!(Role::find_or_fail(role.id).await?.display_name, Some(form_limit));

    let list_limit = "è".repeat(255);
    authenticated(app.patch(row(role.id)).from(LIST), &login)
        .form([("display_name", list_limit.as_str())])
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Role::find_or_fail(role.id).await?.display_name, Some(list_limit));
    Ok(())
}

#[laravel::test]
async fn level_must_be_at_least_one_in_the_form_and_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", display_name: "Editor", level: 3 }).await?;
    let url = edit(role.id);

    for level in ["-5", "0", "1.5", "abc", "", "2147483648"] {
        authenticated(app.post(CREATE).from(CREATE), &login)
            .form([("name", "writer"), ("display_name", "Writer"), ("level", level)])
            .await
            .assert_invalid(&["level"]);
        assert!(!Role::query().filter(Role::name.eq("writer")).exists().await?);

        authenticated(app.patch(row(role.id)).from(LIST), &login)
            .form([("level", level)])
            .await
            .assert_invalid_messages(&[("level", "list.levelInvalid")]);
        assert_eq!(Role::find_or_fail(role.id).await?.level, Some(3));

        authenticated(app.put(&url).from(&url), &login)
            .form([("name", "editor"), ("display_name", "Writer"), ("level", level)])
            .await
            .assert_invalid(&["level"]);
        let saved = Role::find_or_fail(role.id).await?;
        assert_eq!(saved.level, Some(3));
        assert_eq!(saved.display_name.as_deref(), Some("Editor"));
    }

    Ok(())
}

#[laravel::test]
async fn the_form_and_list_accept_level_one(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let editor = create!(Role::factory() { name: "editor", level: 3 }).await?;
    let writer = create!(Role::factory() { name: "writer", level: 4 }).await?;

    authenticated(app.put(edit(editor.id)).from(&edit(editor.id)), &login)
        .form([("name", "editor"), ("display_name", "Editor"), ("level", "1")])
        .await
        .assert_redirect_to(edit(editor.id));
    assert_eq!(Role::find_or_fail(editor.id).await?.level, Some(1));

    authenticated(app.patch(row(writer.id)).from(LIST), &login)
        .form([("level", "1")])
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Role::find_or_fail(writer.id).await?.level, Some(1));
    Ok(())
}

#[laravel::test]
async fn the_list_refuses_a_taken_name_an_empty_one_and_a_level_that_is_not_a_number(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", level: 3 }).await?;

    authenticated(app.patch(row(role.id)), &login)
        .from(LIST)
        .form([("name", "su")])
        .await
        .assert_invalid_messages(&[("name", "list.nameTaken")]);
    assert_eq!(Role::find_or_fail(role.id).await?.name, "editor");
    authenticated(app.patch(row(role.id)), &login)
        .from(LIST)
        .form([("name", "")])
        .await
        .assert_invalid_messages(&[("name", "list.nameRequired")]);
    authenticated(app.patch(row(role.id)), &login)
        .from(LIST)
        .form([("level", "high")])
        .await
        .assert_invalid_messages(&[("level", "list.levelInvalid")]);
    authenticated(app.patch(row(role.id)), &login)
        .from(LIST)
        .form([("name", "editor")])
        .await
        .assert_redirect_to(LIST);

    let role = Role::find_or_fail(role.id).await?;
    assert_eq!((role.name.as_str(), role.level), ("editor", Some(3)));
    Ok(())
}

#[laravel::test]
async fn a_role_description_is_writable_only_on_the_form(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { description: "Pages" }).await?;
    authenticated(app.patch(row(role.id)), &login)
        .from(LIST)
        .form([("description", "Changed")])
        .await
        .assert_forbidden();
    assert_eq!(Role::find_or_fail(role.id).await?.description.as_deref(), Some("Pages"));
    Ok(())
}

#[laravel::test]
async fn other_sections_refuse_the_role_columns_from_their_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = Domain::factory().create().await?;

    authenticated(app.patch(format!("/admin-era/list/domains/{}", domain.id)), &login)
        .from("/admin-era/list/domains")
        .form([("level", "3")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn su_creates_a_role(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "roles")
        .equals("values.name", "")
        .equals("values.display_name", "")
        .equals("values.description", Value::Null)
        .equals("values.level", Value::Null)
        .equals("fields.0.row", 0)
        .equals("fields.1.row", 0)
        .equals("fields.0.span", 6)
        .equals("fields.1.span", 6)
        .equals("fields.1.label", "field.displayName")
        .equals("fields.2.kind", "textarea")
        .equals("fields.2.required", false)
        .equals("fields.3.kind", "integer")
        .equals("fields.3.min", 1)
        .equals("fields.3.required", true)
        .satisfies("fields", |fields: Vec<Value>| {
            let keys: Vec<_> = fields.iter().map(|field| field["key"].clone()).collect();
            keys == ["name", "display_name", "description", "level"]
        });

    let response = authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await;

    let role = Role::query().filter(Role::name.eq("editor")).first_or_fail().await?;
    response.assert_redirect_to(edit(role.id));
    assert_eq!(role.display_name.as_deref(), Some("Editor"));
    assert_eq!(role.description.as_deref(), Some("Writes the pages"));
    assert_eq!(role.level, Some(5));
    app.get(edit(role.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.display_name", "Editor")
        .equals("values.description", "Writes the pages")
        .equals("values.level", 5);
    Ok(())
}

#[laravel::test]
async fn su_edits_a_role_keeping_its_own_name(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", level: 5 }).await?;

    app.get(edit(role.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("values.name", "editor")
        .equals("values.level", 5);

    authenticated(app.put(edit(role.id)).from(&edit(role.id)), &login)
        .form([("name", "editor"), ("display_name", "Writer"), ("level", "6")])
        .await
        .assert_redirect_to(edit(role.id));

    let role = Role::find_or_fail(role.id).await?;
    assert_eq!(role.display_name.as_deref(), Some("Writer"));
    assert_eq!(role.level, Some(6));
    Ok(())
}

#[laravel::test]
async fn name_display_name_and_level_are_required_and_level_is_a_number(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    for missing in ["name", "display_name", "level"] {
        let form: Vec<_> = filled_in().into_iter().filter(|(field, _)| *field != missing).collect();
        let response = authenticated(app.post(CREATE).from(CREATE), &login).form(form).await;
        response.assert_redirect_back_with_errors(&[missing]);
        if missing == "name" {
            response.assert_invalid_messages(&[(missing, "list.nameRequired")]);
        }
    }
    let form: Vec<_> = filled_in()
        .into_iter()
        .map(|(field, value)| {
            if field == "level" {
                (field, "high")
            } else {
                (field, value)
            }
        })
        .collect();
    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(form)
        .await
        .assert_redirect_back_with_errors(&["level"]);

    assert_eq!(Role::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_name_used_by_another_role_is_refused_on_create_and_edit(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    create!(Role::factory() { name: "editor" }).await?;
    let other = create!(Role::factory() { name: "writer" }).await?;

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await
        .assert_redirect_back_with_errors(&["name"])
        .assert_invalid_messages(&[("name", "list.nameTaken")]);
    authenticated(app.put(edit(other.id)).from(&edit(other.id)), &login)
        .form(filled_in())
        .await
        .assert_redirect_back_with_errors(&["name"])
        .assert_invalid_messages(&[("name", "list.nameTaken")]);

    assert_eq!(Role::query().count().await?, 3);
    assert_eq!(Role::find_or_fail(other.id).await?.name, "writer");
    Ok(())
}

#[laravel::test]
async fn role_description_accepts_255_characters_and_explicit_null(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", description: "Pages", level: 2 }).await?;
    let url = edit(role.id);
    let mut input = json!({"name": "editor", "display_name": "Editor", "level": 5, "description": "è".repeat(256)});

    authenticated(app.put(&url).from(&url), &login)
        .json(input.clone())
        .await
        .assert_invalid(&["description"]);
    let saved = Role::find_or_fail(role.id).await?;
    assert_eq!(saved.description.as_deref(), Some("Pages"));
    assert_eq!(saved.level, Some(2));

    for description in [json!("è".repeat(255)), Value::Null] {
        input["description"] = description.clone();
        authenticated(app.put(&url).from(&url), &login)
            .json(input.clone())
            .await
            .assert_redirect_to(&url);
        app.get(&url)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("values.description", description)
            .equals("values.level", 5);
    }
    Ok(())
}

#[laravel::test]
async fn a_description_omitted_from_the_form_keeps_its_value_and_an_empty_one_clears_it(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = create!(Role::factory() { name: "editor", description: "Writes the pages", level: 5 }).await?;
    let url = edit(role.id);

    authenticated(app.put(&url).from(&url), &login)
        .form([("name", "editor"), ("display_name", "Writer"), ("level", "6")])
        .await
        .assert_redirect_to(&url);
    let role = Role::find_or_fail(role.id).await?;
    assert_eq!(role.level, Some(6));
    assert_eq!(role.description.as_deref(), Some("Writes the pages"));

    authenticated(app.put(&url).from(&url), &login)
        .form([
            ("name", "editor"),
            ("display_name", "Writer"),
            ("level", "6"),
            ("description", ""),
        ])
        .await
        .assert_redirect_to(&url);
    assert_eq!(Role::find_or_fail(role.id).await?.description, None);
    Ok(())
}

#[laravel::test]
async fn renaming_or_deleting_the_su_role_cannot_strip_the_last_administrator(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let role = Role::su().first_or_fail().await?;
    authenticated(app.patch(row(role.id)), &login)
        .form([("name", "former")])
        .await
        .assert_forbidden();
    authenticated(app.put(edit(role.id)), &login)
        .form([("name", "former"), ("display_name", "Admin"), ("level", "1")])
        .await
        .assert_forbidden();
    authenticated(app.delete(row(role.id)).from(LIST), &login)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "error", "label": "list.roleProtected", "params": { "record": "su" } }),
        );
    assert!(Role::find_or_fail(role.id).await?.is_su());
    Ok(())
}

#[laravel::test]
async fn bulk_delete_skips_the_su_role_and_deletes_the_others(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let su = Role::su().first_or_fail().await?;
    let other = Role::factory().create().await?;
    authenticated(app.delete(LIST).from(LIST), &login)
        .form([("ids[]", su.id), ("ids[]", other.id)])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "error", "label": "dialog.deletedPartially", "params": { "deleted": 1, "failed": 1 } }),
        );
    assert!(Role::find_or_fail(su.id).await?.is_su());
    assert!(!Role::query().filter(Role::id.eq(other.id)).exists().await?);
    Ok(())
}
