//! The one list every Admin Section is drawn with, from its entry in the central list configuration, exercised for
//! each section. `articles.rs` covers the Articles list in depth.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::{self, absolute, authenticated, logged_in, primary_italian};
use app::models::{
    Article, ArticleInput, ArticleTextInput, ArticleTranslation, Example, ExampleInput, ExampleTextInput, sent,
};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::date};
use laravel::validation::Sometimes::Present;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";

#[derive(Clone, Copy)]
enum Section {
    Articles,
    Examples,
}

const SECTIONS: [Section; 2] = [Section::Articles, Section::Examples];

impl Section {
    fn name(self) -> &'static str {
        match self {
            Self::Articles => "articles",
            Self::Examples => "examples",
        }
    }

    fn list(self) -> String {
        format!("/admin-era/list/{}", self.name())
    }

    fn row(self, id: u64) -> String {
        format!("{}/{id}", self.list())
    }

    fn edit(self, id: u64) -> String {
        format!("/admin-era/edit/{}/{id}", self.name())
    }

    async fn create(self, title: &str, sort: i32) -> laravel::Result<u64> {
        Ok(match self {
            Self::Articles => {
                Article::compose(ArticleInput {
                    title: Some(title.into()),
                    sort: Some(sort),
                    ..Default::default()
                })
                .await?
                .id
            }
            Self::Examples => {
                let article = Article::factory().create().await?;
                Example::save_form(
                    None,
                    ExampleInput {
                        title: Some(title.into()),
                        article_2_id: Some(article.id),
                        sort: Some(sort),
                        ..Default::default()
                    },
                )
                .await?
                .id
            }
        })
    }

    async fn exists(self, id: u64) -> laravel::Result<bool> {
        Ok(match self {
            Self::Articles => Article::find(id).await?.is_some(),
            Self::Examples => Example::find(id).await?.is_some(),
        })
    }
}

/// The row labels of the list at `url`.
async fn labels(app: &Application, login: &TestResponse, url: &str) -> Vec<String> {
    let page = app.get(url).with_cookies_from(login).await.assert_inertia();
    page.component("Admin/List");

    page.prop("rows")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|row| row["label"].as_str().unwrap().to_owned())
        .collect()
}

fn keys(values: &Value) -> Vec<&str> {
    values
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value["key"].as_str().unwrap())
        .collect()
}

/// Uploads a 640×480 PNG `name`.png to the image field of `section`, answering with its media id.
async fn upload_image(app: &Application, login: &TestResponse, section: Section, name: &str) -> u64 {
    common::upload_media(
        app,
        login,
        &format!("/admin-era/media/{}/image_media_id", section.name()),
        Attachment::fake_image(format!("{name}.png"), 640, 480),
    )
    .await
}

/// The image cell of `name`.png, uploaded to `section` as media `id`.
fn image_cell(section: Section, name: &str, id: u64) -> Value {
    json!({
        "thumbnail": absolute(&format!("/media/images/cache/{}/{name}.png-{id}-admin.jpg", section.name())),
        "url": absolute(&format!("/media/images/{}/{name}.png", section.name())),
    })
}

/// An Example carrying a value in every column of the list, as the Examples factory builds it.
async fn full_example(title: &str, image: Option<u64>) -> laravel::Result<Example> {
    let article = Article::compose(ArticleInput {
        title: Some(format!("{title} articolo")),
        ..Default::default()
    })
    .await?;
    let second = Article::compose(ArticleInput {
        title: Some(format!("{title} articolo 2")),
        ..Default::default()
    })
    .await?;

    create!(Example::factory() {
        date: date(2026, 5, 17),
        color: "#ff8800",
        image_media_id: image,
        article_id: article.id,
        article_2_id: second.id,
        sort: 3,
    })
    .await
}

