use crate::common::{PDF, authenticated, login, upload_media, uploaded_id};
use app::admin_list::{
    ActionAvailability, Actions, FilterKind, FormView, FormViews, ListSection, SearchField, SectionMenu, SectionRoutes,
    Sections,
};
use app::config::admin_list::{
    ADMIN_CMS_GROUP, ADMIN_USERS, ARTICLES, CATEGORIES, COMMUNICATIONS_GROUP, COUNTRIES, DOMAINS, EXAMPLES, FAQS,
    HP_SLIDERS, METRICS, NEWS, NEWSLETTERS, PRODUCTS, PROJECTS, ROLES, SECTIONS, SETTINGS, SOCIALS, STATES, TAGS,
    WIDGETS,
};
use app::models::{AdminUser, Role, Setting};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[test]
fn nested_sections_exist_in_the_registry() {
    let registry = Sections(SECTIONS);

    for section in registry.0 {
        for key in section.menu.top_bar.submodels {
            assert!(registry.find(key).is_some());
            assert_ne!(*key, section.routes.key)
        }
    }
}

fn restricted_domain_column() -> Application {
    const RESTRICTED: &[&ListSection] = &[&ListSection {
        columns: &[SETTINGS.columns[1].roles(&["su"])],
        ..SETTINGS
    }];
    app::testing::with_sections(RESTRICTED).create()
}

#[laravel::test(app = restricted_domain_column)]
async fn inline_edits_require_the_column_role_even_with_section_edit_access(app: Application) -> laravel::Result<()> {
    let setting = create!(Setting::factory() { domain: "mail" }).await?;
    let row = format!("/admin-era/list/settings/{}", setting.id);
    let body = json!({"field": "domain", "value": "site"});
    let admin = login(&app, "admin").await?;
    authenticated(app.patch(&row), &admin)
        .json(body.clone())
        .await
        .assert_forbidden();
    assert_eq!(Setting::find_or_fail(setting.id).await?.domain, "mail");

    let su = login(&app, "su").await?;
    authenticated(app.patch(&row), &su).json(body).await.assert_redirect();
    assert_eq!(Setting::find_or_fail(setting.id).await?.domain, "site");
    Ok(())
}

fn excludes_su() -> Application {
    const RESTRICTED: &[&ListSection] = &[
        &ListSection {
            roles: &["admin"],
            ..ROLES
        },
        &ListSection {
            roles: &["admin"],
            ..SETTINGS
        },
    ];
    app::testing::with_sections(RESTRICTED).create()
}

#[laravel::test(app = excludes_su)]
async fn store_respects_section_access(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    authenticated(app.post("/admin-era/create/roles"), &session)
        .form([("name", "writer"), ("display_name", "Writer"), ("level", "1")])
        .await
        .assert_redirect_to("/admin-era");
    assert!(!Role::query().filter(Role::name.eq("writer")).exists().await?);
    authenticated(app.post("/admin-era/create/settings"), &session)
        .form([("key", "testkey"), ("value", "example"), ("domain", "main")])
        .await
        .assert_redirect();
    assert!(Setting::query().filter(Setting::key.eq("testkey")).exists().await?);
    Ok(())
}

#[laravel::test]
async fn only_communications_starts_closed(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    app.get("/admin-era/list/newsletters")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("sections", |sections: Vec<Value>| {
            sections.len() == SECTIONS.iter().filter(|section| section.menu.visible).count()
                && sections.iter().all(|section| {
                    let expected = (section["group"] == "group.communications").then_some(&Value::Bool(true));
                    section.get("startClosed") == expected
                })
        });
    Ok(())
}

/// A second member of Communications, which declares only its group.
const SECOND_MEMBER: ListSection = ListSection {
    menu: SectionMenu::new("section.settings", "fas fa-wrench", COMMUNICATIONS_GROUP),
    ..SETTINGS
};

fn second_member_last() -> Application {
    app::testing::with_sections(&[&NEWSLETTERS, &SECOND_MEMBER]).create()
}

fn second_member_first() -> Application {
    app::testing::with_sections(&[&SECOND_MEMBER, &NEWSLETTERS]).create()
}

