use crate::common::{article, logged_in};
use app::models::{Article, ArticleInput, ArticleTextInput, ArticleTranslation, sent};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes::Present;
use serde_json::{Map, Value, json};

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/articles";

fn under(parent: &Article, title: &str, sort: i32) -> ArticleInput {
    ArticleInput {
        parent_id: Some(parent.id),
        ..article(title, sort)
    }
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

/// The rows of the list at `query`, each as its cell values by column.
async fn rows(app: &Application, login: &TestResponse, query: &str) -> Vec<Map<String, Value>> {
    let mut cells = Vec::new();
    app.get(format!("{LIST}{query}"))
        .with_cookies_from(login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .satisfies("rows", |rows: Vec<Value>| {
            cells = rows
                .iter()
                .map(|row| {
                    row["cells"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|cell| (cell["column"].as_str().unwrap().to_owned(), cell["value"].clone()))
                        .collect()
                })
                .collect();
            true
        });
    cells
}

async fn titles(app: &Application, login: &TestResponse, query: &str) -> Vec<String> {
    rows(app, login, query)
        .await
        .iter()
        .map(|row| row["title"].as_str().unwrap().to_owned())
        .collect()
}

async fn exists(id: u64) -> laravel::Result<bool> {
    Ok(Article::find(id).await?.is_some())
}

#[laravel::test]
async fn a_guest_is_sent_to_the_admin_login_for_the_list_and_every_write(app: Application) -> laravel::Result<()> {
    let article = Article::compose(article("Chi siamo", 0)).await?;

    app.get(LIST).await.assert_redirect_to(LOGIN);
    app.patch(row(article.id))
        .form([("is_active", "1")])
        .await
        .assert_redirect_to(LOGIN);
    app.delete(row(article.id)).await.assert_redirect_to(LOGIN);
    app.delete(LIST)
        .form([("ids[]", article.id.to_string())])
        .await
        .assert_redirect_to(LOGIN);

    let article = Article::find_or_fail(article.id).await?;
    assert!(!article.is_active);

    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_columns_of_each_article(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    app.travel_to("2026-03-04T10:00:00Z".parse::<Timestamp>()?);
    let company = Article::compose(ArticleInput {
        slug: sent("azienda"),
        is_active: true,
        ..article("Azienda", 0)
    })
    .await?;
    let history = Article::compose(under(&company, "Storia", 3)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("columns.6.key", "top_menu")
        .equals("columns.6.mobile", "control")
        .equals("rows.0.cells.6.edit.field", "top_menu")
        .equals("columns.7.key", "sort")
        .equals("columns.7.mobile", "hidden")
        .has_count("rows", 2)
        .equals("pagination.total", 2)
        .equals("pagination.perPage", 25);
    let rows = rows(&app, &login, "").await;
    assert_eq!(
        Value::Object(rows[0].clone()),
        json!({
            "id": company.id, "image": null, "parent": null, "title": "Azienda", "slug": "azienda", "is_active": true, "top_menu": true, "sort": 0,
            "created_at": "04/03/2026", "updated_at": "04/03/2026",
        })
    );
    assert_eq!(
        Value::Object(rows[1].clone()),
        json!({
            "id": history.id, "image": null, "parent": "Azienda", "title": "Storia", "slug": "storia", "is_active": false, "top_menu": true, "sort": 3,
            "created_at": "04/03/2026", "updated_at": "04/03/2026",
        })
    );

    Ok(())
}

#[laravel::test]
async fn the_dates_are_shown_in_the_admin_timezone(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    app.travel_to("2026-03-04T23:30:00Z".parse::<Timestamp>()?);
    Article::compose(article("Azienda", 0)).await?;

    let rows = rows(&app, &login, "").await;
    assert_eq!(rows[0]["created_at"], "05/03/2026");
    assert_eq!(rows[0]["updated_at"], "05/03/2026");

    Ok(())
}

#[laravel::test]
async fn each_row_keeps_its_article_id_when_translation_ids_differ(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let bilingual = Article::compose(ArticleInput {
        secondary: Some(
            [(
                "it".into(),
                app::models::ArticleTextInput {
                    title: Present(Some("Chi siamo".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..article("About us", 0)
    })
    .await?;
    let contacts = Article::compose(article("Contacts", 1)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("rows.0.id", bilingual.id)
        .equals("rows.0.label", "About us")
        .equals("rows.1.id", contacts.id)
        .equals("rows.1.label", "Contacts");

    Ok(())
}

#[laravel::test]
async fn the_list_reads_by_sort_then_title_25_per_page(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    Article::compose(article("Contatti", 2)).await?;
    Article::compose(article("Blog", 1)).await?;
    Article::compose(article("Azienda", 2)).await?;
    for index in 0..25 {
        Article::compose(article(&format!("Pagina {index:02}"), 10)).await?;
    }

    let shown = titles(&app, &login, "").await;

    assert_eq!(shown.len(), 25);
    assert_eq!(shown[..4], ["Blog", "Azienda", "Contatti", "Pagina 00"]);
    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("pagination.total", 28)
        .equals("pagination.lastPage", 2)
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().all(|column| column["sortRank"].is_null())
        });

    Ok(())
}

#[laravel::test]
async fn each_filter_narrows_the_list_and_the_total(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(ArticleInput {
        is_active: true,
        ..article("Azienda", 0)
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        ..under(&company, "Storia aziendale", 1)
    })
    .await?;
    Article::compose(under(&company, "Sedi", 2)).await?;
    Article::compose(ArticleInput {
        slug: sent("storie-di-clienti"),
        ..article("Clienti", 2)
    })
    .await?;

    let cases = [
        (format!("?parent_id={}", company.id), vec!["Storia aziendale", "Sedi"]),
        (
            format!("?parent_id={}&is_active=1", company.id),
            vec!["Storia aziendale"],
        ),
        (format!("?parent_id={}&is_active=0", company.id), vec!["Sedi"]),
        (
            format!("?parent_id={}&order_by[]=sort&order_type[]=desc", company.id),
            vec!["Sedi", "Storia aziendale"],
        ),
        ("?is_active=1".to_owned(), vec!["Azienda", "Storia aziendale"]),
        ("?is_active=0".to_owned(), vec!["Clienti", "Sedi"]),
        ("?title=STORIA".to_owned(), vec!["Storia aziendale"]),
        ("?slug=stori".to_owned(), vec!["Storia aziendale", "Clienti"]),
        ("?sort=2".to_owned(), vec!["Clienti", "Sedi"]),
        ("?slug=stori&is_active=0".to_owned(), vec!["Clienti"]),
        (format!("?parent_id={}&title=sed", company.id), vec!["Sedi"]),
    ];
    for (query, expected) in cases {
        assert_eq!(titles(&app, &login, &query).await, expected, "{query}");
        app.get(format!("{LIST}{query}"))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("pagination.total", expected.len());
    }

    Ok(())
}

#[laravel::test]
async fn the_parent_filter_lists_only_articles_with_children(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    Article::compose(article("Contatti", 1)).await?;
    Article::compose(under(&company, "Storia", 0)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("search.fields.0.key", "parent_id")
        .equals(
            "search.fields.0.options",
            json!([{ "value": company.id.to_string(), "label": "Azienda" }]),
        );

    Ok(())
}

#[laravel::test]
async fn each_sortable_column_sorts_both_ways(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    app.travel_to("2026-01-01T00:00:00Z".parse::<Timestamp>()?);
    let first = Article::compose(ArticleInput {
        slug: sent("c-slug"),
        is_active: true,
        ..article("Beta", 5)
    })
    .await?;
    app.travel_to("2026-01-02T00:00:00Z".parse::<Timestamp>()?);
    Article::compose(ArticleInput {
        slug: sent("a-slug"),
        top_menu: Some(false),
        ..article("Gamma", 9)
    })
    .await?;
    app.travel_to("2026-01-03T00:00:00Z".parse::<Timestamp>()?);
    Article::compose(ArticleInput {
        slug: sent("b-slug"),
        ..article("Alfa", 1)
    })
    .await?;
    let mut later = Article::find_or_fail(first.id).await?;
    app.travel_to("2026-01-04T00:00:00Z".parse::<Timestamp>()?);
    laravel::model::update!(later { color: "#ffffff" }).await?;

    // Rows equal on the chosen column keep their id order...
    for (column, ascending, descending) in [
        ("id", ["Beta", "Gamma", "Alfa"], ["Alfa", "Gamma", "Beta"]),
        ("title", ["Alfa", "Beta", "Gamma"], ["Gamma", "Beta", "Alfa"]),
        ("slug", ["Gamma", "Alfa", "Beta"], ["Beta", "Alfa", "Gamma"]),
        ("is_active", ["Gamma", "Alfa", "Beta"], ["Beta", "Gamma", "Alfa"]),
        ("top_menu", ["Gamma", "Beta", "Alfa"], ["Beta", "Alfa", "Gamma"]),
        ("sort", ["Alfa", "Beta", "Gamma"], ["Gamma", "Beta", "Alfa"]),
        ("created_at", ["Beta", "Gamma", "Alfa"], ["Alfa", "Gamma", "Beta"]),
        ("updated_at", ["Gamma", "Alfa", "Beta"], ["Beta", "Alfa", "Gamma"]),
    ] {
        let asc = titles(&app, &login, &format!("?order_by[]={column}&order_type[]=asc")).await;
        assert_eq!(asc, ascending, "{column} asc");

        let desc = titles(&app, &login, &format!("?order_by[]={column}&order_type[]=desc")).await;
        assert_eq!(desc, descending, "{column} desc");
    }

    Ok(())
}

#[laravel::test]
async fn two_columns_order_the_list_together(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    Article::compose(ArticleInput {
        is_active: true,
        ..article("Beta", 0)
    })
    .await?;
    Article::compose(article("Alfa", 0)).await?;
    Article::compose(ArticleInput {
        is_active: true,
        ..article("Alfa attivo", 0)
    })
    .await?;
    Article::compose(article("Zeta", 0)).await?;

    let query = "?order_by[]=is_active&order_type[]=desc&order_by[]=title&order_type[]=asc";

    assert_eq!(
        titles(&app, &login, query).await,
        ["Alfa attivo", "Beta", "Alfa", "Zeta"]
    );
    app.get(format!("{LIST}{query}"))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("columns.5.key", "is_active")
        .equals("columns.5.sortDirection", "desc")
        .equals("columns.5.sortRank", 1)
        .equals("columns.3.key", "title")
        .equals("columns.3.sortDirection", "asc")
        .equals("columns.3.sortRank", 2);

    Ok(())
}

#[laravel::test]
async fn page_and_page_size_come_from_the_query_string(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    for index in 0..12 {
        Article::compose(article(&format!("Pagina {index:02}"), index)).await?;
    }

    assert_eq!(
        titles(&app, &login, "?per_page=5&page=2").await,
        ["Pagina 05", "Pagina 06", "Pagina 07", "Pagina 08", "Pagina 09"]
    );
    app.get(format!("{LIST}?per_page=5&page=3&title=Pagina"))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("pagination.perPage", 5)
        .equals("pagination.currentPage", 3)
        .equals("pagination.from", 11)
        .equals("pagination.to", 12)
        .equals("search.fields.2.key", "title")
        .equals("search.fields.2.value", "Pagina");

    for size in ["7", "1000", "abc"] {
        app.get(format!("{LIST}?per_page={size}"))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("pagination.perPage", 25)
            .has_count("rows", 12);
    }

    Ok(())
}

#[laravel::test]
async fn a_page_past_the_end_leads_to_the_last_page(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    for index in 0..6 {
        Article::compose(article(&format!("Pagina {index}"), index)).await?;
    }

    app.get(format!("{LIST}?per_page=5&page=9"))
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(format!("{LIST}?per_page=5&page=2"));

    Ok(())
}

#[laravel::test]
async fn the_menu_switch_does_not_publish_the_article(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let page = Article::compose(article("Storia", 3)).await?;
    for enabled in [false, true] {
        app.patch(row(page.id))
            .from(LIST)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form([("top_menu", enabled.to_string())])
            .await
            .assert_redirect_to(LIST);
        let saved = Article::find_or_fail(page.id).await?;
        assert_eq!(saved.top_menu, enabled);
        assert!(!saved.is_active);
    }
    Ok(())
}

#[laravel::test]
async fn an_inline_edit_changes_only_its_column(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let parent = Article::compose(article("Azienda", 0)).await?;
    let page = Article::compose(ArticleInput {
        color: sent("#a1b2c3"),
        subtitle: sent("Dal 1950"),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: sent("History"),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..under(&parent, "Storia", 3)
    })
    .await?;
    let stored = async || -> laravel::Result<Value> {
        let saved = Article::find_or_fail(page.id).await?;
        let texts = saved.translations().order_by(ArticleTranslation::locale).get().await?;
        Ok(json!([saved, texts]))
    };
    let mut expected = stored().await?;
    assert_eq!(expected[1].as_array().unwrap().len(), 2);

    for (field, value) in [
        ("sort", json!(7)),
        ("is_active", json!(true)),
        ("top_menu", json!(false)),
    ] {
        app.patch(row(page.id))
            .from(LIST)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .json(json!({ "field": field, "value": value }))
            .await
            .assert_redirect_to(LIST);
        let saved = stored().await?;
        assert_ne!(expected[0][field], value, "{field}");
        expected[0][field] = value;
        expected[0]["updated_at"] = saved[0]["updated_at"].clone();
        assert_eq!(saved, expected, "{field}");
    }

    Ok(())
}

#[laravel::test]
async fn the_switch_publishes_and_unpublishes_an_article_and_the_home_follows(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let home = Article::compose(ArticleInput {
        slug: sent("home"),
        ..article("Benvenuti", 0)
    })
    .await?;
    app.get("/en/").await.assert_inertia().component("ComingSoon");

    app.patch(row(home.id))
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([("is_active", "true")])
        .await
        .assert_redirect_to(LIST);
    assert!(Article::find_or_fail(home.id).await?.is_active);
    app.get("/en/").await.assert_inertia().component("Home");

    app.patch(row(home.id))
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([("is_active", "false")])
        .await
        .assert_redirect_to(LIST)
        .assert_invalid_messages(&[("is_active", "form.homeCannotDeactivate")]);
    assert!(Article::find_or_fail(home.id).await?.is_active);
    app.get("/en/").await.assert_inertia().component("Home");

    Ok(())
}

#[laravel::test]
async fn supported_sort_boundaries_are_saved(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 3)).await?;

    for sort in [0, 1_000_000_000, i32::MAX] {
        app.patch(row(contacts.id))
            .from(LIST)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form([("sort", &sort.to_string())])
            .await
            .assert_redirect_to(LIST);

        assert_eq!(Article::find_or_fail(contacts.id).await?.sort, sort);
    }

    Ok(())
}

#[laravel::test]
async fn invalid_and_out_of_range_sorts_are_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 3)).await?;

    for sort in ["-1", "abc", "1.5", "", "2147483648", "99999999999"] {
        app.patch(row(contacts.id))
            .from(LIST)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form([("sort", sort)])
            .await
            .assert_redirect_to(LIST)
            .assert_invalid_messages(&[("sort", "list.sortInvalid")]);
    }

    assert_eq!(Article::find_or_fail(contacts.id).await?.sort, 3);

    Ok(())
}

#[laravel::test]
async fn deleting_an_article_removes_it(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 0)).await?;

    app.delete(row(contacts.id))
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "dialog.deletedItems", "params": { "count": 1 } }),
        )
        .equals("pagination.total", 0);

    assert!(!exists(contacts.id).await?);

    Ok(())
}

