use crate::common::{authenticated, login as logged_in_as};
use app::admin_form::{AdminSection, FieldKind};
use app::models::Setting;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/settings";
const CREATE: &str = "/admin-era/create/settings";

#[test]
fn setting_declares_each_field_once_in_one_spec() {
    let spec = Setting::field_spec();
    assert_eq!(spec.required_text("domain").unwrap().max_length, Some(255));
    assert!(spec.required_text("domain").unwrap().unique.is_none());
    assert!(spec.required_text("key").unwrap().unique.is_some());
    assert_eq!(spec.text("value").unwrap().max_length, Some(255));
    assert_eq!(spec.textarea("description").unwrap().max_length, Some(255));

    let fields = spec.form_fields();
    let shown: Vec<_> = fields
        .iter()
        .map(|field| {
            (
                field.key,
                field.label.as_ref(),
                field.required,
                matches!(field.kind, FieldKind::Textarea),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("domain", "field.domain", true, false),
            ("key", "field.key", true, false),
            ("value", "field.value", false, false),
            ("description", "field.description", false, true),
        ]
    );
}

fn edit(id: u64) -> String {
    format!("/admin-era/edit/settings/{id}")
}

fn filled_in() -> Vec<(&'static str, &'static str)> {
    vec![
        ("domain", "mail"),
        ("key", "mail_from"),
        ("value", "info@example.com"),
        ("description", "Sender of the website mails"),
    ]
}

#[laravel::test]
async fn admin_finds_setting_in_the_tool_menu_before_domain(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;

    app.get("/admin-era")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections
                .iter()
                .any(|section| section["key"] == "settings" && section["tool"] == 2 && section["home"] == false)
        });

    Ok(())
}

#[laravel::test]
async fn other_roles_neither_see_nor_open_settings(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "editor").await?;
    let setting = Setting::factory().create().await?;

    app.get("/admin-era")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.iter().all(|section| section["key"] != "settings")
        });
    for page in [LIST.to_owned(), CREATE.to_owned(), edit(setting.id)] {
        app.get(&page)
            .with_cookies_from(&login)
            .await
            .assert_redirect_to("/admin-era");
    }
    let row = format!("{LIST}/{}", setting.id);
    authenticated(app.post(CREATE), &login)
        .form(filled_in())
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.put(edit(setting.id)), &login)
        .form(filled_in())
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.patch(&row), &login)
        .form([("value", "changed")])
        .await
        .assert_forbidden();
    authenticated(app.delete(&row), &login).await.assert_forbidden();
    authenticated(app.delete(LIST), &login)
        .form([("ids[]", setting.id.to_string())])
        .await
        .assert_forbidden();

    assert_eq!(Setting::query().count().await?, 1);
    assert_eq!(Setting::find_or_fail(setting.id).await?.value, setting.value);
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login(app: Application) -> laravel::Result<()> {
    let setting = Setting::factory().create().await?;

    let row = format!("{LIST}/{}", setting.id);
    app.get(LIST).await.assert_redirect_to(LOGIN);
    app.get(CREATE).await.assert_redirect_to(LOGIN);
    app.get(edit(setting.id)).await.assert_redirect_to(LOGIN);
    app.post(CREATE).form(filled_in()).await.assert_redirect_to(LOGIN);
    app.put(edit(setting.id))
        .form(filled_in())
        .await
        .assert_redirect_to(LOGIN);
    app.patch(&row)
        .form([("value", "changed")])
        .await
        .assert_redirect_to(LOGIN);
    app.delete(&row).await.assert_redirect_to(LOGIN);
    app.delete(LIST)
        .form([("ids[]", setting.id.to_string())])
        .await
        .assert_redirect_to(LOGIN);

    assert_eq!(Setting::query().count().await?, 1);
    assert_eq!(Setting::find_or_fail(setting.id).await?.value, setting.value);
    Ok(())
}

