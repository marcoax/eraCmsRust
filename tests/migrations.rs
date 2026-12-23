use laravel::db;
use laravel::testing::prelude::*;

/// Written by the migrator and by the test database itself, not by a migration.
const BOOKKEEPING: [&str; 2] = ["migrations", "refreshed_database"];

#[laravel::test]
async fn the_migrations_alone_leave_every_application_table_empty(app: Application) -> laravel::Result<()> {
    let tables: Vec<String> = db::default_connection()?
        .schema()
        .tables()
        .await?
        .into_iter()
        .map(|table| table.name)
        .filter(|table| !BOOKKEEPING.contains(&table.as_str()))
        .collect();

    assert!(
        [
            "roles",
            "articles",
            "settings",
            "faqs",
            "faq_translations",
            "hp_sliders",
            "hp_slider_translations",
            "news",
            "categories",
            "category_translations",
            "projects",
            "project_translations",
            "project_tag",
            "news_translations",
            "news_tag",
            "widgets",
            "widget_translations",
            "contacts"
        ]
        .iter()
        .all(|known| tables.iter().any(|table| table == known))
    );
    for table in &tables {
        app.assert_database_empty(table).await;
    }

    Ok(())
}
