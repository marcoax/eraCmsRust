//! The `roles` of the central list configuration, as eraCms PHP applies them: on the section, its columns, its filters
//! and its actions. Examples is `su` only and Articles is open to `su`, `admin` and `user`.

mod common;

use app::admin_form::AdminSection;
use app::admin_list::{ActionAvailability, Actions, Column, ColumnKind, ListSection};
use app::config::admin_list::EXAMPLES;
use app::models::{AdminUser, Article, Example, ExampleTranslation};
use app::testing::list_filter;
use common::authenticated;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const LOGIN: &str = "/admin-era/login";
const DASHBOARD: &str = "/admin-era";
const PASSWORD: &str = "Str0ng!Passw0rd";

/// Logs in an Admin User holding `role`, or no role at all.
async fn logged_in(app: &Application, role: Option<&'static str>) -> laravel::Result<TestResponse> {
    match role {
        Some(role) => create!(AdminUser::factory().role(role) { email: "ada@example.com", password: PASSWORD }).await?,
        None => create!(AdminUser::factory() { email: "ada@example.com", password: PASSWORD }).await?,
    };

    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await)
}

/// An Admin User holding `role`, read with its roles as the admin session reads it.
async fn admin_user(role: &'static str) -> laravel::Result<AdminUser> {
    let created = AdminUser::factory().role(role).create().await?;

    AdminUser::with_roles()
        .filter(AdminUser::id.eq(created.id))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn the_pages_of_a_section_send_an_admin_user_without_its_role_back_to_the_dashboard(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app, Some("admin")).await?;
    let example = Example::factory().create().await?;
    let edit = format!("/admin-era/edit/examples/{}", example.id);

    for page in [
        "/admin-era/list/examples",
        "/admin-era/list/examples/suggest/article_2_id?term=home",
        "/admin-era/create/examples",
        edit.as_str(),
    ] {
        app.get(page)
            .with_cookies_from(&login)
            .await
            .assert_redirect_to(DASHBOARD);
    }
    let article = Article::factory().create().await?;
    let fields = json!({"title":"Intruso", "article_2_id":article.id, "is_active":true});
    authenticated(app.post("/admin-era/create/examples"), &login)
        .json(&fields)
        .await
        .assert_redirect_to(DASHBOARD);
    authenticated(app.put(&edit), &login)
        .json(&fields)
        .await
        .assert_redirect_to(DASHBOARD);

    assert_eq!(Example::query().count().await?, 1);
    let unchanged = Example::find_with_title(example.id).await?;
    assert_ne!(unchanged.title(), "Intruso");

    Ok(())
}

#[laravel::test]
async fn the_list_writes_of_a_section_are_forbidden_without_its_role(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app, Some("admin")).await?;
    let example = Example::factory().create().await?;
    let row = format!("/admin-era/list/examples/{}", example.id);

    authenticated(app.patch(&row), &login)
        .form([("sort", "9")])
        .await
        .assert_forbidden();
    authenticated(app.delete(&row), &login).await.assert_forbidden();
    authenticated(app.delete("/admin-era/list/examples"), &login)
        .form([("ids[]", example.id.to_string())])
        .await
        .assert_forbidden();
    authenticated(app.post("/admin-era/media/examples/image_media_id"), &login)
        .await
        .assert_forbidden();

    let kept = Example::find_or_fail(example.id).await?;
    assert_eq!(kept.sort, example.sort);

    Ok(())
}

#[laravel::test]
async fn the_menu_and_the_dashboard_offer_only_the_sections_the_roles_open(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app, Some("user")).await?;
    Article::factory().count(2).create().await?;
    Example::factory().create().await?;

    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals(
            "sectionCounts",
            json!({ "articles": 2, "contacts": 0, "faqs": 0, "hpsliders": 0, "news": 0, "products": 0, "projects": 0, "socials": 0, "widgets": 0 }),
        )
        .has_count("sections", 12)
        .equals("sections.0.key", "articles")
        .equals("sections.1.key", "contacts")
        .equals("sections.2.key", "socials")
        .equals("sections.3.key", "metrics")
        .equals("sections.4.key", "tags")
        .equals("sections.5.key", "news")
        .equals("sections.6.key", "faqs")
        .equals("sections.7.key", "widgets")
        .equals("sections.8.key", "hpsliders")
        .equals("sections.9.key", "projects")
        .equals("sections.10.key", "categories")
        .equals("sections.11.key", "products");

    Ok(())
}

