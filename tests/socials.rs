use app::models::{AdminUser, Social, SortedBuilder};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::Timestamp;
use serde_json::{Value, json};

const LIST: &str = "/admin-era/list/socials";
const CREATE: &str = "/admin-era/create/socials";
const LOGIN: &str = "/admin-era/login";

/// eraCms PHP `SocialIconValidationTest`.
const HOSTILE_ICONS: [&str; 8] = [
    "x\" onmouseover=\"alert(1)",
    "x\"></i><script>alert(1)</script>",
    "x' onclick='alert(1)",
    "<script>",
    "fa-solid fa-user",
    "text-2xl text-white",
    ",user",
    "circle,user,plus",
];
const VALID_ICONS: [&str; 5] = ["facebook", "share-alt", "arrow_back", "x-twitter2", "circle,user"];

async fn login(app: &Application, role: &'static str) -> laravel::Result<TestResponse> {
    let password = "Str0ng!Passw0rd";
    let user = create!(AdminUser::factory().role(role) { password: password }).await?;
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

fn body(icon: &str) -> Value {
    json!({"title":"Facebook","icon":icon,"link":"https://example.test/facebook","sort":1,"is_active":true})
}

#[laravel::test]
async fn the_user_role_manages_socials_and_other_roles_are_refused(app: Application) -> laravel::Result<()> {
    let social = create!(Social::factory() { title: "GitHub" }).await?;
    let row = format!("{LIST}/{}", social.id);
    let edit = format!("/admin-era/edit/socials/{}", social.id);
    let guest = login(&app, "Guest").await?;
    app.get("/admin-era")
        .with_cookies_from(&guest)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.iter().all(|section| section["key"] != "socials")
        });
    for page in [LIST, CREATE, &edit] {
        app.get(page).await.assert_redirect_to(LOGIN);
        app.get(page)
            .with_cookies_from(&guest)
            .await
            .assert_redirect_to("/admin-era");
    }
    let writes = || {
        [
            app.post(CREATE).json(body("facebook")),
            app.put(&edit).json(body("facebook")),
            app.patch(&row).json(json!({"field":"title","value":"Facebook"})),
            app.delete(&row),
            app.delete(LIST).json(json!({"ids":[social.id]})),
        ]
    };
    for request in [
        app.post(CREATE),
        app.put(&edit),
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
    assert_eq!(Social::query().count().await?, 1);
    assert_eq!(Social::find_or_fail(social.id).await?.title, "GitHub");

    let user = login(&app, "user").await?;
    app.get("/admin-era")
        .with_cookies_from(&user)
        .await
        .assert_inertia()
        .equals("sectionCounts.socials", 1);
    for page in [LIST, CREATE, &edit] {
        app.get(page).with_cookies_from(&user).await.assert_ok();
    }
    let [store, update, patch, delete, bulk] = writes();
    for request in [store, update, patch] {
        authenticated(request, &user).await.assert_redirect();
    }
    assert_eq!(Social::query().count().await?, 2);
    assert_eq!(Social::find_or_fail(social.id).await?.title, "Facebook");
    authenticated(delete, &user).await.assert_redirect();
    assert!(Social::find(social.id).await?.is_none());
    authenticated(bulk, &user).await.assert_redirect();
    Ok(())
}

