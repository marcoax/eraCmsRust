mod common;

use app::models::{Category, CategoryTranslation, Project};
use common::{authenticated, ids, login};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/categories";
const CREATE: &str = "/admin-era/create/categories";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/categories/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

async fn category(title: &str) -> laravel::Result<u64> {
    let category = create!(Category {}).await?;
    create!(CategoryTranslation {
        category_id: category.id,
        locale: "en",
        title: title,
    })
    .await?;
    Ok(category.id)
}

async fn titles(id: u64) -> laravel::Result<Vec<(String, String)>> {
    let texts = CategoryTranslation::query()
        .filter(CategoryTranslation::category_id.eq(id))
        .order_by(CategoryTranslation::locale)
        .get()
        .await?;
    Ok(texts.into_iter().map(|text| (text.locale, text.title)).collect())
}

fn pair(locale: &str, title: &str) -> (String, String) {
    (locale.to_owned(), title.to_owned())
}

#[laravel::test]
async fn projects_link_the_categories_in_their_sidebar_group(app: Application) -> laravel::Result<()> {
    for role in ["su", "admin", "user"] {
        let session = login(&app, role).await?;
        app.get(LIST)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .satisfies("sections", |sections: Vec<Value>| {
                let section = |key: &str| sections.iter().find(|section| section["key"] == key).unwrap();
                section("projects")["submenu"][0]["key"] == "categories" && section("categories")["topBar"] == false
            });
    }
    Ok(())
}

#[laravel::test]
async fn the_list_shows_and_sorts_the_titles(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let (b, a) = (category("Beta").await?, category("Alfa").await?);
    for (query, expected) in [
        ("", [b, a]),
        ("?order_by[]=title&order_type[]=asc", [a, b]),
        ("?order_by[]=title&order_type[]=desc", [b, a]),
        ("?order_by[]=id&order_type[]=desc", [a, b]),
    ] {
        let page = app.get(format!("{LIST}{query}")).with_cookies_from(&session).await;
        assert_eq!(ids(&page), expected, "{query}");
    }
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("rows.0.cells.1.value", "Beta")
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| column["key"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["id", "title", "created_at", "updated_at"]
        });
    Ok(())
}

#[laravel::test]
async fn a_category_is_created_reopened_and_edited_in_both_languages(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(
        app.post(CREATE)
            .json(json!({ "title": "Sites", "secondary": { "title": "Siti" } })),
        &session,
    )
    .await
    .assert_redirect();
    let id = Category::query().sole().await?.id;
    assert_eq!(titles(id).await?, [pair("en", "Sites"), pair("it", "Siti")]);
    app.get(edit(id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("values.title", "Sites")
        .equals("values.secondary.title", "Siti");

    authenticated(app.put(edit(id)).json(json!({ "title": "Websites" })), &session)
        .await
        .assert_redirect_to(edit(id));
    assert_eq!(titles(id).await?, [pair("en", "Websites"), pair("it", "Siti")]);

    for title in [json!(""), json!("a".repeat(256))] {
        authenticated(app.put(edit(id)).json(json!({ "title": title })), &session)
            .await
            .assert_invalid(&["title"]);
        authenticated(app.post(CREATE).json(json!({ "title": title })), &session)
            .await
            .assert_invalid(&["title"]);
    }
    assert_eq!(titles(id).await?, [pair("en", "Websites"), pair("it", "Siti")]);
    assert_eq!(Category::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn deleting_categories_leaves_their_projects_without_one(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let (first, second, kept) = (category("A").await?, category("B").await?, category("C").await?);
    let mut project = Project::factory().create().await?;
    update!(project {
        category_id: Some(first)
    })
    .await?;

    authenticated(app.delete(row(first)), &session).await.assert_redirect();
    assert_eq!(Project::find_or_fail(project.id).await?.category_id, None);
    authenticated(app.delete(LIST).json(json!({ "ids": [second] })), &session)
        .await
        .assert_redirect();
    assert_eq!(Category::query().sole().await?.id, kept);
    assert_eq!(CategoryTranslation::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn guests_and_admin_users_without_the_role_are_refused(app: Application) -> laravel::Result<()> {
    let id = category("Sites").await?;
    let refused = login(&app, "guest").await?;
    let input = json!({ "title": "Changed" });
    let requests = || {
        [
            app.get(LIST),
            app.get(CREATE),
            app.get(edit(id)),
            app.post(CREATE).json(input.clone()),
            app.put(edit(id)).json(input.clone()),
            app.delete(row(id)),
            app.delete(LIST).json(json!({ "ids": [id] })),
        ]
    };
    for request in requests() {
        let status = request.await.status().as_u16();
        assert!([302, 303, 401].contains(&status), "{status}");
    }
    for request in requests() {
        let status = authenticated(request, &refused).await.status().as_u16();
        assert!([302, 303, 403].contains(&status), "{status}");
    }
    assert_eq!(titles(id).await?, [pair("en", "Sites")]);
    Ok(())
}