#[laravel::test]
async fn the_examples_list_is_drawn_from_its_configuration_entry(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    app.travel_to("2026-03-04T10:00:00Z".parse::<Timestamp>()?);
    let image = upload_image(&app, &login, Section::Examples, "foto").await;
    let example = full_example("Pieno", Some(image)).await?;
    let empty = Example::factory().create().await?;
    let full_title = example.translation.title.clone();
    let empty_title = empty.translation.title.clone();

    let page = app
        .get(format!("{}?order_by[]=id&order_type[]=asc", Section::Examples.list()))
        .with_cookies_from(&login)
        .await
        .assert_inertia();

    page.component("Admin/List")
        .equals("section", json!({ "key": "examples", "label": "section.examples" }))
        .equals("selectable", true)
        .equals("columns.4.type", "image")
        .equals("columns.4.mobile", "media")
        .equals("columns.7.type", "boolean")
        .equals("columns.8.type", "editable")
        .equals("columns.8.mobile", "hidden")
        .equals("columns.10.class", "w-3/12")
        .equals("customTitles", json!([full_title, empty_title]))
        .equals(
            "rows.0.cells",
            json!([
                { "column": "id", "value": example.id, "edit": null },
                { "column": "date", "value": "17/05/2026", "edit": null },
                { "column": "article", "value": "Pieno articolo", "edit": null },
                { "column": "article_2", "value": "Pieno articolo 2", "edit": null },
                { "column": "image", "value": image_cell(Section::Examples, "foto", image), "edit": null },
                { "column": "title", "value": full_title, "edit": null },
                { "column": "slug", "value": example.translation.slug, "edit": null },
                { "column": "is_active", "value": example.is_active, "edit": null },
                { "column": "sort", "value": 3, "edit": { "url": absolute(&Section::Examples.row(example.id)), "field": "sort" } },
                { "column": "readonly", "value": full_title, "edit": null, "field": "title", "model": "Example" },
                {
                    "column": "custom",
                    "value": full_title,
                    "edit": null,
                    "field": "title",
                    "model": "Example",
                },
                { "column": "color", "value": "#ff8800", "edit": null },
                { "column": "created_at", "value": "04/03/2026", "edit": null },
                { "column": "updated_at", "value": "04/03/2026", "edit": null },
            ]),
        )
        .equals("rows.1.cells.1.value", Value::Null)
        .equals("rows.1.cells.2.value", Value::Null)
        .equals("rows.1.cells.3.value", Value::Null)
        .equals("rows.1.cells.4.value", Value::Null)
        .equals("rows.1.cells.10.value", empty_title)
        .equals("rows.1.cells.11.value", Value::Null)
        .equals(
            "actions",
            json!([
                { "key": "export", "label": "list.export", "icon": "fa-file-excel", "mode": "menu", "url": null, "method": "GET", "options": [
                    { "key": "csv", "label": "list.exportCsv", "url": absolute("/admin-era/exportlist/examples/csv") },
                    { "key": "xlsx", "label": "list.exportXlsx", "url": absolute("/admin-era/exportlist/examples/xlsx") },
                ] },
                { "key": "create", "label": "list.new", "icon": "fa-plus", "mode": "link", "url": absolute("/admin-era/create/examples"), "method": "GET" },
            ]),
        )
        .equals(
            "rows.0.actions",
            json!([
                { "key": "edit", "label": "list.edit", "icon": "fa-edit", "mode": "link", "url": absolute(&Section::Examples.edit(example.id)), "method": "GET" },
                { "key": "view", "label": "list.view", "icon": "fa-eye", "mode": "link", "url": null, "method": "GET" },
                { "key": "copy", "label": "list.copy", "icon": "fa-copy", "mode": "link", "url": null, "method": "POST" },
                { "key": "delete", "label": "list.delete", "icon": "fa-trash", "mode": "link", "url": absolute(&Section::Examples.row(example.id)), "method": "DELETE" },
            ]),
        );
    assert_eq!(
        keys(page.prop("columns").unwrap()),
        [
            "id",
            "date",
            "article",
            "article_2",
            "image",
            "title",
            "slug",
            "is_active",
            "sort",
            "readonly",
            "custom",
            "color",
            "created_at",
            "updated_at",
        ]
    );
    assert_eq!(
        keys(page.prop("search.fields").unwrap()),
        [
            "article_id",
            "article_2_id",
            "from_date",
            "to_date",
            "title",
            "slug",
            "sort"
        ]
    );

    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn custom_titles_follow_the_primary_locale_whoever_is_looking(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::factory().create().await?;
    for (italian, english) in [("Uno", Some("One")), ("Due", Some("Two")), ("Tre", None)] {
        Example::save_form(
            None,
            ExampleInput {
                title: Some(italian.into()),
                article_2_id: Some(article.id),
                secondary: english.map(|title| {
                    [(
                        "en".into(),
                        ExampleTextInput {
                            title: Present(Some(title.into())),
                            ..Default::default()
                        },
                    )]
                    .into()
                }),
                ..Default::default()
            },
        )
        .await?;
    }

    app.get(format!("{}?title=Uno", Section::Examples.list()))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .has_count("rows", 1)
        .equals("rows.0.cells.5.value", "Uno")
        .equals("customTitles", json!(["Uno", "Due", "Tre"]));

    Ok(())
}

#[laravel::test]
async fn the_examples_list_leaves_the_related_title_empty_if_its_primary_translation_is_missing(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let related = Article::compose(ArticleInput {
        title: Some("Primary title".into()),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Titolo secondario".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    })
    .await?;
    let example = create!(Example::factory() { article_id: related.id, article_2_id: related.id }).await?;
    let list = Section::Examples.list();
    app.get(&list)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("rows.0.cells.2.value", "Primary title")
        .equals("rows.0.cells.3.value", "Primary title");

    // Simulate content saved before the website's Primary Locale changed.
    ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.eq(related.id) & ArticleTranslation::locale.eq("en"))
        .delete()
        .await?;

    app.get(&list)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("rows.0.id", example.id)
        .equals("rows.0.cells.2.value", Value::Null)
        .equals("rows.0.cells.3.value", Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_examples_list_orders_by_its_new_columns_with_the_id_as_tie_breaker(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let list = Section::Examples.list();
    app.travel_to("2026-03-05T10:00:00Z".parse::<Timestamp>()?);
    let first = create!(Example::factory() { date: date(2026, 5, 1), color: "#000000" }).await?;
    app.travel_to("2026-03-04T10:00:00Z".parse::<Timestamp>()?);
    let mut second = create!(Example::factory() { date: date(2026, 4, 1), color: "#ffffff" }).await?;
    let third = create!(Example::factory() { date: date(2026, 5, 1), color: "#000000" }).await?;
    app.travel_to("2026-03-06T10:00:00Z".parse::<Timestamp>()?);
    update!(second { sort: 11 }).await?;
    let title = |example: &Example| example.translation.title.clone();
    let mut by_title = [&first, &second, &third];
    by_title.sort_by_key(|example| (title(example), example.id));
    let by_title: Vec<String> = by_title.into_iter().map(title).collect();

    for (key, ascending) in [
        ("date", vec![title(&second), title(&first), title(&third)]),
        ("color", vec![title(&first), title(&third), title(&second)]),
        ("created_at", vec![title(&second), title(&third), title(&first)]),
        ("updated_at", vec![title(&third), title(&first), title(&second)]),
        ("readonly", by_title.clone()),
        ("custom", by_title.clone()),
    ] {
        let shown = labels(&app, &login, &format!("{list}?order_by[]={key}&order_type[]=asc")).await;
        assert_eq!(shown, ascending, "{key} asc");
    }
    let by_date_desc = labels(&app, &login, &format!("{list}?order_by[]=date&order_type[]=desc")).await;
    assert_eq!(
        by_date_desc,
        [title(&first), title(&third), title(&second)],
        "date desc keeps the id order"
    );

    Ok(())
}

#[laravel::test]
async fn a_page_of_examples_reads_the_same_number_of_queries_whatever_its_rows(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let queries = Arc::new(AtomicUsize::new(0));
    let article_queries = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&queries);
    let article_counter = Arc::clone(&article_queries);
    db::listen(move |query| {
        counter.fetch_add(1, Ordering::SeqCst);
        if query.sql.contains("\"articles\"") || query.sql.contains("\"article_translations\"") {
            article_counter.fetch_add(1, Ordering::SeqCst);
        }
    });
    let count_list = async || {
        queries.store(0, Ordering::SeqCst);
        article_queries.store(0, Ordering::SeqCst);
        app.get(Section::Examples.list())
            .with_cookies_from(&login)
            .await
            .assert_ok();
        assert_eq!(article_queries.load(Ordering::SeqCst), 1);
        queries.load(Ordering::SeqCst)
    };

    let image = upload_image(&app, &login, Section::Examples, "uno").await;
    full_example("Uno", Some(image)).await?;
    let one_row = count_list().await;
    for name in ["due", "tre", "quattro"] {
        let image = upload_image(&app, &login, Section::Examples, name).await;
        full_example(name, Some(image)).await?;
    }
    let four_rows = count_list().await;

    assert!(one_row > 0, "the listener sees the list's queries");
    assert_eq!(four_rows, one_row);

    Ok(())
}

#[laravel::test]
async fn the_articles_list_shows_the_image_thumbnail_after_the_id(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let image = upload_image(&app, &login, Section::Articles, "copertina").await;
    let with_image = Article::compose(ArticleInput {
        title: Some("Con immagine".into()),
        image_media_id: Some(image),
        sort: Some(0),
        ..Default::default()
    })
    .await?;
    Section::Articles.create("Senza immagine", 1).await?;

    let page = app
        .get(Section::Articles.list())
        .with_cookies_from(&login)
        .await
        .assert_inertia();

    page.equals("columns.1.key", "image")
        .equals("columns.1.type", "image")
        .equals("columns.1.label", "column.image")
        .equals("columns.1.mobile", "media")
        .equals("columns.1.orderable", false)
        .equals("rows.0.id", with_image.id)
        .equals(
            "rows.0.cells.1",
            json!({ "column": "image", "value": image_cell(Section::Articles, "copertina", image), "edit": null }),
        )
        .equals(
            "rows.1.cells.1",
            json!({ "column": "image", "value": null, "edit": null }),
        );

    Ok(())
}

#[laravel::test]
async fn the_examples_list_follows_a_replaced_image_and_keeps_its_shared_titles(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("media")?;
    let login = logged_in(&app).await?;
    let first = upload_image(&app, &login, Section::Examples, "prima").await;
    let second = upload_image(&app, &login, Section::Examples, "seconda").await;
    let crop = upload_image(&app, &login, Section::Examples, "ritaglio").await;
    let mut example = full_example("Pieno", Some(first)).await?;
    update!(example {
        image_crop_media_id: Some(crop)
    })
    .await?;
    let title = example.translation.title.clone();

    for (image, shown) in [
        (Some(first), image_cell(Section::Examples, "prima", first)),
        (Some(second), image_cell(Section::Examples, "seconda", second)),
        (None, Value::Null),
    ] {
        update!(example { image_media_id: image }).await?;
        app.get(Section::Examples.list())
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("rows.0.cells.4.value", shown)
            .equals("rows.0.cells.2.value", "Pieno articolo")
            .equals("rows.0.cells.3.value", "Pieno articolo 2")
            .equals("customTitles", json!([title]));
    }

    Ok(())
}

#[laravel::test]
async fn the_examples_list_reads_by_title_then_sort_then_id_and_filters_by_title_and_slug(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let list = Section::Examples.list();
    for (title, sort) in [("Gamma", 0), ("Alfa", 2), ("Beta", 1), ("Alfa", 1), ("Alfa", 1)] {
        Section::Examples.create(title, sort).await?;
    }

    let page = app.get(&list).with_cookies_from(&login).await.assert_inertia();
    let rows = page.prop("rows").and_then(Value::as_array).unwrap();
    let order: Vec<(String, i64, u64)> = rows
        .iter()
        .map(|row| {
            (
                row["label"].as_str().unwrap().to_owned(),
                row["cells"][8]["value"].as_i64().unwrap(),
                row["id"].as_u64().unwrap(),
            )
        })
        .collect();
    let mut expected = order.clone();
    expected.sort_by(|first, second| (&first.0, first.1, first.2).cmp(&(&second.0, second.1, second.2)));
    assert_eq!(order, expected);
    assert_eq!(order[0].0, "Alfa");
    assert!(order[0].2 < order[1].2, "equal title and sort keep the id order");

    assert_eq!(labels(&app, &login, &format!("{list}?title=AMM")).await, ["Gamma"]);
    assert_eq!(labels(&app, &login, &format!("{list}?slug=bet")).await, ["Beta"]);

    let article = Article::factory().create().await?;
    Example::save_form(
        None,
        ExampleInput {
            title: Some("Zeta".into()),
            article_2_id: Some(article.id),
            slug: sent("aaa"),
            ..Default::default()
        },
    )
    .await?;
    let sorted_by_slug = labels(&app, &login, &format!("{list}?order_by[]=slug&order_type[]=asc")).await;
    assert_eq!(sorted_by_slug.first().map(String::as_str), Some("Zeta"));

    Ok(())
}

#[laravel::test]
async fn examples_filter_each_relation_exact_sort_and_inclusive_calendar_dates(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let list = Section::Examples.list();
    let first = Section::Articles.create("First", 1).await?;
    let second = Section::Articles.create("Second", 2).await?;
    for (title, day, sort, article_id, article_2_id) in [
        ("Alpha", "01-05-2026", 12, first, second),
        ("Beta", "02-05-2026", 2, second, first),
        ("Gamma", "03-05-2026", 20, first, second),
    ] {
        Example::save_form(
            None,
            ExampleInput {
                date: sent(day),
                sort: Some(sort),
                article_id: Some(article_id),
                article_2_id: Some(article_2_id),
                ..ExampleInput::titled(title)
            },
        )
        .await?;
    }
    for (query, expected) in [
        (format!("article_id={first}"), vec!["Alpha", "Gamma"]),
        (format!("article_2_id={first}"), vec!["Beta"]),
        ("sort=2".into(), vec!["Beta"]),
        ("from_date=2026-05-02".into(), vec!["Beta", "Gamma"]),
        ("to_date=2026-05-02".into(), vec!["Alpha", "Beta"]),
        ("from_date=2026-05-02&to_date=2026-05-02".into(), vec!["Beta"]),
        (
            "from_date=2026-02-30&to_date=2026-05-02&sort=x&article_id=bogus&article_3_id=1".into(),
            vec!["Alpha", "Beta"],
        ),
    ] {
        assert_eq!(
            labels(&app, &login, &format!("{list}?{query}")).await,
            expected,
            "{query}"
        );
    }
    let query = format!("?article_id={second}&article_2_id={first}&from_date=2026-05-02&sort=2");
    let page = app
        .get(format!("{list}{query}"))
        .with_cookies_from(&login)
        .await
        .assert_inertia();
    let edit = format!(
        "{}{query}",
        page.prop("rows.0.actions.0.url").unwrap().as_str().unwrap()
    );
    authenticated(app.put(&edit), &login)
        .from(&edit)
        .form([
            ("title", "Beta updated".into()),
            ("secondary[it][title]", "Beta aggiornato".into()),
            ("is_active", "1".into()),
            ("article_id", second.to_string()),
            ("article_2_id", first.to_string()),
            ("date", "02-05-2026".into()),
            ("sort", "2".into()),
        ])
        .await
        .assert_redirect_to(&edit);
    let form = app.get(&edit).with_cookies_from(&login).await.assert_inertia();
    let back = form.prop("listUrl").unwrap().as_str().unwrap();
    assert_eq!(back, absolute(&format!("{list}{query}")));
    app.get(back)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("rows.0.label", "Beta updated")
        .equals("search.activeCount", 4)
        .equals(
            "search.fields.1.options",
            json!([{"value":first.to_string(),"label":"First"}]),
        )
        .equals("search.fields.2.value", "2026-05-02");
    Ok(())
}

#[laravel::test]
async fn example_suggestions_are_bounded_primary_titles_for_a_declared_admin_filter(
    app: Application,
) -> laravel::Result<()> {
    let url = "/admin-era/list/examples/suggest/article_2_id";
    app.get(format!("{url}?term=needle")).await.assert_redirect_to(LOGIN);
    let login = logged_in(&app).await?;
    let article = Article::compose(ArticleInput {
        title: Some("A Needle".into()),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Ago".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    })
    .await?;
    app.get(Section::Examples.list())
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals(
            "search.fields.0.options",
            json!([{"value": article.id.to_string(),"label":"A Needle"}]),
        )
        .equals("search.fields.1.suggestUrl", absolute(url));
    for field in ["article_id", "unknown"] {
        app.get(format!("/admin-era/list/examples/suggest/{field}?term=needle"))
            .with_cookies_from(&login)
            .await
            .assert_not_found();
    }
    for term in ["Ago", ""] {
        app.get(format!("{url}?term={term}"))
            .with_cookies_from(&login)
            .await
            .assert_ok()
            .assert_json_count(0);
    }
    for index in 0..11 {
        Section::Articles.create(&format!("Match {index}"), index).await?;
    }
    app.get(format!("{url}?term=EED"))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json(json!([{"value":article.id,"caption":"A Needle"}]));
    app.get(format!("{url}?term=Match"))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_count(10);
    Ok(())
}

#[laravel::test]
async fn an_undeclared_sort_or_filter_key_is_ignored_and_equal_values_keep_the_id_order(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let list = section.list();
        let first = section.create("Zeta", 1).await?;
        let second = section.create("Alfa", 1).await?;
        let by_sort = labels(&app, &login, &format!("{list}?order_by[]=sort&order_type[]=desc")).await;
        assert_eq!(by_sort, ["Zeta", "Alfa"], "{}: equal sorts by id", section.name());
        assert!(first < second);

        let default = labels(&app, &login, &list).await;
        let mut queries = vec![
            "?order_by[]=parent&order_type[]=desc",
            "?order_by[]=image&order_type[]=desc",
            "?order_by[]=created_at;drop&order_type[]=desc",
            "?color=%23ffffff&parent=1&code=x",
        ];
        match section {
            Section::Articles => queries.push("?order_by[]=color&order_type[]=desc"),
            Section::Examples => queries.push("?article_3_id=2&is_active=0"),
        }
        for query in queries {
            let shown = labels(&app, &login, &format!("{list}{query}")).await;
            assert_eq!(shown, default, "{} {query}", section.name());
        }
    }

    Ok(())
}

#[laravel::test]
async fn only_an_editable_column_is_saved_from_the_examples_list(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let list = Section::Examples.list();
    let id = Section::Examples.create("Esempio", 4).await?;
    let linked = Section::Articles.create("Collegato", 0).await?;
    Example::find_or_fail(id).await?.articles().sync(&[linked]).await?;

    authenticated(app.patch(Section::Examples.row(id)), &login)
        .from(&list)
        .form([("sort", "9")])
        .await
        .assert_redirect_to(&list);
    authenticated(app.patch(Section::Examples.row(id)), &login)
        .from(&list)
        .form([("sort", "-1")])
        .await
        .assert_invalid_messages(&[("sort", "list.sortInvalid")]);
    authenticated(app.patch(Section::Examples.row(id)), &login)
        .from(&list)
        .form([("is_active", "true")])
        .await
        .assert_forbidden();

    authenticated(app.patch(Section::Examples.row(id)), &login)
        .from(&list)
        .form([("top_menu", "true")])
        .await
        .assert_forbidden();

    let example = Example::find_or_fail(id).await?;
    assert_eq!(example.sort, 9);
    assert!(!example.is_active);
    // The form save would clear a selection the request leaves out.
    assert_eq!(example.articles().query().pluck(Article::id).await?, [linked]);

    Ok(())
}

#[laravel::test]
async fn a_selection_of_examples_is_deleted(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let list = Section::Examples.list();
    let first = Section::Examples.create("Uno", 0).await?;
    let second = Section::Examples.create("Due", 1).await?;
    let kept = Section::Examples.create("Tre", 2).await?;

    authenticated(app.delete(&list), &login)
        .from(&list)
        .form([("ids[]", first.to_string()), ("ids[]", second.to_string())])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "dialog.deletedItems", "params": { "count": 2 } }),
        );

    assert!(!Section::Examples.exists(first).await?);
    assert!(!Section::Examples.exists(second).await?);
    assert!(Section::Examples.exists(kept).await?);

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_to_the_login_for_the_examples_list_writes(app: Application) -> laravel::Result<()> {
    let id = Section::Examples.create("Esempio", 4).await?;

    app.patch(Section::Examples.row(id))
        .form([("sort", "9")])
        .await
        .assert_redirect_to(LOGIN);
    app.delete(Section::Examples.list())
        .form([("ids[]", id.to_string())])
        .await
        .assert_redirect_to(LOGIN);

    assert_eq!(Example::find_or_fail(id).await?.sort, 4);

    Ok(())
}

#[laravel::test]
async fn an_empty_list_and_a_page_past_the_end_are_handled_in_each_section(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let list = section.list();
        app.get(format!("{list}?page=4"))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .has_count("rows", 0)
            .equals("pagination.total", 0)
            .equals("pagination.from", Value::Null);

        for index in 0..6 {
            section.create(&format!("Record {index}"), index).await?;
        }
        app.get(format!("{list}?per_page=5&page=9"))
            .with_cookies_from(&login)
            .await
            .assert_redirect_to(format!("{list}?per_page=5&page=2"));
    }

    Ok(())
}

#[laravel::test]
async fn deleting_the_last_record_of_a_later_page_leads_to_the_new_last_page(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let list = section.list();
        let mut last = 0;
        for index in 0..6 {
            last = section.create(&format!("Record {index}"), index).await?;
        }
        let page = format!("{list}?per_page=5&order_by[]=sort&order_type[]=asc&page=2");

        authenticated(app.delete(section.row(last)), &login)
            .from(&page)
            .follow_redirects()
            .await
            .assert_inertia()
            .component("Admin/List")
            .equals("pagination.currentPage", 1)
            .equals("pagination.lastPage", 1)
            .has_count("rows", 5);
    }

    Ok(())
}