#[laravel::test]
async fn a_social_is_created_reopened_and_edited_in_the_form(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .satisfies("fields", |fields: Vec<Value>| {
            fields.iter().map(|field| &field["key"]).collect::<Vec<_>>()
                == ["title", "icon", "link", "sort", "is_active"]
        })
        .equals("fields.1.label", "field.socialIcon")
        .equals("fields.1.required", true)
        .equals("fields.2.required", true)
        .equals(
            "values",
            json!({"title":"","icon":"","link":"","sort":null,"is_active":false}),
        );
    let body = json!({"title":"GitHub","icon":"github","link":"https://github.com","sort":30,"is_active":true});
    authenticated(app.post(CREATE), &session)
        .json(body.clone())
        .await
        .assert_redirect();
    let saved = Social::query().sole().await?;
    let edit = format!("/admin-era/edit/socials/{}", saved.id);
    app.get(&edit)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values", body);
    authenticated(app.put(&edit), &session)
        .json(json!({"title":"Issues","icon":"github-alt","link":"https://github.com/issues","is_active":false}))
        .await
        .assert_redirect_to(&edit);
    let saved = Social::find_or_fail(saved.id).await?;
    assert_eq!(
        (
            saved.title.as_str(),
            saved.icon.as_deref(),
            saved.link.as_deref(),
            saved.sort,
            saved.is_active
        ),
        (
            "Issues",
            Some("github-alt"),
            Some("https://github.com/issues"),
            Some(30),
            false
        )
    );
    authenticated(app.put(&edit), &session)
        .json(json!({"title":"Issues","icon":"github-alt","link":"https://github.com/issues","sort":null,"is_active":false}))
        .await
        .assert_redirect_to(&edit);
    assert_eq!(Social::find_or_fail(saved.id).await?.sort, None);
    Ok(())
}

#[laravel::test]
async fn an_omitted_sort_is_saved_empty(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    authenticated(app.post(CREATE), &session)
        .json(json!({"title":"X","icon":"x-twitter","link":"https://x.com","is_active":false}))
        .await
        .assert_redirect();
    let saved = Social::query().sole().await?;
    assert_eq!((saved.sort, saved.is_active, saved.description), (None, false, None));
    Ok(())
}

#[laravel::test]
async fn the_form_accepts_only_icon_names(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let too_long = "a".repeat(65);
    for icon in HOSTILE_ICONS.into_iter().chain([too_long.as_str(), ""]) {
        authenticated(app.post(CREATE).from(CREATE), &session)
            .json(body(icon))
            .await
            .assert_invalid(&["icon"]);
    }
    app.assert_database_empty("socials").await;
    for icon in VALID_ICONS {
        authenticated(app.post(CREATE), &session)
            .json(body(icon))
            .await
            .assert_redirect();
        assert!(Social::query().filter(Social::icon.eq(icon)).exists().await?, "{icon}");
    }
    Ok(())
}

#[laravel::test]
async fn invalid_socials_are_not_saved(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let social = create!(Social::factory() { title: "Facebook", icon: Some("facebook".to_owned()) }).await?;
    let edit = format!("/admin-era/edit/socials/{}", social.id);
    let row = format!("{LIST}/{}", social.id);
    for (field, value) in [
        ("title", json!(" ")),
        ("title", json!("x".repeat(256))),
        ("icon", Value::Null),
        ("icon", json!("fa-solid fa-user")),
        ("link", json!("")),
        ("link", json!("x".repeat(256))),
        ("sort", json!(-1)),
    ] {
        let mut body = json!({"title":"Twitter","icon":"twitter","link":"https://x.com","sort":5,"is_active":false});
        body[field] = value.clone();
        authenticated(app.put(&edit).from(&edit), &session)
            .json(body.clone())
            .await
            .assert_invalid(&[field]);
        authenticated(app.patch(&row).from(LIST), &session)
            .json(json!({"field":field,"value":value}))
            .await
            .assert_invalid(&[field]);
    }
    for icon in HOSTILE_ICONS {
        authenticated(app.patch(&row).from(LIST), &session)
            .json(json!({"field":"icon","value":icon}))
            .await
            .assert_invalid(&["icon"]);
    }
    assert_eq!(Social::query().count().await?, 1);
    let saved = Social::find_or_fail(social.id).await?;
    assert_eq!(
        (
            saved.title.as_str(),
            saved.icon.as_deref(),
            saved.link,
            saved.sort,
            saved.is_active
        ),
        ("Facebook", Some("facebook"), social.link, social.sort, social.is_active)
    );
    Ok(())
}