#[laravel::test]
async fn the_list_is_ordered_by_key_with_its_columns_and_actions(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let zeta = create!(Setting::factory() { key: "zeta" }).await?;
    let alpha = create!(Setting::factory() { key: "alpha" }).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section", json!({ "key": "settings", "label": "section.settings" }))
        .equals("columns.2.mobile", "title")
        .equals("columns.3.mobile", "control")
        .satisfies("columns", |columns: Vec<Value>| {
            let keys: Vec<_> = columns.iter().map(|column| column["key"].clone()).collect();
            keys == [
                "id",
                "domain",
                "key",
                "value",
                "description",
                "created_at",
                "updated_at",
            ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            let editable: Vec<_> = columns
                .iter()
                .filter(|column| column["type"] == "editable")
                .map(|column| column["key"].clone())
                .collect();
            editable == ["domain", "value", "description"]
        })
        .equals("rows.0.id", alpha.id)
        .equals("rows.0.cells.2.value", "alpha")
        .equals("rows.0.cells.1.edit.field", "domain")
        .equals("rows.1.id", zeta.id)
        .equals(
            "rows.1.actions.0.url",
            format!("{}{}", laravel::config().app.url, edit(zeta.id)),
        );

    Ok(())
}

#[laravel::test]
async fn the_domain_filter_offers_the_distinct_domains_and_matches_strictly(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let mail = create!(Setting::factory() { domain: "mail" }).await?;
    create!(Setting::factory() { domain: "mail" }).await?;
    create!(Setting::factory() { domain: "mailer" }).await?;
    create!(Setting::factory() { domain: "title" }).await?;

    app.get(format!("{LIST}?domain=mail"))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("search.fields.0.type", "relation")
        .equals(
            "search.fields.0.options",
            json!([
                { "value": "mail", "label": "mail" },
                { "value": "mailer", "label": "mailer" },
                { "value": "title", "label": "title" }
            ]),
        )
        .has_count("rows", 2)
        .satisfies("rows", |rows: Vec<Value>| rows.iter().any(|row| row["id"] == mail.id));

    Ok(())
}

#[laravel::test]
async fn settings_are_deleted_one_at_a_time_and_in_bulk(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let [single, first, second, kept] = [
        Setting::factory().create().await?,
        Setting::factory().create().await?,
        Setting::factory().create().await?,
        Setting::factory().create().await?,
    ];

    authenticated(app.delete(format!("{LIST}/{}", single.id)), &login)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    authenticated(app.delete(LIST), &login)
        .from(LIST)
        .form([("ids[]", first.id.to_string()), ("ids[]", second.id.to_string())])
        .await
        .assert_redirect_to(LIST);

    for gone in [single.id, first.id, second.id] {
        assert!(Setting::find(gone).await?.is_none());
    }
    Setting::find_or_fail(kept.id).await?;
    Ok(())
}

#[laravel::test]
async fn admin_creates_a_setting(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "settings")
        .equals("values.domain", "")
        .equals("values.value", Value::Null)
        .equals("values.description", Value::Null)
        .satisfies("fields", |fields: Vec<Value>| {
            fields
                .iter()
                .any(|field| field["key"] == "value" && field["required"] == false)
        })
        .equals("listUrl", format!("{}{LIST}", laravel::config().app.url));

    let response = authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await;

    let setting = Setting::query().first_or_fail().await?;
    response.assert_redirect_to(edit(setting.id));
    assert_eq!((setting.domain.as_str(), setting.key.as_str()), ("mail", "mail_from"));
    assert_eq!(setting.value.as_deref(), Some("info@example.com"));
    assert_eq!(setting.description.as_deref(), Some("Sender of the website mails"));

    Ok(())
}