fn first_member_for_su_only() -> Application {
    const RESTRICTED: ListSection = ListSection {
        roles: &["su"],
        ..NEWSLETTERS
    };
    app::testing::with_sections(&[&RESTRICTED, &SECOND_MEMBER]).create()
}

async fn assert_all_start_closed(app: &Application, role: &'static str, keys: &[&str]) -> laravel::Result<()> {
    let session = login(app, role).await?;
    let page = app.get("/admin-era").with_cookies_from(&session).await.assert_inertia();
    let sections = page.prop("sections").and_then(Value::as_array).unwrap();
    let shared: Vec<_> = sections
        .iter()
        .map(|s| (s["key"].as_str().unwrap(), &s["startClosed"]))
        .collect();
    let expected: Vec<_> = keys.iter().map(|key| (*key, &Value::Bool(true))).collect();
    assert_eq!(shared, expected);
    Ok(())
}

#[laravel::test(app = second_member_last)]
async fn a_second_member_inherits_the_closed_start_of_its_group(app: Application) -> laravel::Result<()> {
    assert_all_start_closed(&app, "admin", &["newsletters", "settings"]).await
}

#[laravel::test(app = second_member_first)]
async fn the_closed_start_does_not_depend_on_the_order_of_the_members(app: Application) -> laravel::Result<()> {
    assert_all_start_closed(&app, "admin", &["settings", "newsletters"]).await
}

#[laravel::test(app = first_member_for_su_only)]
async fn the_closed_start_survives_a_first_member_hidden_by_role(app: Application) -> laravel::Result<()> {
    assert_all_start_closed(&app, "admin", &["settings"]).await
}

const LIST: &str = "/admin-era/list/roles";
const CREATE: &str = "/admin-era/create/roles";

fn list_only() -> Application {
    const SECTIONS: &[&ListSection] = &[&ListSection {
        routes: SectionRoutes::list::<Role>(),
        menu: SectionMenu {
            visible: false,
            ..ROLES.menu
        },
        ..ROLES
    }];
    app::testing::with_sections(SECTIONS).create()
}

#[laravel::test(app = list_only)]
async fn hidden_list_stays_reachable_and_omitted_sections_lose_their_routes(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let role = Role::factory().create().await?;
    let path = format!("{LIST}/{}", role.id);
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("sections", 0)
        .has_count("actions", 0)
        .equals("rows.0.actions.0.key", "delete");
    let edit = format!("/admin-era/edit/roles/{}", role.id);
    for req in [
        app.get(CREATE),
        app.post(CREATE),
        app.get(&edit),
        app.put(&edit),
        app.get("/admin-era/list/settings"),
        app.patch("/admin-era/list/settings/1"),
        app.delete("/admin-era/list/settings"),
        app.delete("/admin-era/list/settings/1"),
        app.get("/admin-era/create/settings"),
        app.post("/admin-era/create/settings"),
        app.get("/admin-era/edit/settings/1"),
        app.put("/admin-era/edit/settings/1"),
    ] {
        authenticated(req, &session).await.assert_not_found();
    }
    authenticated(app.patch(&path).from(LIST), &session)
        .form([("name", "author")])
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Role::find_or_fail(role.id).await?.name, "author");
    authenticated(app.delete(&path).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    let another = Role::factory().create().await?;
    authenticated(app.delete(LIST).from(LIST), &session)
        .form([("ids[]", another.id)])
        .await
        .assert_redirect_to(LIST);
    assert!(
        !Role::query()
            .filter(Role::id.is_in([role.id, another.id]))
            .exists()
            .await?
    );
    Ok(())
}

fn limited() -> Application {
    use ActionAvailability::{Disabled, WithRoles};
    const SECTIONS: &[&ListSection] = &[
        &ListSection {
            actions: Actions {
                edit: Disabled,
                selectable: Disabled,
                ..ROLES.actions
            },
            ..ROLES
        },
        &ListSection {
            actions: Actions {
                create: Disabled,
                ..SETTINGS.actions
            },
            ..SETTINGS
        },
        &ListSection {
            roles: &["su", "user"],
            actions: Actions {
                create: WithRoles(&["admin"]),
                edit: WithRoles(&["admin"]),
                ..EXAMPLES.actions
            },
            ..EXAMPLES
        },
    ];
    app::testing::with_sections(SECTIONS).create()
}

