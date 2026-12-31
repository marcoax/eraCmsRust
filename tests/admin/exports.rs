//! The download of an admin list, as CSV and as an Excel workbook.

use std::io::Cursor;

use app::admin_list::{ActionAvailability, Actions, ListSection, today};
use app::config::admin_list::{ARTICLES, NEWS, SETTINGS};
use app::models::{
    Article, ArticleInput, ArticleTextInput, Example, ExampleInput, News, NewsTranslation, Product, ProductTranslation,
    Setting,
};
use app::testing::list_filter;
use calamine::{Data, Reader, Xlsx};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::validation::Sometimes::Present;
use serde_json::{Value, json};

use crate::common::{absolute, at, logged_in, login, primary_italian};

const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
/// The places of the title and the sort among the columns of Articles.
const TITLE: usize = 3;
const SORT: usize = 7;

fn export(section: &str, format: &str) -> String {
    format!("/admin-era/exportlist/{section}/{format}")
}

async fn download(app: &Application, session: &TestResponse, url: &str) -> TestResponse {
    let response = app.get(url).with_cookies_from(session).await;
    response.assert_ok();
    response
}

/// The text of the CSV file, without the byte order mark it must start with.
fn csv_text(response: &TestResponse) -> String {
    let text = String::from_utf8(response.bytes().to_vec()).expect("UTF-8");
    text.strip_prefix('\u{feff}').expect("a byte order mark").to_owned()
}

/// One column of the CSV file, without its heading.
async fn csv_column(app: &Application, session: &TestResponse, url: &str, column: usize) -> Vec<String> {
    let text = csv_text(&download(app, session, url).await);
    csv::Reader::from_reader(text.as_bytes())
        .records()
        .map(|record| record.unwrap()[column].to_owned())
        .collect()
}

/// The cells of the workbook's only sheet, which holds no formula.
fn workbook_rows(response: &TestResponse) -> Vec<Vec<Data>> {
    let mut workbook = Xlsx::new(Cursor::new(response.bytes().to_vec())).expect("a workbook");
    let sheets = workbook.sheet_names();
    assert_eq!(sheets.len(), 1);
    assert!(workbook.worksheet_formula(&sheets[0]).unwrap().is_empty());
    let range = workbook.worksheet_range(&sheets[0]).unwrap();
    range.rows().map(<[Data]>::to_vec).collect()
}

fn text(value: &str) -> Data {
    Data::String(value.into())
}

fn number(value: u64) -> Data {
    Data::Float(value as f64)
}

async fn news(title: &str, description: Option<&str>) -> laravel::Result<News> {
    let news = create!(News {
        published_at: Some(date(2026, 12, 31)),
        sort: Some(10),
        created_at: at("2026-12-31T13:05:00Z"),
    })
    .await?;
    create!(NewsTranslation {
        news_id: news.id,
        locale: "en",
        title: title,
        slug: format!("news-{}", news.id),
        description: description.map(str::to_owned),
    })
    .await?;
    Ok(news)
}

async fn product(code: Option<&str>, title: &str) -> laravel::Result<Product> {
    let product = create!(Product {
        code: code.map(str::to_owned),
        sort: Some(1)
    })
    .await?;
    create!(ProductTranslation {
        product_id: product.id,
        locale: "en",
        title: title,
        slug: format!("product-{}", product.id),
    })
    .await?;
    Ok(product)
}

async fn article(title: &str, sort: i32) -> laravel::Result<Article> {
    Article::compose(ArticleInput {
        title: Some(title.into()),
        sort: Some(sort),
        ..Default::default()
    })
    .await
}

#[laravel::test]
async fn each_list_offers_both_formats(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    for section in ["articles", "news", "products", "examples"] {
        app.get(format!("/admin-era/list/{section}"))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("actions.0.key", "export")
            .equals("actions.0.mode", "menu")
            .equals(
                "actions.0.options",
                json!([
                    { "key": "csv", "label": "list.exportCsv", "url": absolute(&export(section, "csv")) },
                    { "key": "xlsx", "label": "list.exportXlsx", "url": absolute(&export(section, "xlsx")) },
                ]),
            );
    }
    Ok(())
}