#[laravel::test]
async fn an_article_with_children_is_not_deleted_and_the_admin_user_is_told_why(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    Article::compose(under(&company, "Storia", 0)).await?;

    app.delete(row(company.id))
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "error", "label": "list.hasChildren", "params": { "record": "Azienda" } }),
        );

    assert!(exists(company.id).await?);

    Ok(())
}

#[laravel::test]
async fn deleting_a_selection_removes_every_selected_article(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    let history = Article::compose(under(&company, "Storia", 0)).await?;
    let contacts = Article::compose(article("Contatti", 1)).await?;
    let kept = Article::compose(article("Blog", 2)).await?;

    app.delete(LIST)
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([
            ("ids[]", company.id.to_string()),
            ("ids[]", history.id.to_string()),
            ("ids[]", contacts.id.to_string()),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "dialog.deletedItems", "params": { "count": 3 } }),
        );

    for id in [company.id, history.id, contacts.id] {
        assert!(!exists(id).await?);
    }
    assert!(exists(kept.id).await?);

    Ok(())
}

#[laravel::test]
async fn a_selection_deletes_a_whole_branch_whatever_the_order_of_its_ids(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    let history = Article::compose(under(&company, "Storia", 0)).await?;
    let founders = Article::compose(under(&history, "Fondatori", 0)).await?;

    app.delete(LIST)
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([
            ("ids[]", company.id.to_string()),
            ("ids[]", founders.id.to_string()),
            ("ids[]", history.id.to_string()),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "dialog.deletedItems", "params": { "count": 3 } }),
        );

    for id in [company.id, history.id, founders.id] {
        assert!(!exists(id).await?);
    }

    Ok(())
}