#[laravel::test(app = limited)]
async fn disabled_edit_and_selection_allow_creation_and_single_deletion_even_for_su(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let role = create!(Role::factory() { name: "author" }).await?;
    let edit = format!("/admin-era/edit/roles/{}", role.id);
    let path = format!("{LIST}/{}", role.id);
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("selectable", false)
        .equals("actions.0.key", "create")
        .equals("rows.0.cells.1.edit", Value::Null)
        .has_count("rows.0.actions", 1)
        .equals("rows.0.actions.0.key", "delete");
    authenticated(app.post(CREATE), &session)
        .form([("name", "writer"), ("display_name", "Writer"), ("level", "1")])
        .await
        .assert_redirect_to(LIST);
    assert!(Role::query().filter(Role::name.eq("writer")).exists().await?);
    authenticated(app.get(&edit), &session).await.assert_forbidden();
    authenticated(app.put(&edit), &session)
        .form([("name", "changed"), ("display_name", "Changed")])
        .await
        .assert_forbidden();
    authenticated(app.patch(&path), &session)
        .form([("name", "changed")])
        .await
        .assert_forbidden();
    authenticated(app.delete(LIST), &session)
        .form([("ids[]", role.id)])
        .await
        .assert_forbidden();
    assert_eq!(Role::find_or_fail(role.id).await?.name, "author");
    authenticated(app.delete(&path).from(LIST), &session)
        .await
        .assert_redirect_to(LIST);
    assert!(!Role::query().filter(Role::id.eq(role.id)).exists().await?);
    Ok(())
}