#[laravel::test]
async fn the_admin_and_user_roles_open_the_articles_section(app: Application) -> laravel::Result<()> {
    for role in ["admin", "user"] {
        let email = format!("{role}@example.com");
        create!(AdminUser::factory().role(role) { email: email.as_str(), password: PASSWORD }).await?;
        let login = app
            .post(LOGIN)
            .from(LOGIN)
            .form([("email", email.as_str()), ("password", PASSWORD)])
            .await;
        let article = Article::factory().create().await?;
        let row = format!("/admin-era/list/articles/{}", article.id);

        for page in [
            "/admin-era/list/articles".to_owned(),
            "/admin-era/create/articles".to_owned(),
            format!("/admin-era/edit/articles/{}", article.id),
        ] {
            app.get(page).with_cookies_from(&login).await.assert_ok();
        }
        app.get("/admin-era/list/articles")
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("selectable", true)
            .equals("rows.0.actions.2.key", "delete");
        authenticated(app.delete(&row), &login)
            .from("/admin-era/list/articles")
            .await
            .assert_redirect_to("/admin-era/list/articles");

        assert!(Article::find(article.id).await?.is_none(), "{role}");
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_user_without_roles_cannot_create_update_or_reorder_articles(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app, None).await?;
    let article = create!(Article::factory() { sort: 3 }).await?;
    for request in [
        app.post("/admin-era/create/articles"),
        app.put(format!("/admin-era/edit/articles/{}", article.id)),
    ] {
        authenticated(request, &login)
            .form([("title", "Changed"), ("is_active", "1")])
            .await
            .assert_redirect_to(DASHBOARD);
    }
    authenticated(app.patch(format!("/admin-era/list/articles/{}", article.id)), &login)
        .form([("sort", "9")])
        .await
        .assert_forbidden();

    assert_eq!(Article::query().count().await?, 1);
    let saved = Article::with_translation().find_or_fail(article.id).await?;
    assert_eq!(saved.translation.title, article.translation.title);
    assert_eq!(saved.sort, 3);
    Ok(())
}

#[laravel::test]
async fn an_admin_user_without_roles_opens_only_the_section_that_asks_for_none(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app, None).await?;

    app.get("/admin-era/list/articles")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(DASHBOARD);
    app.get(DASHBOARD)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("sectionCounts", json!({ "faqs": 0 }))
        .has_count("sections", 1)
        .equals("sections.0.key", "faqs");

    Ok(())
}

/// The Examples entry opened to every role, so its column and action roles decide alone, with a filter for `su`.
const OPEN_EXAMPLES: ListSection = ListSection {
    search: &[list_filter(&EXAMPLES, "title"), {
        let mut slug = list_filter(&EXAMPLES, "slug");
        slug.roles = &["su"];
        slug
    }],
    roles: &["su", "admin", "user"],
    ..EXAMPLES
};

