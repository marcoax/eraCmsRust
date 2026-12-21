use app::models::{AdminUser, Tag, TagTranslation};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/tags";
const CREATE: &str = "/admin-era/create/tags";
const LOGIN: &str = "/admin-era/login";

async fn login(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    let password = "Str0ng!Passw0rd";
    let user = create!(AdminUser::factory().role(role) { password: password, locale: "it" }).await?;
    Ok(app
        .post(LOGIN)
        .form([("email", user.email.as_str()), ("password", password)])
        .await)
}

fn authenticated(request: TestRequest, session: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(session)
        .header("sec-fetch-site", "same-origin")
        .header("X-CSRF-TOKEN", session.cookie("XSRF-TOKEN").unwrap())
}

fn edit(id: u64) -> String {
    format!("/admin-era/edit/tags/{id}")
}

fn values(title: &str, italian: &str, slug: Option<&str>) -> Value {
    json!({ "title": title, "secondary": { "title": italian }, "slug": slug })
}

#[laravel::test]
async fn tag_forms_persist_each_required_translation_and_one_shared_slug(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().map(|field| &field["key"]).eq(["title", "slug"].iter())
        })
        .equals("fields.0.requiredInSecondary", true)
        .equals("fields.1.perLocale", false)
        .equals("fields.1.kind", "clearableInput")
        .equals(
            "values",
            json!({ "title": "", "secondary": { "title": null }, "slug": null }),
        );

    let too_long = "a".repeat(256);
    for (body, field) in [
        (values("", "Titolo", None), "title"),
        (values("Title", "", None), "secondary.title"),
        (json!({ "title": "Title" }), "secondary.title"),
        (values(&too_long, "Titolo", None), "title"),
        (values("Title", &too_long, None), "secondary.title"),
        (values("Title", "Titolo", Some(&too_long)), "slug"),
    ] {
        authenticated(app.post(CREATE), &session)
            .json(body)
            .await
            .assert_unprocessable()
            .assert_json_structure(json!({ "errors": { (field): [] } }));
    }
    assert!(!Tag::query().exists().await?);
    app.assert_database_empty("tag_translations").await;

    authenticated(app.post(CREATE), &session)
        .json(values("Web Shops", "Negozi", None))
        .await
        .assert_redirect();
    let tag = Tag::query().sole().await?;
    let edit_url = edit(tag.id);
    app.get(&edit_url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", values("Web Shops", "Negozi", Some("web-shops")));

    authenticated(app.put(&edit_url), &session)
        .json(json!({
            "title": "Online Shops",
            "secondary": { "title": "Negozi online" },
        }))
        .await
        .assert_redirect_to(&edit_url);
    assert_eq!(Tag::find_or_fail(tag.id).await?.slug.as_deref(), Some("web-shops"));

    authenticated(app.put(&edit_url), &session)
        .json(values("Online Shops", "Negozi online", None))
        .await
        .assert_redirect_to(&edit_url);
    app.get(&edit_url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", values("Online Shops", "Negozi online", Some("online-shops")));

    let invalid = [
        (
            json!({ "title": "Would overwrite", "secondary": {} }),
            "secondary.title",
        ),
        (json!({ "title": "Would overwrite" }), "secondary.title"),
        (
            values("Would overwrite", "", Some("would-overwrite")),
            "secondary.title",
        ),
        (values("", "Titolo", None), "title"),
        (values(&"a".repeat(256), "Titolo", None), "title"),
        (values("Title", "Titolo", Some(&"a".repeat(256))), "slug"),
    ];
    for (body, field) in invalid {
        authenticated(app.put(&edit_url), &session)
            .json(body)
            .await
            .assert_unprocessable()
            .assert_json_structure(json!({ "errors": { (field): [] } }));
    }
    app.get(&edit_url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", values("Online Shops", "Negozi online", Some("online-shops")));
    assert_eq!(TagTranslation::query().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn the_primary_tag_translation_cannot_be_deleted_alone(_app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    create!(TagTranslation {
        tag_id: tag.id,
        locale: "it",
        title: "Titolo"
    })
    .await?;
    assert!(tag.translation_in("en").await?.unwrap().delete().await.is_err());
    tag.translation_in("it").await?.unwrap().delete().await?;
    assert!(tag.translation_in("en").await?.is_some());
    assert!(tag.translation_in("it").await?.is_none());
    Ok(())
}

#[laravel::test]
async fn malformed_primary_tag_title_reports_the_decode_error_with_the_secondary_length(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE), &session)
        .json(json!({ "title": false, "secondary": { "title": "a".repeat(256) } }))
        .await
        .assert_unprocessable()
        .assert_json_structure(json!({ "errors": { "title": [], "secondary.title": [] } }))
        .assert_json_count_at("errors", 2);
    assert!(!Tag::query().exists().await?);
    Ok(())
}

fn single_website_locale() -> Application {
    app::testing::configure().with_env("WEBSITE_LOCALES", "en").create()
}

#[laravel::test(app = single_website_locale)]
async fn tag_forms_ignore_a_secondary_title_when_no_secondary_locale_is_configured(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let too_long = "a".repeat(256);
    authenticated(app.post(CREATE), &session)
        .json(values("Web Shops", &too_long, None))
        .await
        .assert_redirect();
    let tag = Tag::query().sole().await?;
    let edit_url = edit(tag.id);
    authenticated(app.put(&edit_url), &session)
        .json(values("Online Shops", &too_long, None))
        .await
        .assert_redirect_to(&edit_url);
    app.get(&edit_url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.title", "Online Shops")
        .missing("values.secondary");
    assert_eq!(TagTranslation::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn manual_slug_collisions_use_the_first_free_suffix_and_keep_the_entered_text(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    for (input, expected) in [
        ("My_Custom", "my_custom"),
        ("MY_CUSTOM", "my_custom-1"),
        ("my_custom-4", "my_custom-4"),
        ("my_custom", "my_custom-2"),
        ("Special-", "special-"),
        ("Special-", "special--1"),
    ] {
        authenticated(app.post(CREATE), &session)
            .json(values("Title", "Titolo", Some(input)))
            .await
            .assert_redirect();
        assert!(Tag::query().filter(Tag::slug.eq(expected)).exists().await?);
    }
    let tag = Tag::query().filter(Tag::slug.eq("my_custom-2")).sole().await?;
    authenticated(app.put(edit(tag.id)), &session)
        .json(values("Changed", "Cambiato", Some("my_custom-2")))
        .await
        .assert_redirect();
    assert_eq!(Tag::find_or_fail(tag.id).await?.slug.as_deref(), Some("my_custom-2"));
    Ok(())
}

#[laravel::test]
async fn tag_list_is_nested_sortable_read_only_and_deletes_only_selected_tags(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    for (title, italian) in [
        ("Zulu", "Alfa"),
        ("Alpha", "Zeta"),
        ("Other", "Altro"),
        ("Third", "Terzo"),
    ] {
        authenticated(app.post(CREATE), &session)
            .json(values(title, italian, None))
            .await
            .assert_redirect();
    }
    let first = Tag::query().filter(Tag::slug.eq("zulu")).sole().await?;
    let second = Tag::query().filter(Tag::slug.eq("alpha")).sole().await?;
    let other = Tag::query().filter(Tag::slug.eq("other")).sole().await?;
    let third = Tag::query().filter(Tag::slug.eq("third")).sole().await?;
    let row = format!("{LIST}/{}", first.id);
    app.get("/admin-era")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.iter().any(|section| {
                section["key"] == "articles"
                    && section["submenu"]
                        .as_array()
                        .is_some_and(|links| links.iter().any(|link| link["key"] == "tags"))
            }) && sections
                .iter()
                .any(|section| section["key"] == "tags" && section["home"] == false && section["topBar"] == false)
        })
        .satisfies("sectionCounts", |counts: Value| counts.get("tags").is_none());
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| &column["key"])
                .eq(["id", "title", "slug", "created_at", "updated_at"].iter())
                && columns.iter().all(|column| column["orderable"] == true)
        })
        .equals("rows.0.id", first.id);
    for (column, direction, expected) in [
        ("title", "asc", second.id),
        ("title", "desc", first.id),
        ("slug", "asc", second.id),
        ("slug", "desc", first.id),
        ("id", "desc", third.id),
    ] {
        app.get(format!("{LIST}?order_by[]={column}&order_type[]={direction}"))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("rows.0.id", expected);
    }

    authenticated(app.patch(&row), &session)
        .json(json!({ "field": "title", "value": "Changed" }))
        .await
        .assert_forbidden();
    assert!(
        TagTranslation::query()
            .filter(TagTranslation::tag_id.eq(first.id) & TagTranslation::title.eq("Zulu"))
            .exists()
            .await?
    );
    authenticated(app.delete(&row), &session).await.assert_redirect();
    authenticated(app.delete(&row), &session).await.assert_not_found();
    authenticated(app.delete(LIST), &session)
        .json(json!({ "ids": [second.id, third.id] }))
        .await
        .assert_redirect();
    assert_eq!(Tag::query().sole().await?.id, other.id);
    assert_eq!(TagTranslation::query().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn tag_actions_deny_anonymous_requests_and_admin_users_without_a_section_role(
    app: Application,
) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let guest = login(&app, "Guest").await?;
    let edit_url = edit(tag.id);
    let row = format!("{LIST}/{}", tag.id);
    for page in [LIST, CREATE, &edit_url] {
        app.get(page).await.assert_redirect_to(LOGIN);
        app.get(page)
            .with_cookies_from(&guest)
            .await
            .assert_redirect_to("/admin-era");
    }
    let body = values("Title", "Titolo", None);
    let writes = || {
        [
            app.post(CREATE).json(body.clone()),
            app.put(&edit_url).json(body.clone()),
            app.patch(&row).json(json!({ "field": "title", "value": "Changed" })),
            app.delete(&row),
            app.delete(LIST).json(json!({ "ids": [tag.id] })),
        ]
    };
    for request in [
        app.post(CREATE),
        app.put(&edit_url),
        app.patch(&row),
        app.delete(&row),
        app.delete(LIST),
    ] {
        request.await.assert_redirect_to(LOGIN);
    }
    let [store, update, patch, delete, bulk] = writes();
    for request in [store, update] {
        authenticated(request, &guest).await.assert_redirect_to("/admin-era");
    }
    for request in [patch, delete, bulk] {
        authenticated(request, &guest).await.assert_forbidden();
    }
    assert_eq!(Tag::query().sole().await?.id, tag.id);
    Ok(())
}

#[laravel::test]
async fn the_tag_form_draws_the_php_field_spec_and_keeps_its_slug_rule(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let tag = Tag::factory().create().await?;
    let expected = json!([
        {
            "key": "title", "kind": "input", "label": "field.title", "required": true, "perLocale": true,
            "requiredInSecondary": true, "width": null, "modalWidth": null, "rowItem": null, "tab": "content",
        },
        {
            "key": "slug", "kind": "clearableInput", "label": "field.slug", "required": false, "perLocale": false,
            "width": null, "modalWidth": null, "rowItem": null, "tab": "content",
        },
    ]);
    for url in [CREATE.to_string(), edit(tag.id)] {
        app.get(&url)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("fields", expected.clone());
    }

    authenticated(app.post(CREATE).from(CREATE), &session)
        .form([
            ("title", "Title"),
            ("secondary[title]", "Titolo"),
            ("slug", &"a".repeat(256)),
        ])
        .await
        .assert_invalid_messages(&[("slug", "The slug field must not be greater than 255 characters.")]);
    authenticated(app.put(edit(tag.id)).from(&edit(tag.id)), &session)
        .form([
            ("title", "Title"),
            ("secondary[title]", "Titolo"),
            ("slug", &"a".repeat(256)),
        ])
        .await
        .assert_invalid_messages(&[("slug", "The slug field must not be greater than 255 characters.")]);
    let unchanged = Tag::find_or_fail(tag.id).await?;
    assert_eq!(unchanged.slug, tag.slug);
    assert_eq!(Tag::query().count().await?, 1);
    Ok(())
}