#[laravel::test]
async fn admin_edits_a_setting_keeping_its_own_key(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting = create!(Setting::factory() { domain: "mail", key: "mail_from" }).await?;

    app.get(edit(setting.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("values.key", "mail_from");

    authenticated(app.put(edit(setting.id)).from(&edit(setting.id)), &login)
        .form([
            ("domain", "site"),
            ("key", "mail_from"),
            ("value", "new@example.com"),
            ("description", ""),
        ])
        .await
        .assert_redirect_to(edit(setting.id));

    let setting = Setting::find_or_fail(setting.id).await?;
    assert_eq!((setting.domain.as_str(), setting.key.as_str()), ("site", "mail_from"));
    assert_eq!(setting.value.as_deref(), Some("new@example.com"));
    assert_eq!(setting.description, None);

    Ok(())
}

#[laravel::test]
async fn a_value_longer_than_255_characters_is_refused_from_the_form(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting =
        create!(Setting::factory() { domain: "mail", key: "mail_from", value: "old", description: "Sender" }).await?;
    let url = edit(setting.id);
    let long_value = "a".repeat(256);

    authenticated(app.put(&url).from(&url), &login)
        .form([
            ("domain", "mail"),
            ("key", "mail_from"),
            ("value", long_value.as_str()),
            ("description", "Changed"),
        ])
        .await
        .assert_invalid(&["value"]);

    let saved = Setting::find_or_fail(setting.id).await?;
    assert_eq!(saved.value.as_deref(), Some("old"));
    assert_eq!(saved.description.as_deref(), Some("Sender"));

    Ok(())
}

#[laravel::test]
async fn clearing_both_optional_fields_in_the_form_survives_reopening(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting =
        create!(Setting::factory() { domain: "mail", key: "mail_from", value: "old", description: "Sender" }).await?;
    let url = edit(setting.id);

    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.value", "old")
        .equals("values.description", "Sender");

    authenticated(app.put(&url).from(&url), &login)
        .form([
            ("domain", "mail"),
            ("key", "mail_from"),
            ("value", ""),
            ("description", ""),
        ])
        .await
        .assert_redirect_to(&url);

    let saved = Setting::find_or_fail(setting.id).await?;
    assert_eq!((saved.value, saved.description), (None, None));
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.key", "mail_from")
        .equals("values.value", Value::Null)
        .equals("values.description", Value::Null);
    Ok(())
}

#[laravel::test]
async fn domain_and_key_are_required(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    for missing in ["domain", "key"] {
        let form: Vec<_> = filled_in().into_iter().filter(|(field, _)| *field != missing).collect();
        let response = authenticated(app.post(CREATE).from(CREATE), &login).form(form).await;
        response.assert_redirect_back_with_errors(&[missing]);
        let message = if missing == "domain" {
            "list.domainRequired"
        } else {
            "list.keyRequired"
        };
        response.assert_invalid_messages(&[(missing, message)]);
    }

    assert_eq!(Setting::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_blank_or_taken_key_reports_its_own_message(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    create!(Setting::factory() { key: "mail_from" }).await?;

    let blank: Vec<_> = filled_in()
        .into_iter()
        .map(|(f, v)| (f, if f == "key" { "" } else { v }))
        .collect();
    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(blank)
        .await
        .assert_invalid_messages(&[("key", "list.keyRequired")]);
    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await
        .assert_invalid_messages(&[("key", "list.keyTaken")]);

    assert_eq!(Setting::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_key_longer_than_255_characters_is_refused_from_the_form(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let too_long = "k".repeat(256);

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form([("domain", "mail"), ("key", too_long.as_str())])
        .await
        .assert_redirect_back_with_errors(&["key"]);

    assert_eq!(Setting::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_setting_can_be_saved_without_a_value(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let response = authenticated(app.post(CREATE).from(CREATE), &login)
        .form([("domain", "captcha"), ("key", "site_key"), ("value", "")])
        .await;

    let setting = Setting::query().first_or_fail().await?;
    response.assert_redirect_to(edit(setting.id));
    assert!(setting.value.is_none());
    Ok(())
}

#[laravel::test]
async fn a_key_used_by_another_setting_is_refused_on_edit(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    create!(Setting::factory() { key: "mail_from" }).await?;
    let other = create!(Setting::factory() { key: "mail_to" }).await?;

    authenticated(app.put(edit(other.id)).from(&edit(other.id)), &login)
        .form(filled_in())
        .await
        .assert_redirect_back_with_errors(&["key"]);

    assert_eq!(Setting::query().count().await?, 2);
    assert_eq!(Setting::find_or_fail(other.id).await?.key, "mail_to");
    Ok(())
}

#[laravel::test]
async fn domain_value_and_description_are_saved_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting = create!(Setting::factory() { domain: "mail", value: "old", description: "Old" }).await?;
    let row = format!("{LIST}/{}", setting.id);

    for (field, domain, value, description) in [
        (("domain", "site"), "site", "old", "Old"),
        (("value", "new"), "site", "new", "Old"),
        (("description", "New"), "site", "new", "New"),
    ] {
        authenticated(app.patch(&row), &login)
            .from(LIST)
            .json(json!({"field": field.0, "value": field.1}))
            .await
            .assert_redirect_to(LIST);
        let saved = Setting::find_or_fail(setting.id).await?;
        assert_eq!(saved.key, setting.key);
        assert_eq!(saved.domain, domain);
        assert_eq!(saved.value.as_deref(), Some(value));
        assert_eq!(saved.description.as_deref(), Some(description));
    }

    Ok(())
}

#[laravel::test]
async fn value_and_description_may_be_emptied_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() { value: "old", description: "Old" }).await?;
    let row = format!("{LIST}/{}", setting.id);

    for field in [("value", ""), ("description", "")] {
        authenticated(app.patch(&row), &login)
            .from(LIST)
            .form([field])
            .await
            .assert_redirect_to(LIST);
    }

    let setting = Setting::find_or_fail(setting.id).await?;
    assert_eq!((setting.value, setting.description), (None, None));

    Ok(())
}

#[laravel::test]
async fn domain_length_is_limited_to_255_characters_in_the_form_and_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() { domain: "mail", key: "mail_from" }).await?;
    let url = edit(setting.id);
    let row = format!("{LIST}/{}", setting.id);
    let too_long = "è".repeat(256);

    authenticated(app.put(&url).from(&url), &login)
        .form([("domain", too_long.as_str()), ("key", "mail_from")])
        .await
        .assert_invalid(&["domain"]);
    assert_eq!(Setting::find_or_fail(setting.id).await?.domain, "mail");

    authenticated(app.patch(&row).from(LIST), &login)
        .form([("domain", too_long)])
        .await
        .assert_invalid(&["domain"]);
    assert_eq!(Setting::find_or_fail(setting.id).await?.domain, "mail");

    let limit = "è".repeat(255);
    authenticated(app.patch(&row).from(LIST), &login)
        .form([("domain", limit.as_str())])
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Setting::find_or_fail(setting.id).await?.domain, limit);

    Ok(())
}

#[laravel::test]
async fn inline_edits_distinguish_clearing_a_field_from_missing_or_invalid_input(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting = create!(Setting::factory() { domain: "mail", value: "old", description: "keep" }).await?;
    let row = format!("{LIST}/{}", setting.id);

    for body in [
        json!({"field": "value"}),
        json!({"field": "value", "value": null, "domain": "changed"}),
        json!({"field": "key", "value": "changed"}),
    ] {
        authenticated(app.patch(&row), &login)
            .from(LIST)
            .json(body)
            .await
            .assert_forbidden();
    }
    for (field, value) in [("domain", Value::Null), ("value", json!(false))] {
        authenticated(app.patch(&row), &login)
            .from(LIST)
            .json(json!({"field": field, "value": value}))
            .await
            .assert_invalid(&[field]);
    }
    let saved = Setting::find_or_fail(setting.id).await?;
    assert_eq!(saved.key, setting.key);
    assert_eq!(saved.domain, "mail");
    assert_eq!(saved.value.as_deref(), Some("old"));

    authenticated(app.patch(&row), &login)
        .from(LIST)
        .json(json!({"field":"value", "value":null}))
        .await
        .assert_redirect_to(LIST);
    let saved = Setting::find_or_fail(setting.id).await?;
    assert_eq!(saved.value, None);
    assert_eq!(saved.description.as_deref(), Some("keep"));

    authenticated(app.patch(&row), &login)
        .from(LIST)
        .json(json!({"field": "description", "value": null}))
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Setting::find_or_fail(setting.id).await?.description, None);
    Ok(())
}

#[laravel::test]
async fn an_empty_domain_is_refused_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() { domain: "mail" }).await?;

    authenticated(app.patch(format!("{LIST}/{}", setting.id)), &login)
        .from(LIST)
        .form([("domain", "")])
        .await
        .assert_invalid_messages(&[("domain", "list.domainRequired")]);

    assert_eq!(Setting::find_or_fail(setting.id).await?.domain, "mail");

    Ok(())
}