#[laravel::test]
async fn columns_filters_and_actions_follow_their_own_roles(_app: Application) -> laravel::Result<()> {
    let admin = admin_user("admin").await?;
    let user = admin_user("user").await?;
    let su = admin_user("su").await?;
    let shows_article_2 =
        |columns: Vec<&app::admin_list::Column>| columns.iter().any(|column| column.key == "article_2");

    assert!(shows_article_2(OPEN_EXAMPLES.columns_for(&admin)));
    assert!(!shows_article_2(OPEN_EXAMPLES.columns_for(&user)));
    assert!(!OPEN_EXAMPLES.is_editable("article_2", &user));

    let filters = |admin_user: &AdminUser| {
        OPEN_EXAMPLES
            .search_for(admin_user)
            .iter()
            .map(|field| field.key())
            .collect::<Vec<_>>()
    };
    assert_eq!(filters(&su), ["title", "slug"]);
    assert_eq!(filters(&admin), ["title"]);

    assert!(OPEN_EXAMPLES.is_selectable_by(&admin));
    assert!(OPEN_EXAMPLES.actions.delete.allows(&admin));
    assert!(!OPEN_EXAMPLES.is_selectable_by(&user));
    assert!(!OPEN_EXAMPLES.actions.delete.allows(&user));

    let only_admin = ListSection {
        actions: Actions {
            delete: ActionAvailability::WithRoles(&["admin"]),
            ..EXAMPLES.actions
        },
        roles: &["admin"],
        ..EXAMPLES
    };
    assert!(only_admin.actions.delete.allows(&su), "su may do any configured action");
    assert!(
        !only_admin.is_open_to(&su),
        "a section's roles make no exception for su"
    );
    assert!(
        only_admin.is_editable_by(&su),
        "su may always edit, as PHP AdminEditRole"
    );

    Ok(())
}

/// Open Examples with an orderable column only `su` may see.
const SORTED_EXAMPLES: ListSection = ListSection {
    columns: &[
        Column::new("title", "column.title", ColumnKind::Text)
            .orderable(|direction| direction.of(ExampleTranslation::title)),
        Column::new("color", "column.color", ColumnKind::Color)
            .orderable(|direction| direction.of(Example::color))
            .roles(&["su"]),
    ],
    ..OPEN_EXAMPLES
};

#[laravel::test]
async fn the_list_ignores_an_order_by_a_column_the_roles_hide(_app: Application) -> laravel::Result<()> {
    let order_by = ["color".to_owned(), "title".to_owned()];
    let order_type = ["desc".to_owned(), "asc".to_owned()];
    let sorted_by = |admin_user: &AdminUser| {
        SORTED_EXAMPLES
            .sorts_for(&order_by, &order_type, admin_user)
            .iter()
            .map(|sort| sort.key)
            .collect::<Vec<_>>()
    };

    assert_eq!(sorted_by(&admin_user("su").await?), ["color", "title"]);
    assert_eq!(sorted_by(&admin_user("user").await?), ["title"]);

    Ok(())
}

/// Examples opened to every role with its own filters, so the filter's roles decide alone.
fn examples_for_every_role() -> Application {
    const OPEN: ListSection = ListSection {
        roles: &["su", "admin", "user"],
        ..EXAMPLES
    };
    app::testing::with_sections(&[&OPEN]).create()
}

#[laravel::test(app = examples_for_every_role)]
async fn a_filter_hidden_by_its_roles_is_neither_drawn_applied_nor_suggested(app: Application) -> laravel::Result<()> {
    let article = Article::factory().create().await?;
    let other = Article::factory().create().await?;
    Example::factory().create().await?;
    create!(Example::factory() { article_2_id: article.id }).await?;
    Example::factory().create().await?;
    let list = format!("/admin-era/list/examples?article_2_id={}", article.id);
    let suggest = format!("/admin-era/list/examples/suggest/article_2_id?term={}", other.id);

    for (role, allowed) in [("su", true), ("admin", true), ("user", false)] {
        let email = format!("{role}@example.com");
        create!(AdminUser::factory().role(role) { email: email.clone(), password: PASSWORD }).await?;
        let session = app
            .post(LOGIN)
            .from(LOGIN)
            .form([("email", email.as_str()), ("password", PASSWORD)])
            .await;

        app.get(&list)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("pagination.total", if allowed { 1 } else { 3 })
            .equals("search.activeCount", u64::from(allowed))
            .satisfies("search.fields", |fields: Vec<serde_json::Value>| {
                fields.iter().any(|field| field["key"] == "article_2_id") == allowed
            });
        let response = app.get(&suggest).with_cookies_from(&session).await;
        if allowed {
            response.assert_ok();
        } else {
            response.assert_not_found();
        }
    }

    Ok(())
}