#[laravel::test(app = limited)]
async fn disabled_create_blocks_both_requests_and_dependent_copy_but_allows_edit(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let setting = Setting::factory().create().await?;
    let create = "/admin-era/create/settings";
    app.get("/admin-era/list/settings")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("actions", 0)
        .equals("rows.0.actions.0.key", "edit")
        .satisfies("rows.0.actions", |a: Vec<Value>| a.iter().all(|v| v["key"] != "copy"))
        .satisfies("sections", |s: Vec<Value>| {
            s.iter().any(|v| v["key"] == "settings" && v["createUrl"].is_null())
        });
    authenticated(app.get(create), &session).await.assert_forbidden();
    authenticated(app.post(create), &session)
        .form([("domain", "main"), ("key", "refused")])
        .await
        .assert_forbidden();
    assert!(!Setting::query().filter(Setting::key.eq("refused")).exists().await?);
    app.get(format!("/admin-era/edit/settings/{}", setting.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("createUrl", Value::Null);
    Ok(())
}

/// Edit alone opens in a modal, and both sections can be copied from a page.
fn copied_from_pages() -> Application {
    const FORMS: FormViews = FormViews {
        edit: FormView::Modal,
        copy: Some(FormView::Page),
        ..FormViews::PAGES
    };
    const SECTIONS: &[&ListSection] = &[
        &ListSection {
            actions: Actions {
                copy: ActionAvailability::Enabled,
                forms: FORMS,
                ..ADMIN_USERS.actions
            },
            ..ADMIN_USERS
        },
        &ListSection {
            actions: Actions {
                forms: FORMS,
                ..EXAMPLES.actions
            },
            ..EXAMPLES
        },
    ];
    app::testing::with_sections(SECTIONS).create()
}

#[laravel::test(app = copied_from_pages)]
async fn each_form_opens_in_the_view_its_section_declares(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let example = app::models::Example::factory().create().await?;
    app.get("/admin-era/list/examples")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("actions", |actions: Vec<Value>| {
            actions
                .iter()
                .any(|action| action["key"] == "create" && action["mode"] == "link")
        })
        .satisfies("rows.0.actions", |actions: Vec<Value>| {
            let mode = |key: &str| actions.iter().find(|action| action["key"] == key).unwrap()["mode"].clone();
            mode("edit") == "modal" && mode("copy") == "link"
        });

    for (url, is_modal) in [
        ("/admin-era/create/examples".to_owned(), false),
        (format!("/admin-era/create/examples?copy_from={}", example.id), false),
        (format!("/admin-era/edit/examples/{}", example.id), true),
    ] {
        let form = authenticated(app.get(&url), &session)
            .header("Accept", "application/json")
            .await;
        form.assert_ok();
        let is_json = form.header("content-type").unwrap().contains("json");
        assert_eq!(is_json, is_modal, "{url}");
    }
    Ok(())
}

/// Sections that change nothing but the configuration of their forms and of the copy.
macro_rules! with_modal_forms {
    ($($section:ident),+ $(,)?) => {
        &[$(&ListSection {
            actions: Actions {
                copy: ActionAvailability::Enabled,
                forms: FormViews::MODALS,
                ..$section.actions
            },
            ..$section
        }),+]
    };
}

const WITH_MODAL_FORMS: &[&ListSection] = with_modal_forms![
    ARTICLES,
    DOMAINS,
    SETTINGS,
    ROLES,
    ADMIN_USERS,
    COUNTRIES,
    STATES,
    SOCIALS,
    METRICS,
    TAGS,
    NEWS,
    FAQS,
    WIDGETS,
    HP_SLIDERS,
    PROJECTS,
    CATEGORIES,
    PRODUCTS,
    EXAMPLES,
];

fn every_form_in_a_modal() -> Application {
    app::testing::with_sections(WITH_MODAL_FORMS).create()
}

#[laravel::test(app = every_form_in_a_modal)]
async fn the_configuration_alone_opens_any_section_in_the_modal(app: Application) -> laravel::Result<()> {
    let with_form = SECTIONS.iter().filter(|section| section.routes.form.is_some());
    assert_eq!(
        WITH_MODAL_FORMS.len(),
        with_form.count(),
        "a section with a form is missing"
    );
    app.seed(app::seeders::database).await;
    app.seed(app::seeders::dummy).await;
    let session = login(&app, "su").await?;

    for section in WITH_MODAL_FORMS {
        let key = section.routes.key;
        let list = app
            .get(format!("/admin-era/list/{key}"))
            .with_cookies_from(&session)
            .await;
        let list = list.assert_inertia();
        let actions = list.prop("actions").and_then(Value::as_array).unwrap().iter();
        let row_actions = list
            .prop("rows.0.actions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        let forms: Vec<_> = actions
            .chain(row_actions)
            .filter(|action| ["create", "edit", "copy"].contains(&action["key"].as_str().unwrap()))
            .collect();
        assert!(!forms.is_empty(), "{key}");

        for action in forms {
            assert_eq!(action["mode"], "modal", "{key} {}", action["key"]);
            let url = action["url"].as_str().unwrap();
            let form = authenticated(app.get(url), &session)
                .header("Accept", "application/json")
                .await;
            form.assert_ok();
            assert!(!form.json()["fields"].as_array().unwrap().is_empty(), "{key}");
            if action["key"] == "edit" {
                let saved = authenticated(app.put(url), &session)
                    .json(form.json()["values"].clone())
                    .await;
                saved.assert_ok();
                assert_eq!(saved.json()["label"], "message.dataUpdated", "{key}");
            }
        }
    }
    Ok(())
}

#[laravel::test(app = copied_from_pages)]
async fn a_copy_leaves_undeclared_relations_and_protected_sources(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let admin = create!(AdminUser::factory().role("admin") { first_name: "Grace" }).await?;
    let superuser = create!(AdminUser::factory().role("su") { first_name: "Ada" }).await?;
    let copy = |id: u64| format!("/admin-era/create/adminusers?copy_from={id}");

    app.get(copy(admin.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.first_name", "Grace")
        .satisfies("values", |values: Value| {
            values["role"].as_array().is_none_or(Vec::is_empty)
        });
    let refused = app.get(copy(superuser.id)).with_cookies_from(&session).await;
    refused.assert_forbidden();
    assert!(!refused.text().contains("Ada"));
    Ok(())
}

#[laravel::test]
async fn a_section_without_a_copy_refuses_a_direct_one(app: Application) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    let article = app::models::Article::factory().create().await?;
    authenticated(
        app.get(format!("/admin-era/create/articles?copy_from={}", article.id)),
        &session,
    )
    .await
    .assert_forbidden();
    Ok(())
}

#[laravel::test(app = limited)]
async fn restricted_actions_match_direct_requests_for_a_section_member(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let example = app::models::Example::factory().create().await?;
    let path = format!("/admin-era/list/examples/{}", example.id);
    let edit = format!("/admin-era/edit/examples/{}", example.id);
    let create = "/admin-era/create/examples";
    app.get("/admin-era/list/examples")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("selectable", false)
        .has_count("actions", 1)
        .equals("actions.0.key", "export")
        .has_count("rows.0.actions", 1)
        .equals("rows.0.actions.0.key", "view");
    for req in [
        app.get(create),
        app.post(create),
        app.get(&edit),
        app.put(&edit),
        app.patch(&path),
        app.delete(&path),
        app.delete("/admin-era/list/examples"),
    ] {
        authenticated(req, &session).await.assert_forbidden();
    }
    app::models::Example::find_or_fail(example.id).await?;
    Ok(())
}

fn suggestions() -> Application {
    use app::admin_list::Suggestion;
    use app::testing::list_filter;

    const fn suggestion(mut field: SearchField, lookup: fn(String) -> app::admin_list::Suggestions) -> SearchField {
        field.kind = FilterKind::Suggest(lookup);
        field
    }

    const SECTIONS: &[&ListSection] = &[
        &ListSection {
            search: &[suggestion(list_filter(&EXAMPLES, "title"), |term| {
                Box::pin(async move {
                    Ok(vec![Suggestion {
                        value: 1,
                        caption: format!("Example {term}"),
                    }])
                })
            })],
            ..EXAMPLES
        },
        &ListSection {
            search: &[
                suggestion(list_filter(&ARTICLES, "title"), |term| {
                    Box::pin(async move {
                        Ok(vec![Suggestion {
                            value: 2,
                            caption: format!("Article {term}"),
                        }])
                    })
                }),
                {
                    let mut slug = suggestion(list_filter(&ARTICLES, "slug"), |_| Box::pin(async { Ok(vec![]) }));
                    slug.roles = &["su"];
                    slug
                },
                list_filter(&ARTICLES, "sort"),
            ],
            ..ARTICLES
        },
    ];
    app::testing::with_sections(SECTIONS).create()
}

#[laravel::test(app = suggestions)]
async fn suggestion_links_resolve_the_same_field_against_the_requested_section(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "su").await?;
    for (key, id, caption) in [("examples", 1, "Example abc"), ("articles", 2, "Article abc")] {
        let path = format!("/admin-era/list/{key}");
        let url = format!("{path}/suggest/title");
        app.get(&path)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .satisfies("search.fields.0.suggestUrl", |s: String| s.ends_with(&url));
        app.get(format!("{url}?term=abc"))
            .with_cookies_from(&session)
            .await
            .assert_ok()
            .assert_json(json!([{"value":id,"caption":caption}]));
    }
    Ok(())
}

#[laravel::test(app = suggestions)]
async fn suggestions_check_section_and_visible_filter_kind(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    app.get("/admin-era/list/examples/suggest/title?term=q")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin-era");
    for path in [
        "unknown/suggest/title",
        "articles/suggest/slug",
        "articles/suggest/nope",
        "articles/suggest/sort",
    ] {
        app.get(format!("/admin-era/list/{path}?term=q"))
            .with_cookies_from(&session)
            .await
            .assert_not_found();
    }
    Ok(())
}

fn with_form() -> Application {
    const SECTIONS: &[&ListSection] = &[&ListSection {
        routes: SectionRoutes::with_form::<Role>(),
        menu: SectionMenu {
            visible: false,
            ..ROLES.menu
        },
        ..ROLES
    }];
    app::testing::with_sections(SECTIONS)
        .with_env("ERACMS_ADMIN_PATH", "panel-test")
        .create()
}

#[laravel::test(app = with_form)]
async fn enabling_a_form_preserves_the_list_and_uses_the_configured_admin_path(
    app: Application,
) -> laravel::Result<()> {
    let actor = create!(AdminUser::factory().su() { password: "Str0ng!Passw0rd" }).await?;
    let session = app
        .post("/panel-test/login")
        .form([("email", actor.email.as_str()), ("password", "Str0ng!Passw0rd")])
        .await;
    let list = "/panel-test/list/roles";
    let create = "/panel-test/create/roles";
    app.get(list)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("sections", 0)
        .satisfies("actions.0.url", |url: String| url.ends_with(create));
    app.get(create)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("listUrl", |url: String| url.ends_with(list));
    authenticated(app.post(create), &session)
        .form([("name", "author"), ("display_name", "Author"), ("level", "1")])
        .await
        .assert_redirect();
    let role = Role::query().filter(Role::name.eq("author")).first_or_fail().await?;
    let edit = format!("/panel-test/edit/roles/{}", role.id);
    app.get(&edit)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.name", "author");
    authenticated(app.put(&edit), &session)
        .form([("name", "writer"), ("display_name", "Writer"), ("level", "2")])
        .await
        .assert_redirect_to(&edit);
    assert_eq!(Role::find_or_fail(role.id).await?.name, "writer");
    Ok(())
}

mod image_only {
    use super::*;
    use app::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField, media_upload};
    use app::admin_list::{AdminList, Column, ColumnBinding, ListColumns, NoFilters};
    use app::field_spec::{Field, FieldSpec};
    use app::models::UploadField;
    use laravel::db::Builder;
    use laravel::model::model;
    use laravel::validation::ValidatesRequest;
    use serde::Serialize;

    #[model]
    pub struct Banner {
        pub id: u64,
        pub image_media_id: Option<u64>,
    }

    const IMAGE_KEY: &str = "image_media_id";

    impl AdminSection for Banner {
        const SECTION: &'static str = "banners";
        const PAGE_TITLE: &'static str = "Banner";

        fn field_spec() -> FieldSpec {
            FieldSpec::new(Self::SECTION)
                .add(Field::upload(IMAGE_KEY, UploadField::image))
                .add(Field::upload("promotion_media_id", |_| {
                    UploadField::image("promotions")
                }))
                .add(Field::document("manual_media_id"))
                .add(Field::document("brochure_media_id").formats(&["pdf"]).max_size(10240))
        }

        fn id(&self) -> u64 {
            self.id
        }
        fn title(&self) -> &str {
            "Banner"
        }
        async fn find_with_title(id: u64) -> laravel::Result<Self> {
            Self::find_or_fail(id).await
        }
        async fn delete_record(self, _: &AdminUser) -> laravel::Result<()> {
            unreachable!()
        }
    }

    impl ListColumns for Banner {
        const BINDINGS: &'static [ColumnBinding<Self>] = &[];
        const COLUMNS: &'static [Column] = &[];
    }

    impl AdminList for Banner {
        type Filters = NoFilters;
        type Page = ();

        fn list_query(_: &AdminUser) -> Builder<Self> {
            Self::query()
        }
        fn cell(&self, _: &str, _: &()) -> laravel::Result<Value> {
            unreachable!()
        }
        async fn selected(_: &[u64]) -> laravel::Result<Vec<Self>> {
            unreachable!()
        }
    }

    #[laravel::input]
    #[derive(Default, Serialize)]
    pub struct BannerInput {
        image_media_id: Option<u64>,
    }

    impl From<&Banner> for BannerInput {
        fn from(record: &Banner) -> Self {
            Self {
                image_media_id: record.image_media_id,
            }
        }
    }

    impl ValidatesRequest for BannerInput {
        async fn authorize(_: &laravel::http::Request) -> laravel::Result<bool> {
            Ok(false)
        }
    }

    impl AdminForm for Banner {
        type Input = BannerInput;

        async fn fields(record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
            let spec = Self::field_spec();
            let image = media_upload(Self::SECTION, IMAGE_KEY, &spec, record.and_then(|r| r.image_media_id)).await?;
            Ok(vec![FormField::new(IMAGE_KEY, "field.image", image)])
        }
    }

    impl AdminFormProcessor for Banner {
        type Prepared = ();

        async fn prepare(_: Option<&Self>, _: BannerInput, _: &AdminUser) -> laravel::Result<()> {
            unreachable!()
        }
        async fn insert(_: &()) -> laravel::Result<Self> {
            unreachable!()
        }
        async fn change(&mut self, _: &()) -> laravel::Result<()> {
            unreachable!()
        }
    }

    pub fn registered() -> Application {
        const BANNERS: ListSection = ListSection {
            routes: SectionRoutes::with_form::<Banner>(),
            menu: SectionMenu::new("section.banners", "fas fa-image", ADMIN_CMS_GROUP),
            columns: Banner::COLUMNS,
            ..ROLES
        };
        app::testing::with_sections(&[&BANNERS]).create()
    }
}

#[laravel::test(app = image_only::registered)]
async fn image_only_section_accepts_the_upload_advertised_by_its_form(app: Application) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "su").await?;
    let url = "/admin-era/media/banners/image_media_id";
    app.get("/admin-era/create/banners")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("fields", 1)
        .satisfies("fields.0.uploadUrl", |value: String| value.ends_with(url))
        .satisfies("fields.0.maxKilobytes", |value: u64| value == 2048)
        .satisfies("fields.0.maxDimension", |value: u64| value == 3000);

    let id = upload_media(&app, &session, url, Attachment::fake_image("banner.png", 640, 480)).await;
    let media = app::models::Media::find_or_fail(id).await?;
    assert_eq!(media.collection_name, "images");
    assert_eq!(media.file_name, "images/banners/banner.png");
    disk.assert_exists("images/banners/banner.png").await;
    Ok(())
}