#[laravel::test]
async fn a_column_that_is_not_editable_is_refused_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() { key: "mail_from" }).await?;

    authenticated(app.patch(format!("{LIST}/{}", setting.id)), &login)
        .from(LIST)
        .form([("sort", "3")])
        .await
        .assert_forbidden();

    assert_eq!(Setting::find_or_fail(setting.id).await?.key, "mail_from");

    Ok(())
}

#[laravel::test]
async fn a_value_longer_than_255_characters_is_refused_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() { value: "old" }).await?;
    let long_value = "a".repeat(256);

    authenticated(app.patch(format!("{LIST}/{}", setting.id)), &login)
        .from(LIST)
        .form([("value", long_value)])
        .await
        .assert_invalid(&["value"]);

    let saved = Setting::find_or_fail(setting.id).await?;

    assert_eq!(saved.value.as_deref(), Some("old"));

    Ok(())
}

#[laravel::test]
async fn a_description_longer_than_255_characters_is_refused_from_the_list(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() { description: "old" }).await?;
    let long_value = "a".repeat(256);

    authenticated(app.patch(format!("{LIST}/{}", setting.id)), &login)
        .from(LIST)
        .form([("description", long_value)])
        .await
        .assert_invalid(&["description"]);

    let saved = Setting::find_or_fail(setting.id).await?;

    assert_eq!(saved.description.as_deref(), Some("old"));

    Ok(())
}