#[laravel::test]
async fn news_download_with_their_columns_types_dates_and_file_name(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let full = news("Big, \"new\" launch", Some("<p>Text &amp; more</p>")).await?;
    let blank = create!(News {
        created_at: at("2026-07-01T22:30:00Z")
    })
    .await?;
    create!(NewsTranslation {
        news_id: blank.id,
        locale: "en",
        title: "Blank"
    })
    .await?;

    let csv = download(&app, &session, &export("news", "csv")).await;
    assert_eq!(csv.header("content-type"), Some("text/csv"));
    csv.assert_download(&format!("news-{}.csv", today()?));
    assert_eq!(
        csv_text(&csv),
        format!(
            concat!(
                "\"id\",\"published_at\",\"Title\",\"Description\",\"Slug\",\"Sort\",\"created_at\"\n",
                "\"{full}\",\"2026-12-31 00:00:00\",\"Big, \"\"new\"\" launch\",\"<p>Text &amp; more</p>\",",
                "\"news-{full}\",\"10\",\"2026-12-31 14:05:00\"\n",
                "\"{blank}\",\"\",\"Blank\",\"\",\"\",\"\",\"2026-07-02 00:30:00\"\n",
            ),
            full = full.id,
            blank = blank.id,
        )
    );

    let xlsx = download(&app, &session, &export("news", "xlsx")).await;
    assert_eq!(xlsx.header("content-type"), Some(XLSX));
    xlsx.assert_download(&format!("news-{}.xlsx", today()?));
    assert_eq!(
        workbook_rows(&xlsx),
        [
            [
                "id",
                "published_at",
                "Title",
                "Description",
                "Slug",
                "Sort",
                "created_at"
            ]
            .map(text)
            .to_vec(),
            vec![
                number(full.id),
                text("2026-12-31 00:00:00"),
                text("Big, \"new\" launch"),
                text("<p>Text &amp; more</p>"),
                text(&format!("news-{}", full.id)),
                text("10"),
                text("2026-12-31 14:05:00"),
            ],
            vec![
                number(blank.id),
                Data::Empty,
                text("Blank"),
                Data::Empty,
                Data::Empty,
                Data::Empty,
                text("2026-07-02 00:30:00"),
            ],
        ]
    );
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn articles_download_with_their_parent_in_the_primary_locale(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    let english = |title: &str| {
        Some(
            [(
                "en".into(),
                ArticleTextInput {
                    title: Present(Some(title.into())),
                    ..Default::default()
                },
            )]
            .into(),
        )
    };
    let parent = Article::compose(ArticleInput {
        title: Some("Azienda".into()),
        sort: Some(1),
        secondary: english("Company"),
        ..Default::default()
    })
    .await?;
    let child = Article::compose(ArticleInput {
        parent_id: Some(parent.id),
        title: Some("Storia".into()),
        sort: Some(2),
        secondary: english("History"),
        ..Default::default()
    })
    .await?;

    let xlsx = download(&app, &session, &export("articles", "xlsx")).await;
    xlsx.assert_download(&format!("articles-{}.xlsx", today()?));
    assert_eq!(
        workbook_rows(&xlsx),
        [
            ["id", "parent", "Title", "Slug", "Sort"].map(text).to_vec(),
            vec![
                number(parent.id),
                Data::Empty,
                text("Azienda"),
                text("azienda"),
                text("1")
            ],
            vec![
                number(child.id),
                text("Azienda"),
                text("Storia"),
                text("storia"),
                text("2")
            ],
        ]
    );
    Ok(())
}

#[laravel::test]
async fn products_and_examples_download_with_their_columns(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    let product = product(Some("0042"), "Kit").await?;
    let example = Example::save_form(
        None,
        ExampleInput {
            title: Some("Sample".into()),
            article_2_id: Some(article("Page", 1).await?.id),
            sort: Some(3),
            ..Default::default()
        },
    )
    .await?;

    let products = download(&app, &session, &export("products", "xlsx")).await;
    assert_eq!(
        workbook_rows(&products),
        [
            ["Code", "id", "Title"].map(text).to_vec(),
            vec![text("0042"), number(product.id), text("Kit")],
        ]
    );
    let examples = download(&app, &session, &export("examples", "xlsx")).await;
    assert_eq!(
        workbook_rows(&examples),
        [
            ["id", "Title", "Slug", "Sort"].map(text).to_vec(),
            vec![number(example.id), text("Sample"), text("sample"), text("3")],
        ]
    );
    Ok(())
}

#[laravel::test]
async fn a_download_follows_the_filters_and_the_sort_but_not_the_paging(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    for sort in 1..=30 {
        article(&format!("Match {sort:02}"), sort).await?;
    }
    article("Other", 31).await?;

    let query = "title=Match&order_by[]=title&order_type[]=desc&per_page=25&page=2";
    let expected: Vec<_> = (1..=30).rev().map(|sort| format!("Match {sort:02}")).collect();
    let url = format!("{}?{query}", export("articles", "csv"));
    assert_eq!(csv_column(&app, &session, &url, 2).await, expected);

    let url = format!("{}?{query}", export("articles", "xlsx"));
    let rows = workbook_rows(&download(&app, &session, &url).await);
    let titles: Vec<_> = rows[1..].iter().map(|row| row[2].to_string()).collect();
    assert_eq!(titles, expected);
    Ok(())
}

fn title_for_su_only() -> Application {
    const RESTRICTED: &[&ListSection] = &[&ListSection {
        columns: &[ARTICLES.columns[TITLE].roles(&["su"]), ARTICLES.columns[SORT]],
        search: &[{
            let mut title = list_filter(&ARTICLES, "title");
            title.roles = &["su"];
            title
        }],
        ..ARTICLES
    }];
    app::testing::with_sections(RESTRICTED).create()
}

#[laravel::test(app = title_for_su_only)]
async fn a_download_ignores_the_filters_and_sorts_closed_to_the_role(app: Application) -> laravel::Result<()> {
    for (title, sort) in [("Beta", 1), ("Alfa", 2), ("Alfa bis", 3)] {
        article(title, sort).await?;
    }
    let url = format!(
        "{}?title=Alfa&order_by[]=title&order_type[]=desc",
        export("articles", "csv")
    );

    let su = login(&app, "su").await?;
    assert_eq!(csv_column(&app, &su, &url, 2).await, ["Alfa bis", "Alfa"]);
    let admin = login(&app, "admin").await?;
    assert_eq!(csv_column(&app, &admin, &url, 2).await, ["Beta", "Alfa", "Alfa bis"]);
    Ok(())
}

#[laravel::test]
async fn a_text_like_a_formula_stays_a_text(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    let titles = ["=1+1", "+1", "-1", "@SUM(A1)", "1=1", "'quoted"];
    for (index, title) in titles.iter().enumerate() {
        product(Some(&format!("={index}")), title).await?;
    }

    let url = export("products", "csv");
    assert_eq!(
        csv_column(&app, &session, &url, 2).await,
        ["'=1+1", "'+1", "'-1", "'@SUM(A1)", "1=1", "'quoted"]
    );
    assert_eq!(
        csv_column(&app, &session, &url, 0).await,
        ["'=0", "'=1", "'=2", "'=3", "'=4", "'=5"]
    );

    let rows = workbook_rows(&download(&app, &session, &export("products", "xlsx")).await);
    let shown: Vec<_> = rows[1..].iter().map(|row| row[2].clone()).collect();
    assert_eq!(shown, titles.map(text));
    Ok(())
}

#[laravel::test]
async fn a_text_too_long_for_an_excel_cell_is_cut_only_there(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    // Each emoji takes two of the 32,767 UTF-16 units of a cell, so the last one that would start inside is left out.
    let long = "😀".repeat(20_000);
    news("Long", Some(&long)).await?;

    assert_eq!(
        csv_column(&app, &session, &export("news", "csv"), 3).await,
        [long.as_str()]
    );
    let rows = workbook_rows(&download(&app, &session, &export("news", "xlsx")).await);
    assert_eq!(rows[1][3], text(&"😀".repeat(16_383)));
    Ok(())
}

#[laravel::test]
async fn an_unknown_format_is_not_found(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    for format in ["pdf", "xls", "CSV"] {
        app.get(export("news", format))
            .with_cookies_from(&session)
            .await
            .assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn a_guest_and_a_closed_section_download_nothing(app: Application) -> laravel::Result<()> {
    for format in ["csv", "xlsx"] {
        app.get(export("news", format))
            .await
            .assert_redirect_to("/admin-era/login");
    }

    // Examples are for `su` only: the request goes where that of the list does.
    let session = login(&app, "admin").await?;
    app.get(export("examples", "csv"))
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin-era");
    Ok(())
}

fn limited_exports() -> Application {
    use ActionAvailability::{Disabled, Enabled, WithRoles};
    const LIMITED: &[&ListSection] = &[
        &ListSection {
            actions: Actions {
                export: Disabled,
                ..ARTICLES.actions
            },
            ..ARTICLES
        },
        &ListSection {
            actions: Actions {
                export: WithRoles(&["admin"]),
                ..NEWS.actions
            },
            ..NEWS
        },
        // It declares no export columns.
        &ListSection {
            actions: Actions {
                export: Enabled,
                ..SETTINGS.actions
            },
            ..SETTINGS
        },
    ];
    app::testing::with_sections(LIMITED).create()
}

#[laravel::test(app = limited_exports)]
async fn a_section_without_export_neither_offers_nor_allows_it(app: Application) -> laravel::Result<()> {
    Setting::factory().create().await?;
    let user = login(&app, "user").await?;
    let su = login(&app, "su").await?;
    for (session, section) in [(&su, "articles"), (&user, "news"), (&su, "settings")] {
        app.get(format!("/admin-era/list/{section}"))
            .with_cookies_from(session)
            .await
            .assert_inertia()
            .satisfies("actions", |actions: Vec<Value>| {
                actions.iter().all(|action| action["key"] != "export")
            });
        app.get(export(section, "csv"))
            .with_cookies_from(session)
            .await
            .assert_forbidden();
    }

    let admin = login(&app, "admin").await?;
    download(&app, &admin, &export("news", "csv")).await;
    Ok(())
}