#[laravel::test(app = image_only::registered)]
async fn image_only_section_uses_the_custom_folder_for_the_promotional_image(app: Application) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "su").await?;
    let id = upload_media(
        &app,
        &session,
        "/admin-era/media/banners/promotion_media_id",
        Attachment::fake_image("banner.png", 640, 480),
    )
    .await;
    let media = app::models::Media::find_or_fail(id).await?;
    assert_eq!(media.collection_name, "images");
    assert_eq!(media.file_name, "images/promotions/banner.png");
    disk.assert_exists("images/promotions/banner.png").await;
    disk.assert_missing("images/banners/banner.png").await;
    Ok(())
}

#[laravel::test(app = image_only::registered)]
async fn a_brochure_limited_to_10_mib_of_pdf_takes_what_the_default_document_refuses(
    app: Application,
) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "su").await?;
    let pdf = |size: usize| {
        let mut pdf = PDF.to_vec();
        pdf.resize(size, b' ');
        pdf
    };
    let upload = |field: &str, name: &str, bytes: Vec<u8>| {
        authenticated(app.post(format!("/admin-era/media/banners/{field}")), &session)
            .header("Accept", "application/json")
            .attach("file", Attachment::from_data(bytes, name.to_owned()))
    };

    upload("brochure_media_id", "three.pdf", pdf(3 * 1024 * 1024))
        .await
        .assert_ok();
    upload("brochure_media_id", "limit.pdf", pdf(10240 * 1024))
        .await
        .assert_ok();
    disk.assert_exists("docs/banners/three.pdf").await;
    disk.assert_exists("docs/banners/limit.pdf").await;

    upload("manual_media_id", "manual.pdf", pdf(3 * 1024 * 1024))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.tooLarge");
    upload("brochure_media_id", "over.pdf", pdf(10240 * 1024 + 1))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.tooLarge");
    let zip = include_bytes!("../fixtures/upload.zip").to_vec();
    upload("brochure_media_id", "sample.zip", zip.clone())
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.wrongType");
    upload("manual_media_id", "sample.zip", zip).await.assert_ok();

    for name in ["manual.pdf", "over.pdf"] {
        disk.assert_missing(&format!("docs/banners/{name}")).await;
    }
    assert_eq!(app::models::Media::query().count().await?, 3);
    Ok(())
}

