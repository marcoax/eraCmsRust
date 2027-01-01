use crate::common::{authenticated, single_website_locale};
use app::models::{AdminUser, Domain, DomainTranslation};
use laravel::db;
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
        locale: "it",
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

    for (field, sort, active) in [
        (("value", "new"), 1, false),
        (("sort", "7"), 7, false),
        (("is_active", "true"), 7, true),
    ] {
        authenticated(app.patch(&row), &login)
            .from(LIST)
            .form([field])
            .await
            .assert_redirect_to(LIST);
        let saved = Domain::find_or_fail(domain.id).await?;
        assert_eq!(saved.value, "new");
        assert_eq!((saved.sort, saved.is_active), (sort, active));
        assert_eq!(saved.domain, domain.domain);
        assert_eq!(title_in(&saved, "en").await?.as_ref(), Some(&domain.translation.title));
    }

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

    authenticated(app.delete(format!("{LIST}/{}", domain.id)), &login)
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

const CREATE: &str = "/admin-era/create/domains";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/domains/{id}")
}

fn filled_in() -> Vec<(&'static str, &'static str)> {
    vec![
        ("domain", "template"),
        ("title", "Page"),
        ("value", "page"),
        ("sort", "3"),
        ("is_active", "1"),
        ("secondary[it][title]", "Pagina"),
    ]
}

async fn title_in(domain: &Domain, locale: &str) -> laravel::Result<Option<String>> {
    Ok(domain
        .translations()
        .filter(DomainTranslation::locale.eq(locale))
        .first()
        .await?
        .map(|text| text.title))
}

#[laravel::test]
async fn su_creates_a_domain_value_in_both_locales(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "domains")
        .equals("values.sort", serde_json::Value::Null)
        .equals("values.is_active", false)
        .equals("listUrl", format!("{}{LIST}", laravel::config().app.url));

    let response = authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await;

    let domain = Domain::query().first_or_fail().await?;
    response.assert_redirect_to(edit(domain.id));
    assert_eq!((domain.domain.as_str(), domain.value.as_str()), ("template", "page"));
    assert_eq!((domain.sort, domain.is_active), (3, true));
    assert_eq!(title_in(&domain, "en").await?.as_deref(), Some("Page"));
    assert_eq!(title_in(&domain, "it").await?.as_deref(), Some("Pagina"));

    Ok(())
}

