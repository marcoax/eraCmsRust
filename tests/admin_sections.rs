//! The one Create and Edit flow every Admin Section goes through, exercised for each of them.

use app::models::{AdminUser, Article, Domain, Example, Role, Setting};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const PASSWORD: &str = "Str0ng!Passw0rd";
/// The list's page and filter, carried by every page and save of the form.
const LIST_QUERY: &str = "?page=2&title=sto";

struct Section {
    name: &'static str,
    translations: &'static str,
    owner_key: &'static str,
}

const SECTIONS: [Section; 2] = [
    Section {
        name: "articles",
        translations: "article_translations",
        owner_key: "article_id",
    },
    Section {
        name: "examples",
        translations: "example_translations",
        owner_key: "example_id",
    },
];

impl Section {
    fn list(&self) -> String {
        format!("/admin-era/list/{}", self.name)
    }

    fn create(&self) -> String {
        format!("/admin-era/create/{}", self.name)
    }

    fn edit(&self, id: u64) -> String {
        format!("/admin-era/edit/{}/{id}", self.name)
    }

    async fn newest_id(&self) -> laravel::Result<u64> {
        Ok(match self.name {
            "articles" => Article::query().order_by(Article::id.desc()).first_or_fail().await?.id,
            _ => Example::query().order_by(Example::id.desc()).first_or_fail().await?.id,
        })
    }
}

async fn logged_in(app: &Application) -> laravel::Result<TestResponse> {
    create!(AdminUser::factory().su() {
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

fn absolute(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

/// The form filled in both Website Locales.
async fn bilingual(
    section: &Section,
    title: &str,
    secondary_title: &str,
) -> laravel::Result<Vec<(&'static str, String)>> {
    let mut fields = vec![
        ("title", title.to_owned()),
        ("is_active", "1".to_owned()),
        ("secondary[title]", secondary_title.to_owned()),
    ];
    if section.name == "examples" {
        let article = Article::factory().create().await?;
        fields.push(("article_2_id", article.id.to_string()));
    }
    Ok(fields)
}

/// Creates a record of `section` through its form, in both Website Locales.
async fn stored(app: &Application, login: &TestResponse, section: &Section) -> laravel::Result<u64> {
    app.post(section.create())
        .from(&section.create())
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(bilingual(section, "Stored", "Salvato").await?)
        .await
        .assert_redirect();

    section.newest_id().await
}

#[laravel::test]
async fn the_create_page_carries_the_list_query_in_its_action_and_links(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let page = format!("{}{LIST_QUERY}", section.create());

        app.get(&page)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .component("Admin/Edit")
            .equals("section", section.name)
            .equals("title", Value::Null)
            .equals("method", "post")
            .equals("action", absolute(&page))
            .equals("listUrl", absolute(&format!("{}{LIST_QUERY}", section.list())))
            .equals("createUrl", absolute(&page))
            .equals("values.title", "");
    }

    Ok(())
}

#[laravel::test]
async fn no_form_declares_or_sends_the_primary_key(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for (section, id) in [
        ("articles", Article::factory().create().await?.id),
        ("examples", Example::factory().create().await?.id),
        ("domains", Domain::factory().create().await?.id),
        ("settings", Setting::factory().create().await?.id),
        ("roles", Role::factory().create().await?.id),
    ] {
        for path in [
            format!("/admin-era/create/{section}"),
            format!("/admin-era/edit/{section}/{id}"),
        ] {
            let page = app.get(&path).with_cookies_from(&login).await.assert_inertia();
            let fields = page.prop("fields").and_then(Value::as_array).expect("the fields");
            let values = page.prop("values").and_then(Value::as_object).expect("the values");

            assert!(!fields.is_empty(), "{path}");
            assert!(fields.iter().all(|field| field["key"] != "id"), "{path}");
            assert!(!values.contains_key("id"), "{path}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn store_leads_to_the_edit_page_keeping_the_list_query(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let page = format!("{}{LIST_QUERY}", section.create());

        let response = app
            .post(&page)
            .from(&page)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(bilingual(&section, "Chi siamo", "Who we are").await?)
            .await;

        let id = section.newest_id().await?;
        let edit = format!("{}{LIST_QUERY}", section.edit(id));
        response.assert_redirect_to(absolute(&edit));
        app.get(&edit)
            .with_cookies_from(&response)
            .await
            .assert_inertia()
            .flash(
                "notice",
                json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "Chi siamo" } }),
            )
            .equals("title", "Chi siamo")
            .equals("method", "put")
            .equals("action", absolute(&edit))
            .equals("listUrl", absolute(&format!("{}{LIST_QUERY}", section.list())))
            .equals("createUrl", absolute(&format!("{}{LIST_QUERY}", section.create())))
            .equals("values.secondary.title", "Who we are");
    }

    Ok(())
}

#[laravel::test]
async fn update_saves_and_stays_on_the_edit_page_keeping_the_list_query(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let id = stored(&app, &login, &section).await?;
        let edit = format!("{}{LIST_QUERY}", section.edit(id));

        let response = app
            .put(&edit)
            .from(&edit)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(bilingual(&section, "Revised", "Rivisto").await?)
            .await;

        response.assert_redirect_to(absolute(&edit));
        app.get(&edit)
            .with_cookies_from(&response)
            .await
            .assert_inertia()
            .flash(
                "notice",
                json!({ "kind": "success", "label": "message.dataUpdated", "params": {} }),
            )
            .equals("title", "Revised")
            .equals("action", absolute(&edit))
            .equals("listUrl", absolute(&format!("{}{LIST_QUERY}", section.list())))
            .equals("values.secondary.title", "Rivisto");
    }

    Ok(())
}

#[laravel::test]
async fn a_rejected_save_keeps_the_stored_record_and_reports_the_locale_panel_of_the_error(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for section in SECTIONS {
        let id = stored(&app, &login, &section).await?;
        let edit = format!("{}{LIST_QUERY}", section.edit(id));
        let mut refused = bilingual(&section, "Changed", "").await?;
        refused.push(("secondary[slug]", "cambiato".to_owned()));

        let response = app
            .put(&edit)
            .from(&edit)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(refused)
            .await;
        response
            .assert_redirect_back_with_errors(&["secondary.title"])
            .assert_session_has_input("title", "Changed")
            .assert_session_has_input("secondary.slug", "cambiato");

        let page = app.get(&edit).with_cookies_from(&response).await.assert_inertia();
        let errors = page.prop("errors").and_then(Value::as_object).expect("the errors");
        assert_eq!(
            errors.keys().collect::<Vec<_>>(),
            ["secondary.title"],
            "{}",
            section.name
        );
        page.equals("values.title", "Stored");

        app.assert_database_count(section.translations, 2).await;
        for (locale, title) in [("en", "Stored"), ("it", "Salvato")] {
            app.assert_database_has(
                section.translations,
                json!({ section.owner_key: id, "locale": locale, "title": title }),
            )
            .await;
        }
        app.assert_database_missing(section.translations, json!({ "slug": "cambiato" }))
            .await;
    }

    Ok(())
}