#[laravel::test]
async fn a_paginated_filtered_and_sorted_list_survives_edit_and_save(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let query = "?per_page=5&title=Record&order_by[]=sort&order_type[]=desc&page=2";

    for section in SECTIONS {
        let mut ids = Vec::new();
        for index in 0..7 {
            ids.push(section.create(&format!("Record {index}"), index).await?);
        }
        let list = format!("{}{query}", section.list());
        let page = app.get(&list).with_cookies_from(&login).await.assert_inertia();
        let edit = page
            .prop("rows.0.actions.0.url")
            .and_then(Value::as_str)
            .unwrap()
            .to_owned();
        assert_eq!(edit, absolute(&section.edit(ids[1])));

        let edit_page = format!("{}{query}", section.edit(ids[1]));
        let mut values = vec![("title", "Record 1".to_owned()), ("is_active", "1".to_owned())];
        if matches!(section, Section::Examples) {
            let example = Example::find_or_fail(ids[1]).await?;
            values.push(("article_2_id", example.article_2_id.unwrap().to_string()));
        }
        authenticated(app.put(&edit_page), &login)
            .from(&edit_page)
            .form(values)
            .await
            .assert_redirect_to(absolute(&edit_page));
        let form = app.get(&edit_page).with_cookies_from(&login).await.assert_inertia();
        let back = form.prop("listUrl").and_then(Value::as_str).unwrap().to_owned();
        assert_eq!(back, absolute(&list));

        app.get(&back)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("pagination.currentPage", 2)
            .equals("pagination.perPage", 5)
            .satisfies("search.fields", |fields: Vec<Value>| {
                fields
                    .iter()
                    .any(|field| field["key"] == "title" && field["value"] == "Record")
            })
            .satisfies("columns", |columns: Vec<Value>| {
                columns
                    .iter()
                    .any(|column| column["key"] == "sort" && column["sortDirection"] == "desc")
            });
    }

    Ok(())
}