#[laravel::test]
async fn su_edits_a_domain_value(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = create!(Domain::factory() { domain: "template", sort: 5 }).await?;
    create!(DomainTranslation {
        domain_id: domain.id,
        locale: "it",
        title: "Pagina",
    })
    .await?;

    app.get(edit(domain.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("values.domain", "template")
        .equals("values.title", domain.translation.title.clone())
        .equals("values.secondary.it.title", "Pagina");

    authenticated(app.put(edit(domain.id)).from(&edit(domain.id)), &login)
        .form([
            ("domain", "imagetype"),
            ("title", "Image"),
            ("value", "image"),
            ("is_active", "0"),
            ("secondary[it][title]", ""),
        ])
        .await
        .assert_redirect_to(edit(domain.id));

    let domain = Domain::find_or_fail(domain.id).await?;
    assert_eq!((domain.domain.as_str(), domain.value.as_str()), ("imagetype", "image"));
    assert_eq!((domain.sort, domain.is_active), (5, false));
    assert_eq!(title_in(&domain, "en").await?.as_deref(), Some("Image"));
    assert_eq!(title_in(&domain, "it").await?, None);

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("rows.0.id", domain.id)
        .equals("rows.0.cells.2.value", "Image");

    Ok(())
}

#[laravel::test]
async fn omitting_the_secondary_title_preserves_it_across_form_and_inline_edits(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let response = authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await;
    let domain = Domain::query().first_or_fail().await?;
    let url = edit(domain.id);
    response.assert_redirect_to(&url);

    authenticated(app.put(&url).from(&url), &login)
        .form([
            ("domain", "template"),
            ("title", "New page"),
            ("value", "page"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to(&url);
    assert_eq!(title_in(&domain, "it").await?.as_deref(), Some("Pagina"));

    authenticated(app.put(&url), &login)
        .json(json!({"domain":"template","title":"New page","value":"page","is_active":true,"secondary":{ "it": {} }}))
        .await
        .assert_ok();
    assert_eq!(title_in(&domain, "it").await?.as_deref(), Some("Pagina"));
    authenticated(app.patch(format!("{LIST}/{}", domain.id)), &login)
        .from(LIST)
        .form([("value", "updated")])
        .await
        .assert_redirect_to(LIST);
    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.value", "updated")
        .equals("values.sort", 3)
        .equals("values.title", "New page")
        .equals("values.secondary.it.title", "Pagina");
    Ok(())
}

#[laravel::test]
async fn domain_primary_title_and_value_are_required(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    for missing in ["domain", "title", "value"] {
        let form: Vec<_> = filled_in().into_iter().filter(|(key, _)| *key != missing).collect();
        let response = authenticated(app.post(CREATE).from(CREATE), &login).form(form).await;
        response.assert_redirect_back_with_errors(&[missing]);
        let message = match missing {
            "domain" => Some("list.domainRequired"),
            "value" => Some("list.valueRequired"),
            _ => None,
        };
        if let Some(message) = message {
            response.assert_invalid_messages(&[(missing, message)]);
        }
    }

    assert_eq!(Domain::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_missing_domain_is_reported_with_the_other_errors(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let form: Vec<_> = filled_in()
        .into_iter()
        .filter(|(key, _)| !matches!(*key, "domain" | "value"))
        .collect();

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(form)
        .await
        .assert_invalid_messages(&[("domain", "list.domainRequired"), ("value", "list.valueRequired")]);
    assert_eq!(Domain::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_domain_longer_than_its_column_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let saved = create!(Domain::factory() { domain: "template", value: "old" }).await?;
    let long = "d".repeat(101);
    let form = |domain: &str| {
        filled_in()
            .into_iter()
            .map(|(key, value)| (key, if key == "domain" { domain } else { value }.to_string()))
            .collect::<Vec<_>>()
    };

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(form(&long))
        .await
        .assert_invalid(&["domain"]);
    authenticated(app.put(edit(saved.id)).from(&edit(saved.id)), &login)
        .form(form(&long))
        .await
        .assert_invalid(&["domain"]);
    assert_eq!(Domain::query().count().await?, 1);
    assert_eq!(Domain::find_or_fail(saved.id).await?.domain, "template");

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(form(&"d".repeat(100)))
        .await;
    assert_eq!(Domain::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn the_domain_form_draws_the_field_spec(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.domain", "")
        .satisfies("fields", |fields: Vec<serde_json::Value>| {
            let drawn: Vec<_> = fields
                .iter()
                .map(|field| {
                    json!([
                        field["key"],
                        field["label"],
                        field["kind"],
                        field["required"],
                        field["width"],
                        field.get("row"),
                    ])
                })
                .collect();
            drawn
                == [
                    json!(["domain", "field.domain", "input", true, null, null]),
                    json!(["title", "field.title", "input", true, null, null]),
                    json!(["value", "field.value", "input", true, null, null]),
                    json!([
                        "sort",
                        "field.sort",
                        "integer",
                        false,
                        "col-span-12 sm:col-span-9 lg:col-span-10",
                        null
                    ]),
                    json!(["is_active", "field.isActive", "checkbox", false, null, null]),
                ]
        });

    Ok(())
}

#[laravel::test]
async fn the_secondary_title_is_optional(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form([
            ("domain", "template"),
            ("title", "Page"),
            ("value", "page"),
            ("is_active", "1"),
            ("secondary[it][title]", ""),
        ])
        .await
        .assert_redirect();

    let domain = Domain::query().first_or_fail().await?;
    assert_eq!(title_in(&domain, "it").await?, None);

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_open_or_submit_the_domain_form(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "admin").await?;
    let domain = create!(Domain::factory() { value: "old" }).await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin-era");
    app.get(edit(domain.id))
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.post(CREATE), &login)
        .form(filled_in())
        .await
        .assert_redirect_to("/admin-era");
    authenticated(app.put(edit(domain.id)), &login)
        .form(filled_in())
        .await
        .assert_redirect_to("/admin-era");

    assert_eq!(Domain::query().count().await?, 1);
    assert_eq!(Domain::find_or_fail(domain.id).await?.value, "old");

    Ok(())
}

#[laravel::test]
async fn domain_sort_accepts_zero_but_not_negative_values_in_the_form_and_list(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let domain = create!(Domain::factory() { domain: "template", value: "old", sort: 7 }).await?;
    let form_url = format!("/admin-era/edit/domains/{}", domain.id);
    let row_url = format!("{LIST}/{}", domain.id);

    app.get(&form_url)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<serde_json::Value>| {
            fields.iter().any(|field| {
                field["key"] == "sort" && field["kind"] == "integer" && field["min"] == 0 && field["required"] == false
            })
        });

    let form = |sort| {
        [
            ("domain", "template"),
            ("title", "Template"),
            ("value", "new"),
            ("sort", sort),
            ("is_active", "1"),
        ]
    };
    authenticated(app.put(&form_url).from(&form_url), &login)
        .form(form("-1"))
        .await
        .assert_invalid(&["sort"]);
    authenticated(app.patch(&row_url).from(LIST), &login)
        .form([("sort", "-1")])
        .await
        .assert_invalid_messages(&[("sort", "list.sortInvalid")]);
    let saved = Domain::find_or_fail(domain.id).await?;
    assert_eq!((saved.sort, saved.value.as_str()), (7, "old"));

    authenticated(app.put(&form_url).from(&form_url), &login)
        .form(form("0"))
        .await
        .assert_redirect_to(&form_url);
    assert_eq!(Domain::find_or_fail(domain.id).await?.sort, 0);

    for sort in [4, 0] {
        authenticated(app.patch(&row_url).from(LIST), &login)
            .form([("sort", sort.to_string())])
            .await
            .assert_redirect_to(LIST);
        assert_eq!(Domain::find_or_fail(domain.id).await?.sort, sort);
    }
    Ok(())
}

#[laravel::test]
async fn an_omitted_sort_is_zero_on_creation_and_kept_on_update(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let form = [
        ("domain", "template"),
        ("title", "Page"),
        ("value", "page"),
        ("is_active", "1"),
    ];

    let response = authenticated(app.post(CREATE).from(CREATE), &login).form(form).await;
    let domain = Domain::query().first_or_fail().await?;
    response.assert_redirect_to(edit(domain.id));
    assert_eq!(domain.sort, 0);

    let domain = create!(Domain::factory() { sort: 7 }).await?;
    authenticated(app.put(edit(domain.id)).from(&edit(domain.id)), &login)
        .form(form)
        .await
        .assert_redirect_to(edit(domain.id));
    assert_eq!(Domain::find_or_fail(domain.id).await?.sort, 7);

    Ok(())
}

#[laravel::test]
async fn a_failed_title_write_saves_nothing_of_the_domain_value(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let stored = create!(Domain::factory() { domain: "stored", value: "old", sort: 5 }).await?;
    db::query!("ALTER TABLE domain_translations ADD CONSTRAINT no_italian_title CHECK (locale <> 'it')")
        .statement()
        .await?;

    authenticated(app.post(CREATE).from(CREATE), &login)
        .form(filled_in())
        .await
        .assert_status(500);
    app.assert_database_count("domains", 1).await;
    app.assert_database_count("domain_translations", 1).await;

    authenticated(app.put(edit(stored.id)).from(&edit(stored.id)), &login)
        .form(filled_in())
        .await
        .assert_status(500);
    let kept = Domain::find_or_fail(stored.id).await?;
    assert_eq!(
        (kept.domain.as_str(), kept.value.as_str(), kept.sort),
        ("stored", "old", 5)
    );
    assert_eq!(title_in(&kept, "en").await?, Some(stored.translation.title.clone()));
    assert_eq!(title_in(&kept, "it").await?, None);

    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn unconfigured_secondary_input_is_ignored_before_decoding(app: Application) -> laravel::Result<()> {
    let session = logged_in_as(&app, "su").await?;
    let mut input = json!({"title":"Page","domain":"template","value":"page","is_active":true});
    input["secondary"] = json!({"it": {"title": false}});
    authenticated(app.post(CREATE), &session)
        .json(input.clone())
        .await
        .assert_ok();
    let saved = Domain::query().sole().await?;
    let url = edit(saved.id);
    input["title"] = json!("Edited");
    input["secondary"] = json!({"it": {"title": "a".repeat(256)}});
    authenticated(app.put(&url), &session).json(input).await.assert_ok();
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("locales", json!(["en"]))
        .equals("values.title", "Edited")
        .missing("values.secondary");
    assert_eq!(saved.translations().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_copy_takes_every_value_and_translation_and_stays_independent(app: Application) -> laravel::Result<()> {
    let login = logged_in_as(&app, "su").await?;
    let source = create!(Domain {
        domain: "template",
        value: "home",
        sort: 7,
        is_active: true,
        translation: DomainTranslation {
            locale: "en",
            title: "Home"
        },
    })
    .await?;
    let open = format!("{CREATE}?copy_from={}", source.id);
    let form = authenticated(app.get(&open), &login)
        .header("Accept", "application/json")
        .await;
    form.assert_ok();
    assert_eq!(form.json()["locales"], json!(["en", "it"]));
    assert!(
        form.json()["values"]["secondary"]["it"]["title"]
            .as_str()
            .unwrap_or_default()
            .is_empty(),
        "a missing translation stays empty"
    );

    create!(DomainTranslation {
        domain_id: source.id,
        locale: "it",
        title: "Casa"
    })
    .await?;
    let form = authenticated(app.get(&open), &login)
        .header("Accept", "application/json")
        .await;
    let form = form.json().clone();
    let values = form["values"].clone();
    assert_eq!(
        values,
        json!({
            "domain": "template", "value": "home", "sort": 7, "is_active": true, "title": "Home",
            "secondary": {"it": {"title": "Casa"}},
        })
    );
    let field = |key: &str| {
        let fields = form["fields"].as_array().unwrap();
        fields.iter().find(|field| field["key"] == key).unwrap().clone()
    };
    assert_eq!(field("sort")["modalWidth"], "col-span-4 sm:col-span-2 lg:col-span-1");
    assert_eq!(Domain::query().count().await?, 1);

    authenticated(app.post(CREATE), &login).json(values).await.assert_ok();
    assert_eq!(Domain::query().count().await?, 2);
    let copied = Domain::query().filter(Domain::id.ne(source.id)).first_or_fail().await?;
    assert_eq!((copied.sort, copied.is_active), (7, true));
    assert_eq!(title_in(&copied, "en").await?.as_deref(), Some("Home"));
    assert_eq!(title_in(&copied, "it").await?.as_deref(), Some("Casa"));

    authenticated(app.put(format!("/admin-era/edit/domains/{}", copied.id)), &login)
        .json(json!({"domain": "template", "value": "changed", "title": "Changed", "is_active": false}))
        .await
        .assert_ok();
    let kept = Domain::find_or_fail(source.id).await?;
    assert_eq!((kept.value.as_str(), kept.is_active), ("home", true));
    assert_eq!(title_in(&kept, "en").await?.as_deref(), Some("Home"));

    Ok(())
}