#[laravel::test(app = image_only::registered)]
async fn image_only_section_distinguishes_an_unknown_field_from_an_invalid_file(
    app: Application,
) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "su").await?;
    let upload = |url: &str| {
        authenticated(app.post(url), &session)
            .header("Accept", "application/json")
            .attach("file", Attachment::from_data(PDF.to_vec(), "scheda.pdf"))
    };

    upload("/admin-era/media/banners/doc_media_id").await.assert_not_found();
    upload("/admin-era/media/banners/image_media_id")
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.wrongType");

    assert_eq!(app::models::Media::query().count().await?, 0);
    disk.assert_missing("docs/banners/scheda.pdf").await;
    disk.assert_missing("images/banners/scheda.pdf").await;
    Ok(())
}

#[laravel::test(app = image_only::registered)]
async fn image_only_section_forbids_uploads_from_an_admin_outside_its_roles(app: Application) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "admin").await?;
    authenticated(app.post("/admin-era/media/banners/image_media_id"), &session)
        .header("Accept", "application/json")
        .attach("file", Attachment::fake_image("banner.png", 640, 480))
        .await
        .assert_forbidden();

    assert_eq!(app::models::Media::query().count().await?, 0);
    disk.assert_missing("images/banners/banner.png").await;
    Ok(())
}