#[laravel::test]
async fn admin_navigation_shares_ordered_sections_and_counts_only_on_the_dashboard(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    Article::factory().count(3).create().await?;
    Example::factory().create().await?;

    let dashboard = app.get("/admin-era").with_cookies_from(&login).await;
    dashboard
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("sectionCounts", json!({"articles": 3, "contacts": 0, "examples": 1, "faqs": 0, "hpsliders": 0, "news": 0, "newsletters": 0, "projects": 0, "socials": 0, "widgets": 0}))
        .has_count("sections", 19)
        .equals("sections.0", json!({
            "key": "articles", "title": "section.articles", "icon": "fas fa-newspaper", "group": "group.cms",
            "home": true, "topBar": true, "groupInSidebar": true, "tool": null,
            "submenu": [
                {"key": "hpsliders", "title": "section.hpsliders", "icon": "fas fa-image", "listUrl": absolute("/admin-era/list/hpsliders")},
                {"key": "news", "title": "section.news", "icon": "fas fa-bullhorn", "listUrl": absolute("/admin-era/list/news")},
                {"key": "tags", "title": "section.tags", "icon": "fas fa-tag", "listUrl": absolute("/admin-era/list/tags")},
                {"key": "socials", "title": "section.socials", "icon": "fas fa-share-alt", "listUrl": absolute("/admin-era/list/socials")},
                {"key": "metrics", "title": "section.metrics", "icon": "fas fa-sort-numeric-up", "listUrl": absolute("/admin-era/list/metrics")},
                {"key": "faqs", "title": "section.faqs", "icon": "fas fa-question", "listUrl": absolute("/admin-era/list/faqs")},
            ],
            "listUrl": absolute("/admin-era/list/articles"), "createUrl": absolute("/admin-era/create/articles"),
        }))
        .equals("sections.1", json!({
            "key": "contacts", "title": "section.contacts", "icon": "fas fa-envelope", "group": "group.communications", "startClosed": true,
            "home": true, "topBar": true, "groupInSidebar": true, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/contacts"), "createUrl": null,
        }))
        .equals("sections.2", json!({
            "key": "newsletters", "title": "section.newsletters", "icon": "fas fa-envelope-open-text", "group": "group.communications", "startClosed": true,
            "home": true, "topBar": true, "groupInSidebar": true, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/newsletters"), "createUrl": null,
        }))
        .equals("sections.3", json!({
            "key": "domains", "title": "section.domains", "icon": "fas fa-folder", "group": "group.admincms",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": 3,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/domains"), "createUrl": absolute("/admin-era/create/domains"),
        }))
        .equals("sections.4", json!({
            "key": "settings", "title": "section.settings", "icon": "fas fa-wrench", "group": "group.admincms",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": 2,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/settings"), "createUrl": absolute("/admin-era/create/settings"),
        }))
        .equals("sections.5", json!({
            "key": "roles", "title": "section.roles", "icon": "fas fa-graduation-cap", "group": "group.admincms",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": 5,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/roles"), "createUrl": absolute("/admin-era/create/roles"),
        }))
        .equals("sections.7", json!({
            "key": "countries", "title": "section.countries", "icon": "fas fa-folder", "group": "group.admincms",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": 4,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/countries"), "createUrl": absolute("/admin-era/create/countries"),
        }))
        .equals("sections.8", json!({
            "key": "states", "title": "section.states", "icon": "fas fa-flag", "group": "group.admincms",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/states"), "createUrl": absolute("/admin-era/create/states"),
        }))
        .equals("sections.9", json!({
            "key": "socials", "title": "section.socials", "icon": "fas fa-share-alt", "group": "group.cms",
            "home": true, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/socials"), "createUrl": absolute("/admin-era/create/socials"),
        }))
        .equals("sections.10", json!({
            "key": "metrics", "title": "section.metrics", "icon": "fas fa-sort-numeric-up", "group": "group.cms",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/metrics"), "createUrl": absolute("/admin-era/create/metrics"),
        }))
        .equals("sections.12", json!({
            "key": "news", "title": "section.news", "icon": "fas fa-bullhorn", "group": "group.cms",
            "home": true, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/news"), "createUrl": absolute("/admin-era/create/news"),
        }))
        .equals("sections.13", json!({
            "key": "faqs", "title": "section.faqs", "icon": "fas fa-question", "group": "group.cms",
            "home": true, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/faqs"), "createUrl": absolute("/admin-era/create/faqs"),
        }))
        .equals("sections.14", json!({
            "key": "widgets", "title": "section.widgets", "icon": "fas fa-gift", "group": "group.cms",
            "home": true, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/widgets"), "createUrl": absolute("/admin-era/create/widgets"),
        }))
        .equals("sections.15", json!({
            "key": "hpsliders", "title": "section.hpsliders", "icon": "fas fa-image", "group": "group.cms",
            "home": true, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/hpsliders"), "createUrl": absolute("/admin-era/create/hpsliders"),
        }))
        .equals("sections.16", json!({
            "key": "projects", "title": "section.projects", "icon": "fas fa-project-diagram", "group": "group.cms",
            "home": true, "topBar": true, "groupInSidebar": false, "tool": null,
            "submenu": [
                {"key": "categories", "title": "section.categories", "icon": "fas fa-folder", "listUrl": absolute("/admin-era/list/categories")},
            ],
            "listUrl": absolute("/admin-era/list/projects"), "createUrl": absolute("/admin-era/create/projects"),
        }))
        .equals("sections.17", json!({
            "key": "categories", "title": "section.categories", "icon": "fas fa-folder", "group": "group.shop",
            "home": false, "topBar": false, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/categories"), "createUrl": absolute("/admin-era/create/categories"),
        }))
        .equals("sections.18", json!({
            "key": "examples", "title": "section.examples", "icon": "fas fa-graduation-cap", "group": "group.example",
            "home": true, "topBar": true, "groupInSidebar": false, "tool": null,
            "submenu": [],
            "listUrl": absolute("/admin-era/list/examples"), "createUrl": absolute("/admin-era/create/examples"),
        }));

    app.get("/admin-era/list/articles")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/List")
        .has_count("sections", 19)
        .missing("sectionCounts");

    Ok(())
}
