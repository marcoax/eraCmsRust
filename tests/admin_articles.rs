use app::models::{AdminUser, Article, ArticleInput};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/articles";
const PASSWORD: &str = "Str0ng!Passw0rd";

async fn logged_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser {
        first_name: "Ada",
        last_name: "Lovelace",
        email: "ada@example.com",
        password: PASSWORD,
    })
    .await?;

    Ok(app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", "ada@example.com"), ("password", PASSWORD)])
        .await)
}

fn article(title: &str, sort: i32) -> ArticleInput {
    ArticleInput {
        title: title.into(),
        sort: Some(sort),
        ..Default::default()
    }
}

fn under(parent: &Article, title: &str, sort: i32) -> ArticleInput {
    ArticleInput {
        parent_id: Some(parent.id),
        ..article(title, sort)
    }
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

async fn titles(app: &Application, login: &TestResponse, query: &str) -> Vec<String> {
    let mut titles = Vec::new();
    app.get(format!("{LIST}{query}"))
        .with_cookies_from(login)
        .await
        .assert_inertia()
        .component("Admin/Articles/Index")
        .satisfies("articles.data", |rows: Vec<Value>| {
            titles = rows
                .iter()
                .map(|row| row["title"].as_str().unwrap().to_owned())
                .collect();
            true
        });
    titles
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
        slug: Some("azienda".into()),
        is_active: true,
        ..article("Azienda", 0)
    })
    .await?;
    let history = Article::compose(under(&company, "Storia", 3)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Articles/Index")
        .has_count("articles.data", 2)
        .equals("articles.total", 2)
        .equals("perPage", 25)
        .first("articles.data", |row| {
            row.equals("id", company.id)
                .equals("parent", Value::Null)
                .equals("title", "Azienda")
                .equals("slug", "azienda")
                .equals("isActive", true)
                .equals("sort", 0)
                .equals("createdAt", "04/03/2026")
                .equals("updatedAt", "04/03/2026")
                .etc()
        })
        .scope("articles.data.1", |row| {
            row.equals("id", history.id)
                .equals("parent", "Azienda")
                .equals("title", "Storia")
                .equals("isActive", false)
                .equals("sort", 3)
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn the_dates_are_shown_in_the_admin_timezone(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    app.travel_to("2026-03-04T23:30:00Z".parse::<Timestamp>()?);
    Article::compose(article("Azienda", 0)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .first("articles.data", |row| {
            row.equals("createdAt", "05/03/2026")
                .equals("updatedAt", "05/03/2026")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn each_row_keeps_its_article_id_when_translation_ids_differ(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let bilingual = Article::compose(ArticleInput {
        secondary: Some(app::models::ArticleTextInput {
            title: Some("Chi siamo".into()),
            ..Default::default()
        }),
        ..article("About us", 0)
    })
    .await?;
    let contacts = Article::compose(article("Contacts", 1)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .scope("articles.data.0", |row| {
            row.equals("id", bilingual.id).equals("title", "About us").etc()
        })
        .scope("articles.data.1", |row| {
            row.equals("id", contacts.id).equals("title", "Contacts").etc()
        });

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
        .equals("articles.total", 28)
        .equals("articles.last_page", 2)
        .equals("sorts", json!([]));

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
        slug: Some("storie-di-clienti".into()),
        ..article("Clienti", 2)
    })
    .await?;

    let cases = [
        (format!("?parent_id={}", company.id), vec!["Storia aziendale", "Sedi"]),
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
            .equals("articles.total", expected.len());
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
        .equals("parents", json!([{ "value": company.id, "label": "Azienda" }]));

    Ok(())
}

#[laravel::test]
async fn each_sortable_column_sorts_both_ways(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    app.travel_to("2026-01-01T00:00:00Z".parse::<Timestamp>()?);
    let first = Article::compose(ArticleInput {
        slug: Some("c-slug".into()),
        is_active: true,
        ..article("Beta", 5)
    })
    .await?;
    app.travel_to("2026-01-02T00:00:00Z".parse::<Timestamp>()?);
    Article::compose(ArticleInput {
        slug: Some("a-slug".into()),
        ..article("Gamma", 9)
    })
    .await?;
    app.travel_to("2026-01-03T00:00:00Z".parse::<Timestamp>()?);
    Article::compose(ArticleInput {
        slug: Some("b-slug".into()),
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
        .equals(
            "sorts",
            json!([{ "key": "is_active", "direction": "desc" }, { "key": "title", "direction": "asc" }]),
        );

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
        .equals("perPage", 5)
        .equals("articles.current_page", 3)
        .equals("articles.from", 11)
        .equals("articles.to", 12)
        .equals("filters.title", "Pagina");

    for size in ["7", "1000", "abc"] {
        app.get(format!("{LIST}?per_page={size}"))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("perPage", 25)
            .has_count("articles.data", 12);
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
async fn the_switch_publishes_and_unpublishes_an_article_and_the_home_follows(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let home = Article::compose(ArticleInput {
        slug: Some("home".into()),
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
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.dataUpdated", "params": {} }),
        );
    assert!(!Article::find_or_fail(home.id).await?.is_active);
    app.get("/en/").await.assert_inertia().component("ComingSoon");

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
        .equals("articles.total", 0);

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
async fn the_dashboard_receives_the_number_of_articles_and_the_list_address(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    Article::factory().count(3).create().await?;

    app.get("/admin-era")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("articleCount", 3)
        .equals("adminArticlesUrl", format!("{}{LIST}", laravel::config().app.url));

    Ok(())
}