/// An inline edit: the field, the value sent and the change it makes to the stored row.
type Edit = (&'static str, Value, fn(&mut Stored));

/// Every stored column of a Social but `updated_at`, which each save moves.
#[derive(Debug, PartialEq)]
struct Stored {
    id: u64,
    title: String,
    description: Option<String>,
    icon: Option<String>,
    image_media_id: Option<u64>,
    link: Option<String>,
    sort: Option<i32>,
    is_active: bool,
    created_at: Timestamp,
}

impl From<Social> for Stored {
    fn from(social: Social) -> Self {
        Self {
            id: social.id,
            title: social.title,
            description: social.description,
            icon: social.icon,
            image_media_id: social.image_media_id,
            link: social.link,
            sort: social.sort,
            is_active: social.is_active,
            created_at: social.created_at,
        }
    }
}

#[laravel::test]
async fn socials_are_listed_by_sort_and_each_column_but_dates_is_inline(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let github = create!(Social::factory() { title: "GitHub", sort: Some(30) }).await?;
    let facebook = create!(Social::factory() { title: "Facebook", sort: Some(10) }).await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().map(|c| &c["key"]).collect::<Vec<_>>()
                == [
                    "id",
                    "title",
                    "icon",
                    "link",
                    "is_active",
                    "sort",
                    "created_at",
                    "updated_at",
                ]
        })
        .satisfies("columns", |columns: Vec<Value>| {
            columns.iter().all(|column| column["orderable"] == true)
        })
        .equals("rows.0.id", facebook.id)
        .equals("rows.1.id", github.id)
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells
                .iter()
                .filter_map(|cell| cell["edit"]["field"].as_str())
                .collect::<Vec<_>>()
                == ["title", "icon", "link", "is_active", "sort"]
        })
        .equals("selectable", true);
    let row = format!("{LIST}/{}", facebook.id);
    let mut expected = Stored::from(facebook);
    let edits: [Edit; 5] = [
        ("title", json!("Meta"), |s| s.title = "Meta".into()),
        ("icon", json!("circle,user"), |s| s.icon = Some("circle,user".into())),
        ("link", json!("https://meta.example"), |s| {
            s.link = Some("https://meta.example".into())
        }),
        ("is_active", json!(false), |s| s.is_active = false),
        ("sort", json!(50), |s| s.sort = Some(50)),
    ];
    for (field, value, change) in edits {
        authenticated(app.patch(&row).from(LIST), &session)
            .json(json!({"field":field,"value":value}))
            .await
            .assert_redirect_to(LIST);
        change(&mut expected);
        let saved = Stored::from(Social::find_or_fail(expected.id).await?);
        assert_eq!(saved, expected, "the {field} edit writes only {field}");
    }
    let untouched = Social::find_or_fail(github.id).await?;
    assert_eq!((untouched.title.as_str(), untouched.sort), ("GitHub", Some(30)));
    Ok(())
}

/// eraCms PHP orders on MySQL, where a NULL sorts below every number.
#[laravel::test]
async fn socials_without_a_position_sort_as_on_mysql(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let twenty = create!(Social::factory() { sort: Some(20) }).await?;
    let unpositioned = create!(Social::factory() { sort: None }).await?;
    let ten = create!(Social::factory() { sort: Some(10) }).await?;
    let minimum = create!(Social::factory() { sort: Some(i32::MIN) }).await?;
    let ids = |page: TestResponse| -> Vec<u64> {
        let rows = page
            .assert_inertia()
            .prop("rows")
            .and_then(Value::as_array)
            .cloned()
            .unwrap();
        rows.iter().map(|row| row["id"].as_u64().unwrap()).collect()
    };
    let ascending = vec![unpositioned.id, minimum.id, ten.id, twenty.id];
    for (query, expected) in [
        ("", ascending.clone()),
        ("?order_by[]=sort&order_type[]=asc", ascending),
        (
            "?order_by[]=sort&order_type[]=desc",
            vec![twenty.id, ten.id, minimum.id, unpositioned.id],
        ),
    ] {
        let page = app.get(format!("{LIST}{query}")).with_cookies_from(&session).await;
        assert_eq!(ids(page), expected, "{query}");
    }
    Ok(())
}