#[laravel::test]
async fn a_repeated_or_already_deleted_id_is_not_reported_as_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 0)).await?;

    app.delete(LIST)
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([
            ("ids[]", contacts.id.to_string()),
            ("ids[]", contacts.id.to_string()),
            ("ids[]", (contacts.id + 1000).to_string()),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "dialog.deletedItems", "params": { "count": 1 } }),
        );

    assert!(!exists(contacts.id).await?);

    Ok(())
}

#[laravel::test]
async fn a_fourth_sort_column_is_ignored(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    Article::compose(article("Alfa", 0)).await?;
    Article::compose(article("Beta", 0)).await?;
    let three = "?order_by[]=is_active&order_by[]=top_menu&order_by[]=sort";

    assert_eq!(titles(&app, &login, three).await, ["Alfa", "Beta"]);
    assert_eq!(
        titles(
            &app,
            &login,
            &format!("{three}&order_by[]=title&order_type[]=asc&order_type[]=asc&order_type[]=asc&order_type[]=desc")
        )
        .await,
        ["Alfa", "Beta"]
    );
    assert_eq!(
        titles(&app, &login, "?order_by[]=is_active&order_by[]=top_menu&order_by[]=title&order_type[]=asc&order_type[]=asc&order_type[]=desc").await,
        ["Beta", "Alfa"]
    );

    Ok(())
}

