use crate::common::{authenticated, ids, login_in_italian as login, single_website_locale};
use app::admin_list::ListSection;
use app::config::admin_list::TAGS;
use app::models::{Tag, TagTranslation, TranslationBuilder};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/tags";
const CREATE: &str = "/admin-era/create/tags";
const LOGIN: &str = "/admin-era/login";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/tags/{id}")
}

fn values(title: &str, italian: &str, slug: Option<&str>) -> Value {
    json!({ "title": title, "secondary": { "it": { "title": italian } }, "slug": slug })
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
            json!({ "title": "", "secondary": { "it": { "title": null } }, "slug": null }),
        );

    let too_long = "a".repeat(256);
    for (body, field) in [
        (values("", "Titolo", None), "title"),
        (values("Title", "", None), "secondary.it.title"),
        (json!({ "title": "Title" }), "secondary.it.title"),
        (values(&too_long, "Titolo", None), "title"),
        (values("Title", &too_long, None), "secondary.it.title"),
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
            "secondary": { "it": { "title": "Negozi online" } },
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
            json!({ "title": "Would overwrite", "secondary": { "it": {} } }),
            "secondary.it.title",
        ),
        (json!({ "title": "Would overwrite" }), "secondary.it.title"),
        (
            values("Would overwrite", "", Some("would-overwrite")),
            "secondary.it.title",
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
        .json(json!({ "title": false, "secondary": { "it": { "title": "a".repeat(256) } } }))
        .await
        .assert_unprocessable()
        .assert_json_structure(json!({ "errors": { "title": [], "secondary.it.title": [] } }))
        .assert_json_count_at("errors", 2);
    assert!(!Tag::query().exists().await?);
    Ok(())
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

const PAGES_OF_TWO: ListSection = ListSection {
    page_sizes: &[2],
    default_page_size: 2,
    ..TAGS
};

fn with_pages_of_two() -> Application {
    app::testing::with_sections(&[&PAGES_OF_TWO]).create()
}

async fn tag(titles: &[(&'static str, &'static str)]) -> laravel::Result<u64> {
    let tag = create!(Tag { slug: None }).await?;
    for &(locale, title) in titles {
        create!(TagTranslation {
            tag_id: tag.id,
            locale: locale,
            title: title
        })
        .await?;
    }
    Ok(tag.id)
}

#[laravel::test(app = with_pages_of_two)]
async fn the_tag_list_keeps_a_row_without_its_primary_title_on_every_page(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let zulu = tag(&[("en", "Zulu"), ("it", "Alfa")]).await?;
    let untitled = tag(&[("it", "Beta")]).await?;
    let alpha = tag(&[("en", "Alpha"), ("it", "Zeta")]).await?;

    for (page, expected, titles) in [
        (1, vec![zulu, untitled], vec!["Zulu", ""]),
        (2, vec![alpha], vec!["Alpha"]),
    ] {
        let list = app.get(format!("{LIST}?page={page}")).with_cookies_from(&session).await;
        assert_eq!(ids(&list), expected);
        list.assert_inertia()
            .equals("pagination.total", 3)
            .satisfies("rows", |rows: Vec<Value>| {
                rows.iter().map(|row| &row["cells"][1]["value"]).eq(titles.iter())
            });
    }
    let sorted = app
        .get(format!("{LIST}?order_by[]=title&order_type[]=asc"))
        .with_cookies_from(&session)
        .await;
    assert_eq!(ids(&sorted), [alpha, zulu]);

    let filtered = Tag::query()
        .left_join_translation()
        .filter(TagTranslation::title.eq("Zulu"))
        .get()
        .await?;
    assert_eq!(filtered.iter().map(|tag| tag.id).collect::<Vec<_>>(), [zulu]);

    app.get(edit(untitled))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.title", "")
        .equals("values.secondary.it.title", "Beta");
    authenticated(app.put(edit(untitled)), &session)
        .json(values("Bravo", "Beta", None))
        .await
        .assert_redirect_to(edit(untitled));
    let repaired = Tag::query().with_translation().find_or_fail(untitled).await?;
    assert_eq!(repaired.translation.as_ref().unwrap().title, "Bravo");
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
async fn the_tag_form_draws_the_field_spec_and_keeps_its_slug_rule(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let tag = Tag::factory().create().await?;
    let expected = json!([
        {
            "key": "title", "kind": "input", "label": "field.title", "required": true, "perLocale": true,
            "requiredInSecondary": true, "width": null, "modalWidth": null, "tab": "content",
        },
        {
            "key": "slug", "kind": "clearableInput", "label": "field.slug", "required": false, "perLocale": false,
            "width": null, "modalWidth": null, "tab": "content",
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
            ("secondary[it][title]", "Titolo"),
            ("slug", &"a".repeat(256)),
        ])
        .await
        .assert_invalid_messages(&[("slug", "Slug non può contenere più di 255 caratteri.")]);
    authenticated(app.put(edit(tag.id)).from(&edit(tag.id)), &session)
        .form([
            ("title", "Title"),
            ("secondary[it][title]", "Titolo"),
            ("slug", &"a".repeat(256)),
        ])
        .await
        .assert_invalid_messages(&[("slug", "Slug non può contenere più di 255 caratteri.")]);
    let unchanged = Tag::find_or_fail(tag.id).await?;
    assert_eq!(unchanged.slug, tag.slug);
    assert_eq!(Tag::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_save_that_fails_on_its_texts_writes_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE), &session)
        .json(values("Kept", "Tenuto", None))
        .await
        .assert_redirect();
    let url = edit(Tag::query().sole().await?.id);
    db::query!("ALTER TABLE tag_translations ADD CONSTRAINT not_refused CHECK (title <> 'Refused')")
        .statement()
        .await?;

    for request in [app.post(CREATE), app.put(&url)] {
        authenticated(request.json(values("Changed", "Refused", Some("changed"))), &session)
            .await
            .assert_status(500);
    }

    assert_eq!(Tag::query().count().await?, 1);
    app.get(&url)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", values("Kept", "Tenuto", Some("kept")));
    Ok(())
}