fn banners_without_form() -> Application {
    const BANNERS: ListSection = ListSection {
        routes: SectionRoutes::list::<image_only::Banner>(),
        columns: &[],
        ..ROLES
    };
    app::testing::with_sections(&[&BANNERS]).create()
}

#[laravel::test(app = banners_without_form)]
async fn a_list_only_section_does_not_expose_its_declared_upload(app: Application) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "su").await?;
    authenticated(app.post("/admin-era/media/banners/image_media_id"), &session)
        .header("Accept", "application/json")
        .attach("file", Attachment::fake_image("banner.png", 640, 480))
        .await
        .assert_not_found();

    assert_eq!(app::models::Media::query().count().await?, 0);
    disk.assert_missing("images/banners/banner.png").await;
    Ok(())
}

#[laravel::test(app = image_only::registered)]
async fn image_only_section_ignores_client_destination_and_validation_rules(app: Application) -> laravel::Result<()> {
    use laravel::http::client::Attachment;

    let disk = laravel::storage::fake("media")?;
    let session = login(&app, "su").await?;
    let upload = |width| {
        authenticated(app.post("/admin-era/media/banners/image_media_id"), &session)
            .header("Accept", "application/json")
            .attach("file", Attachment::fake_image("banner.png", width, 10))
            .form([
                ("collection", "docs"),
                ("folder", "promotions"),
                ("maxDimension", "4000"),
                ("max_dimension", "4000"),
            ])
    };

    upload(3001)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "media.tooWide");
    assert_eq!(app::models::Media::query().count().await?, 0);
    disk.assert_missing("images/banners/banner.png").await;

    let id = uploaded_id(&upload(3000).await);
    let media = app::models::Media::find_or_fail(id).await?;
    assert_eq!(media.collection_name, "images");
    assert_eq!(media.file_name, "images/banners/banner.png");
    disk.assert_exists("images/banners/banner.png").await;
    disk.assert_missing("docs/promotions/banner.png").await;
    disk.assert_missing("images/promotions/banner.png").await;
    disk.assert_missing("docs/banners/banner.png").await;
    Ok(())
}