#[laravel::test]
async fn an_unexpected_failure_leaves_the_other_records_deleted(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let first = Article::compose(article("Alfa", 0)).await?;
    let broken = Article::compose(article("Beta", 1)).await?;
    let last = Article::compose(article("Gamma", 2)).await?;
    db::query!(
        "CREATE FUNCTION refuse_delete() RETURNS trigger AS $$ BEGIN RAISE EXCEPTION 'refused'; END $$ LANGUAGE plpgsql;
         CREATE TRIGGER refuse_delete BEFORE DELETE ON articles FOR EACH ROW WHEN (OLD.sort = 1) EXECUTE FUNCTION refuse_delete();"
    )
    .unprepared()
    .await?;

    app.delete(LIST)
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([
            ("ids[]", first.id.to_string()),
            ("ids[]", broken.id.to_string()),
            ("ids[]", last.id.to_string()),
        ])
        .follow_redirects()
        .await
        .assert_reported::<db::DatabaseError>()
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "error", "label": "dialog.deletedPartially", "params": { "deleted": 2, "failed": 1 } }),
        );

    assert!(!exists(first.id).await?);
    assert!(exists(broken.id).await?);
    assert!(!exists(last.id).await?);

    Ok(())
}

#[laravel::test]
async fn a_selection_only_partly_deletable_reports_both_counts(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    Article::compose(under(&company, "Storia", 0)).await?;
    let contacts = Article::compose(article("Contatti", 1)).await?;

    app.delete(LIST)
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([("ids[]", company.id.to_string()), ("ids[]", contacts.id.to_string())])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "error", "label": "dialog.deletedPartially", "params": { "deleted": 1, "failed": 1 } }),
        );

    assert!(exists(company.id).await?);
    assert!(!exists(contacts.id).await?);

    Ok(())
}