#[laravel::test]
async fn socials_are_deleted_singly_and_in_bulk(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let first = Social::factory().create().await?;
    let second = Social::factory().create().await?;
    let third = Social::factory().create().await?;
    authenticated(app.delete(format!("{LIST}/{}", first.id)).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    assert!(Social::find(first.id).await?.is_none());
    assert_eq!(Social::query().count().await?, 2);
    authenticated(app.delete(LIST).from(LIST), &session)
        .json(json!({"ids":[second.id,third.id]}))
        .await
        .assert_redirect_to(LIST);
    app.assert_database_empty("socials").await;
    Ok(())
}

#[laravel::test]
async fn sorted_socials_are_the_active_ones_by_position_with_a_missing_one_first(
    _app: Application,
) -> laravel::Result<()> {
    let second = create!(Social::factory() { sort: Some(2), is_active: true }).await?;
    let unpositioned = create!(Social::factory() { sort: None, is_active: true }).await?;
    let first = create!(Social::factory() { sort: Some(1), is_active: true }).await?;
    create!(Social::factory() { sort: Some(0), is_active: false }).await?;

    let ids: Vec<u64> = Social::query()
        .sorted()
        .get()
        .await?
        .iter()
        .map(|social| social.id)
        .collect();

    assert_eq!(ids, [unpositioned.id, first.id, second.id]);

    Ok(())
}

#[laravel::test]
async fn the_social_form_draws_the_php_field_spec_and_keeps_its_icon_rule(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let social = Social::factory().create().await?;
    let edit = format!("/admin-era/edit/socials/{}", social.id);
    let expected = json!([
        {
            "key": "title", "kind": "input", "label": "field.title", "required": true, "perLocale": false,
            "width": null, "modalWidth": null, "rowItem": null, "tab": "content",
        },
        {
            "key": "icon", "kind": "input", "label": "field.socialIcon", "required": true, "perLocale": false,
            "width": null, "modalWidth": null, "rowItem": null, "tab": "content",
        },
        {
            "key": "link", "kind": "input", "label": "field.socialLink", "required": true, "perLocale": false,
            "width": null, "modalWidth": null, "rowItem": null, "tab": "content",
        },
        {
            "key": "sort", "kind": "integer", "min": 0, "max": null, "label": "field.sort", "required": false, "perLocale": false,
            "width": "col-span-4 sm:col-span-2 lg:col-span-1", "modalWidth": "col-span-4 sm:col-span-2 lg:col-span-1", "rowItem": null, "tab": "content",
        },
        {
            "key": "is_active", "kind": "checkbox", "label": "field.isActive", "required": false, "perLocale": false,
            "width": null, "modalWidth": null, "rowItem": null, "tab": "content",
        },
    ]);
    for url in [CREATE, edit.as_str()] {
        app.get(url)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("fields", expected.clone());
    }
    let too_long_and_invalid = "a-".repeat(40);
    for (icon, errors) in [
        ("", ["list.iconRequired"]),
        (
            too_long_and_invalid.as_str(),
            ["The icon field must not be greater than 64 characters."],
        ),
        ("fa-solid fa-user", ["list.iconInvalid"]),
    ] {
        authenticated(app.put(&edit).from(&edit), &session)
            .json(body(icon))
            .await
            .assert_status(422)
            .assert_json_path("errors.icon", errors);
    }
    assert_eq!(Social::find_or_fail(social.id).await?.icon, social.icon);
    Ok(())
}