#[laravel::test]
async fn a_description_longer_than_255_characters_is_refused_from_the_form(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let setting = create!(Setting::factory() {
        domain: "mail",
        key: "mail_from",
        value: "old",
        description: "Sender"
    })
    .await?;

    let long_value = "a".repeat(256);
    let url = edit(setting.id);

    authenticated(app.put(&url).from(&url), &login)
        .form([
            ("domain", "mail"),
            ("key", "mail_from"),
            ("value", "Changed"),
            ("description", long_value.as_str()),
        ])
        .await
        .assert_invalid(&["description"]);

    let saved = Setting::find_or_fail(setting.id).await?;

    assert_eq!(saved.description.as_deref(), Some("Sender"));
    assert_eq!(saved.value.as_deref(), Some("old"));

    Ok(())
}

#[laravel::test]
async fn a_field_omitted_from_the_form_keeps_its_value(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting =
        create!(Setting::factory() { domain: "mail", key: "mail_from", value: "old", description: "Sender" }).await?;
    let url = edit(setting.id);

    authenticated(app.put(&url).from(&url), &login)
        .form([("domain", "mail"), ("key", "mail_from"), ("value", "new")])
        .await
        .assert_redirect_to(url);

    let setting = Setting::find_or_fail(setting.id).await?;
    assert_eq!(setting.value.as_deref(), Some("new"));
    assert_eq!(setting.description.as_deref(), Some("Sender"));
    Ok(())
}

fn copy(id: u64) -> String {
    format!("{CREATE}?copy_from={id}")
}