#[test]
fn every_section_shows_the_filters_its_model_declares_in_order() {
    let inventory: Vec<String> = SECTIONS
        .iter()
        .flat_map(|section| {
            section.search.iter().map(|field| {
                let kind = match field.kind {
                    FilterKind::Text => "text",
                    FilterKind::Number => "number",
                    FilterKind::Select(_) => "select",
                    FilterKind::Relation => "relation",
                    FilterKind::Suggest(_) => "suggest",
                    FilterKind::DateRange => "date_range",
                    FilterKind::Distinct => "distinct",
                };
                let (section, key, label) = (section.routes.key, field.key(), field.label);
                format!("{section} {key} {label} {kind} {:?}", field.roles)
            })
        })
        .collect();

    assert_eq!(
        inventory,
        [
            "articles parent_id column.parent relation []",
            "articles is_active column.isActive select []",
            "articles title column.title text []",
            "articles slug column.slug text []",
            "articles sort column.sort number []",
            "settings domain column.domain distinct []",
            "countries name column.name text []",
            "countries iso_code column.code text []",
            "news from_date list.dateFrom date_range []",
            "news to_date list.dateTo date_range []",
            "news title column.title text []",
            "news tags list.searchByTags relation []",
            "widgets code column.code text []",
            "widgets title column.title text []",
            "widgets from_date list.dateFrom date_range []",
            "widgets to_date list.dateTo date_range []",
            "widgets is_active column.isActive select []",
            "hpsliders is_active column.status select []",
            "examples article_id column.article relation []",
            r#"examples article_2_id column.article2 suggest ["su", "admin"]"#,
            "examples from_date list.dateFrom date_range []",
            "examples to_date list.dateTo date_range []",
            "examples title column.title text []",
            "examples slug column.slug text []",
            "examples sort column.sort number []",
        ]
    );
}