#[laravel::test]
async fn every_write_without_a_valid_csrf_token_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 4)).await?;
    let id = contacts.id.to_string();

    for token in [None, Some("forged")] {
        for request in [
            app.patch(row(contacts.id)).form([("sort", "9")]),
            app.delete(row(contacts.id)),
            app.delete(LIST).form([("ids[]", id.as_str())]),
        ] {
            let request = request
                .with_cookies_from(&login)
                .header("sec-fetch-site", "same-origin");
            let request = match token {
                Some(token) => request.header("X-CSRF-TOKEN", token),
                None => request,
            };
            request.await.assert_forbidden();
        }
    }

    assert_eq!(Article::find_or_fail(contacts.id).await?.sort, 4);

    Ok(())
}

#[laravel::test]
async fn home_is_not_deleted_from_the_list_alone_or_in_a_selection(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let home = Article::compose(ArticleInput {
        is_active: true,
        slug: sent("home"),
        ..article("Home", 0)
    })
    .await?;
    let id = home.id.to_string();

    app.delete(row(home.id))
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .await
        .assert_redirect_to(LIST);
    assert!(exists(home.id).await?);
    app.delete(LIST)
        .from(LIST)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form([("ids[]", id.as_str())])
        .await
        .assert_redirect_to(LIST);
    assert!(exists(home.id).await?);

    Ok(())
}