#[laravel::test]
async fn the_three_forms_open_in_a_modal_with_their_values(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting = create!(Setting::factory() {
        domain: "mail",
        key: "mail_from",
        value: "info@example.com",
        description: "Sender",
    })
    .await?;
    let root = &laravel::config().app.url;
    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("actions.0.mode", "modal")
        .equals("actions.0.url", format!("{root}{CREATE}"))
        .equals("rows.0.actions.0.mode", "modal")
        .equals(
            "rows.0.actions.1",
            json!({
                "key": "copy", "label": "list.copy", "icon": "fa-copy", "mode": "modal", "method": "GET",
                "url": format!("{root}{}", copy(setting.id)),
            }),
        );

    let values = |domain, key, value, description| json!({"domain": domain, "key": key, "value": value, "description": description});
    for (url, expected) in [
        (CREATE.to_owned(), values("", "", "", "")),
        (
            edit(setting.id),
            values("mail", "mail_from", "info@example.com", "Sender"),
        ),
        (copy(setting.id), values("mail", "", "info@example.com", "Sender")),
    ] {
        let form = authenticated(app.get(&url), &login)
            .header("Accept", "application/json")
            .await;
        form.assert_ok();
        assert_eq!(form.header("cache-control"), Some("no-store"), "{url}");
        let form = form.json();
        for (key, value) in expected.as_object().unwrap() {
            assert_eq!(form["values"][key].as_str().unwrap_or_default(), value, "{url} {key}");
        }
        assert_eq!(form["values"].as_object().unwrap().len(), 4, "{url}");
        assert_eq!(form["fields"].as_array().unwrap().len(), 4, "{url}");

        authenticated(app.get(&url), &login)
            .await
            .assert_inertia()
            .component("Admin/Edit")
            .equals("values", form["values"].clone());
    }
    assert_eq!(Setting::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_copy_page_keeps_the_list_query_and_saves_as_a_new_record(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting = Setting::factory().create().await?;
    let query = "order_by%5B%5D=key&page=2";
    let action = crate::common::absolute(&format!("{CREATE}?{query}"));

    app.get(format!("{}&{query}", copy(setting.id)))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("method", "post")
        .equals("title", Value::Null)
        .equals("action", action.clone())
        .equals("createUrl", action)
        .equals("listUrl", crate::common::absolute(&format!("{LIST}?{query}")));

    Ok(())
}

#[laravel::test]
async fn the_modal_saves_a_copy_once_and_refuses_an_empty_or_taken_key(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let setting = create!(Setting::factory() { key: "mail_from", value: "info@example.com" }).await?;
    let source = Setting::find_or_fail(setting.id).await?;

    for (key, message) in [("", "list.keyRequired"), ("mail_from", "list.keyTaken")] {
        let refused = authenticated(app.post(CREATE), &login)
            .json(json!({"domain": "mail", "key": key, "value": "", "description": ""}))
            .await;
        refused.assert_unprocessable();
        assert_eq!(refused.json()["errors"]["key"][0], message);
    }
    assert_eq!(Setting::query().count().await?, 1);

    let saved = authenticated(app.post(CREATE), &login)
        .json(json!({"domain": "mail", "key": "mail_to", "value": "info@example.com", "description": ""}))
        .await;
    saved.assert_ok();
    assert_eq!(
        saved.json(),
        json!({"kind": "success", "label": "message.itemCreated", "params": {"record": "mail_to"}})
    );
    assert_eq!(Setting::query().count().await?, 2);

    let updated = authenticated(app.put(edit(setting.id)), &login)
        .json(json!({"domain": source.domain, "key": "mail_from", "value": source.value, "description": source.description}))
        .await;
    updated.assert_ok();
    assert_eq!(updated.json()["label"], "message.dataUpdated");
    let kept = Setting::find_or_fail(setting.id).await?;
    assert_eq!(
        (kept.domain, kept.key, kept.value),
        (source.domain, source.key, source.value)
    );

    Ok(())
}

#[laravel::test]
async fn a_refused_copy_discloses_nothing(app: Application) -> laravel::Result<()> {
    let setting = create!(Setting::factory() { value: "secret-value" }).await?;
    let editor = logged_in_as(&app, "editor").await?;
    for url in [copy(setting.id), edit(setting.id)] {
        let refused = authenticated(app.get(&url), &editor)
            .header("Accept", "application/json")
            .await;
        refused.assert_redirect_to("/admin-era");
        assert!(!refused.text().contains("secret-value"));
    }
    authenticated(app.get(copy(setting.id)), &editor)
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.post(CREATE), &editor)
        .json(json!({"domain": "mail", "key": "stolen"}))
        .await
        .assert_redirect_to("/admin-era");
    assert_eq!(Setting::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_copy_of_a_missing_or_malformed_source_is_not_found(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    for source in ["999999", "abc", "-1", "1%20OR%201"] {
        authenticated(app.get(format!("{CREATE}?copy_from={source}")), &login)
            .await
            .assert_not_found();
    }

    Ok(())
}
