use crate::common::{
    PDF, absolute, at, authenticated, ids, login, login_in_italian, primary_italian, send, single_website_locale,
    upload_media, with_store,
};
use app::models::{Article, Category, CategoryTranslation, Contact, Media, Product, ProductTranslation};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LOGIN: &str = "/admin-era/login";
const DASHBOARD: &str = "/admin-era";
const LIST: &str = "/admin-era/list/products";
const CREATE: &str = "/admin-era/create/products";
const UPLOAD: &str = "/admin-era/media/products/image_media_id";
const UPLOAD_DOC: &str = "/admin-era/media/products/doc_media_id";

fn edit(id: u64) -> String {
    format!("/admin-era/edit/products/{id}")
}

fn row(id: u64) -> String {
    format!("{LIST}/{id}")
}

fn payload(category_id: u64) -> Value {
    json!({
        "title": "Big launch",
        "subtitle": "At last",
        "slug": "launch",
        "description": "<p>A <script>alert(1)</script><strong>launch</strong></p>",
        "on_sale": true,
        "category_id": category_id,
        "code": "KIT-1",
        "ean13": "8001234567890",
        "price": "10.50",
        "full_price": "15",
        "quantity": 4,
        "quantity_step": 2,
        "min_quantity": 2,
        "max_quantity": 100,
        "permalink": "products/launch",
        "video": "3LXr89pMU2Q",
        "sort": 10,
        "is_active": true,
        "seo_title": "About it",
        "seo_description": "What it is",
        "seo_no_index": true,
        "secondary": { "it": {
            "title": "Grande lancio",
            "subtitle": "Finalmente",
            "slug": "lancio",
            "permalink": "progetti/lancio",
            "description": "<p>Un <em>lancio</em><script>alert(1)</script></p>",
            "seo_title": "Informazioni",
            "seo_description": "Che cosa è",
            "seo_no_index": false
        } }
    })
}

/// The payload with `changes` in place of its values.
fn payload_with(category_id: u64, changes: Value) -> Value {
    with(payload(category_id), changes)
}

/// What an edit cannot omit.
fn required(category_id: u64, title: &str) -> Value {
    json!({
        "title": title, "category_id": category_id, "is_active": true, "on_sale": true,
        "quantity": 4, "quantity_step": 2, "min_quantity": 2
    })
}

fn with(mut input: Value, changes: Value) -> Value {
    input
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    input
}

async fn product(title: &str, sort: Option<i32>) -> laravel::Result<Product> {
    let product = create!(Product { sort: sort }).await?;
    for (locale, prefix) in [("en", ""), ("it", "Titolo ")] {
        create!(ProductTranslation {
            product_id: product.id,
            locale: locale,
            title: format!("{prefix}{title}"),
            slug: format!("{}-{locale}", title.to_lowercase()),
            description: "<p>Text</p>",
        })
        .await?;
    }
    Ok(product)
}

async fn category(title: &str) -> laravel::Result<u64> {
    let category = create!(Category { is_active: true }).await?;
    for (locale, prefix) in [("en", ""), ("it", "Categoria ")] {
        create!(CategoryTranslation {
            category_id: category.id,
            locale: locale,
            title: format!("{prefix}{title}")
        })
        .await?;
    }
    Ok(category.id)
}

/// Every stored value of the record, and its translations.
async fn stored(id: u64) -> laravel::Result<Value> {
    let product = Product::find_or_fail(id).await?;
    let texts = product
        .translations()
        .order_by(ProductTranslation::locale)
        .get()
        .await?;
    Ok(json!([product, texts]))
}

async fn text(id: u64, locale: &str) -> laravel::Result<ProductTranslation> {
    let product = Product::find_or_fail(id).await?;
    Ok(product.translation_in(locale).await?.expect("the translation"))
}

#[laravel::test]
async fn the_list_shows_the_columns_actions_and_values(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "user").await?;
    let mut shown = product("First", Some(10)).await?;
    update!(shown {
        category_id: Some(category("Sites").await?),
        code: Some("KIT-1".to_owned()),
        price: Some("10.50".parse::<Decimal>()?),
        full_price: Some("15".parse::<Decimal>()?),
        on_sale: true,
        created_at: at("2026-12-01T08:00:00Z"),
        updated_at: at("2026-12-02T08:00:00Z")
    })
    .await?;

    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/List")
        .equals("section", json!({ "key": "products", "label": "section.products" }))
        .equals("selectable", true)
        .satisfies("columns", |columns: Vec<Value>| {
            columns
                .iter()
                .map(|column| (column["key"].as_str().unwrap(), column["orderable"] == true))
                .collect::<Vec<_>>()
                == [
                    ("id", true),
                    ("category", false),
                    ("image", false),
                    ("code", true),
                    ("title", true),
                    ("price", true),
                    ("full_price", true),
                    ("is_active", true),
                    ("on_sale", true),
                    ("sort", true),
                    ("created_at", true),
                    ("updated_at", true),
                ]
        })
        .equals("columns.5.mobile", "meta")
        .satisfies("rows.0.cells", |cells: Vec<Value>| {
            cells
                .iter()
                .filter(|cell| cell["edit"].is_object())
                .map(|cell| cell["column"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["code", "is_active", "on_sale", "sort"]
        })
        .equals("search.fields", json!([]))
        .equals("rows.0.label", "First")
        .equals("rows.0.cells.0.value", shown.id)
        .equals("rows.0.cells.1.value", "Sites")
        .equals("rows.0.cells.2.value", Value::Null)
        .equals("rows.0.cells.3.value", "KIT-1")
        .equals("rows.0.cells.4.value", "First")
        .equals("rows.0.cells.5.value", "10.50")
        .equals("rows.0.cells.6.value", "15.00")
        .equals("rows.0.cells.7.value", true)
        .equals("rows.0.cells.8.value", true)
        .equals("rows.0.cells.9.value", 10)
        .equals("rows.0.cells.10.value", "01/12/2026")
        .equals("rows.0.cells.11.value", "02/12/2026")
        .satisfies("actions", |actions: Vec<Value>| {
            actions
                .iter()
                .map(|action| action["key"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["export", "create"]
        })
        .equals("actions.0.url", Value::Null)
        .satisfies("rows.0.actions", |actions: Vec<Value>| {
            actions
                .iter()
                .map(|action| action["key"].as_str().unwrap())
                .collect::<Vec<_>>()
                == ["edit", "delete"]
        });
    Ok(())
}

#[laravel::test]
async fn no_role_sees_the_products_in_the_menu_or_on_the_dashboard(app: Application) -> laravel::Result<()> {
    Product::factory().create().await?;
    for role in ["su", "admin", "user", "Guest"] {
        let session = login(&app, role).await?;
        app.get(DASHBOARD)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .component("Admin/Dashboard")
            .missing("sectionCounts.products")
            .satisfies("sections", |sections: Vec<Value>| {
                sections.iter().all(|section| {
                    let links = section["submenu"].as_array().unwrap();
                    section["key"] != "products" && links.iter().all(|link| link["key"] != "products")
                })
            });
    }
    Ok(())
}

#[laravel::test]
async fn the_list_refuses_an_unlisted_page_size(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    for (requested, used) in [(5, 5), (7, 25)] {
        app.get(format!("{LIST}?per_page={requested}"))
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("pagination.perPage", used)
            .equals("pagination.pageSizes", json!([5, 25, 50, 100, 250, 500]));
    }
    Ok(())
}

/// A missing value sorts below every other.
#[laravel::test]
async fn the_list_sorts_by_position_first_and_by_every_orderable_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut b = product("B", Some(20)).await?;
    let mut c = product("C", None).await?;
    let mut a = product("A", Some(10)).await?;
    update!(b {
        is_active: false,
        on_sale: true,
        code: Some("B-1".to_owned()),
        price: Some(Decimal::from(10)),
        full_price: Some(Decimal::from(20)),
        created_at: at("2026-12-01T08:00:00Z"),
        updated_at: at("2026-12-06T08:00:00Z")
    })
    .await?;
    update!(c {
        created_at: at("2026-12-02T08:00:00Z"),
        updated_at: at("2026-12-05T08:00:00Z")
    })
    .await?;
    update!(a {
        code: Some("A-1".to_owned()),
        price: Some(Decimal::from(9)),
        full_price: Some(Decimal::from(30)),
        created_at: at("2026-12-03T08:00:00Z"),
        updated_at: at("2026-12-04T08:00:00Z")
    })
    .await?;
    let (a, b, c) = (a.id, b.id, c.id);

    assert_eq!(ids(&app.get(LIST).with_cookies_from(&session).await), [c, a, b]);
    for (column, ascending, descending) in [
        ("id", [b, c, a], [a, c, b]),
        ("title", [a, b, c], [c, b, a]),
        ("code", [c, a, b], [b, a, c]),
        ("price", [c, a, b], [b, a, c]),
        ("full_price", [c, b, a], [a, b, c]),
        ("sort", [c, a, b], [b, a, c]),
        ("created_at", [b, c, a], [a, c, b]),
        ("updated_at", [a, c, b], [b, c, a]),
        ("is_active", [b, c, a], [c, a, b]),
        ("on_sale", [c, a, b], [b, c, a]),
    ] {
        for (direction, expected) in [("asc", ascending), ("desc", descending)] {
            let page = app
                .get(format!("{LIST}?order_by[]={column}&order_type[]={direction}"))
                .with_cookies_from(&session)
                .await;
            assert_eq!(ids(&page), expected, "{column} {direction}");
        }
    }
    app.get(format!(
        "{LIST}?order_by[]=is_active&order_by[]=title&order_by[]=sort&order_by[]=id&order_type[]=desc"
    ))
    .with_cookies_from(&session)
    .await
    .assert_inertia()
    .satisfies("columns", |columns: Vec<Value>| {
        columns
            .iter()
            .filter(|column| !column["sortDirection"].is_null())
            .map(|column| column["key"].as_str().unwrap())
            .collect::<Vec<_>>()
            == ["title", "is_active", "sort"]
    });
    let mut tied = Product::find_or_fail(c).await?;
    update!(tied { sort: Some(10) }).await?;
    assert_eq!(ids(&app.get(LIST).with_cookies_from(&session).await), [c, a, b]);
    Ok(())
}

#[laravel::test]
async fn guests_and_admin_users_without_the_role_are_refused(app: Application) -> laravel::Result<()> {
    let sites = category("Sites").await?;
    let id = product("Kept", Some(1)).await?.id;
    let before = stored(id).await?;
    let requests = [
        app.get(LIST),
        app.get(CREATE),
        app.get(edit(id)),
        app.post(CREATE).json(payload(sites)),
        app.put(edit(id)).json(payload(sites)),
        app.patch(row(id)).json(json!({ "field": "sort", "value": 3 })),
        app.delete(row(id)),
        app.delete(LIST).json(json!({ "ids": [id] })),
    ];
    for request in [
        app.get(LIST),
        app.get(CREATE),
        app.get(edit(id)),
        app.post(CREATE),
        app.put(edit(id)),
        app.patch(row(id)),
        app.delete(row(id)),
        app.delete(LIST),
    ] {
        request.await.assert_redirect_to(LOGIN);
    }
    let session = login(&app, "Guest").await?;
    for (place, request) in requests.into_iter().enumerate() {
        let response = authenticated(request, &session).await;
        if place < 5 {
            response.assert_redirect_to(DASHBOARD);
        } else {
            response.assert_forbidden();
        }
    }
    authenticated(app.post(UPLOAD), &session).await.assert_forbidden();
    assert_eq!(Product::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn every_allowed_role_may_do_every_action(app: Application) -> laravel::Result<()> {
    let sites = category("Sites").await?;
    for role in ["su", "admin", "user"] {
        let session = login(&app, role).await?;
        for page in [LIST, CREATE] {
            app.get(page).with_cookies_from(&session).await.assert_ok();
        }
        authenticated(app.post(CREATE).json(payload(sites)), &session)
            .await
            .assert_redirect();
        let id = Product::query().sole().await?.id;
        app.get(edit(id)).with_cookies_from(&session).await.assert_ok();
        authenticated(app.put(edit(id)).json(payload(sites)), &session)
            .await
            .assert_redirect_to(edit(id));
        authenticated(
            app.patch(row(id))
                .from(LIST)
                .json(json!({ "field": "sort", "value": 3 })),
            &session,
        )
        .await
        .assert_redirect_to(LIST);
        assert_eq!(Product::find_or_fail(id).await?.sort, Some(3), "{role}");
        authenticated(app.delete(row(id)).from(LIST), &session)
            .await
            .assert_redirect_to(LIST);
        let selected = [product("One", None).await?.id, product("Two", None).await?.id];
        authenticated(app.delete(LIST).from(LIST).json(json!({ "ids": selected })), &session)
            .await
            .assert_redirect_to(LIST);
        app.assert_database_empty("products").await;
        app.assert_database_empty("product_translations").await;
    }
    Ok(())
}

#[laravel::test]
async fn deleting_a_product_leaves_the_others_and_the_contact_that_asked_for_it(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let sites = category("Sites").await?;
    let kept = product("Kept", Some(1)).await?;
    let single = product("Single", Some(2)).await?;
    let selected = [product("One", None).await?, product("Two", None).await?];
    let request = create!(Contact::factory() { request_product_id: Some(single.id) }).await?;
    let before = stored(kept.id).await?;

    for request in [
        app.get(edit(999_999)),
        app.put(edit(999_999)).json(payload(sites)),
        app.delete(row(999_999)),
    ] {
        authenticated(request, &session).await.assert_not_found();
    }
    authenticated(app.delete(row(single.id)), &session)
        .await
        .assert_redirect();
    assert_eq!(Product::query().count().await?, 3);
    let chosen: Vec<_> = selected.iter().map(|product| product.id).collect();
    authenticated(app.delete(LIST).json(json!({ "ids": chosen })), &session)
        .await
        .assert_redirect();

    assert_eq!(Product::query().sole().await?.id, kept.id);
    assert_eq!(stored(kept.id).await?, before);
    assert_eq!(Contact::find_or_fail(request.id).await?.request_product_id, None);
    Ok(())
}

#[laravel::test(app = with_store)]
async fn the_form_draws_the_field_spec(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (sites, apps) = (category("Sites").await?, category("Apps").await?);
    assert!(product("Stored", None).await?.is_active, "the database default");
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "products")
        .satisfies("fields", |fields: Vec<Value>| {
            fields
                .iter()
                .map(|field| {
                    json!([
                        field["key"],
                        field["kind"],
                        field["label"],
                        field["required"],
                        field["perLocale"],
                        field["tab"]
                    ])
                })
                .collect::<Vec<_>>()
                == [
                    json!(["on_sale", "checkbox", "field.onSale", false, false, "content"]),
                    json!(["category_id", "select", "field.category", true, false, "content"]),
                    json!(["code", "input", "field.sku", false, false, "content"]),
                    json!(["ean13", "input", "field.ean13", false, false, "content"]),
                    json!(["price", "decimal", "field.price", false, false, "content"]),
                    json!(["full_price", "decimal", "field.fullPrice", false, false, "content"]),
                    json!(["title", "input", "field.title", true, true, "content"]),
                    json!(["slug", "clearableInput", "field.slug", false, true, "content"]),
                    json!(["permalink", "input", "field.permalink", false, true, "content"]),
                    json!(["subtitle", "input", "field.subtitle", false, true, "content"]),
                    json!(["description", "richText", "field.description", false, true, "content"]),
                    json!(["image_media_id", "imageUpload", "field.image", false, false, "content"]),
                    json!(["doc_media_id", "documentUpload", "field.doc", false, false, "content"]),
                    json!(["video", "input", "field.video", false, false, "content"]),
                    json!(["quantity", "integer", "field.quantity", true, false, "content"]),
                    json!([
                        "quantity_step",
                        "integer",
                        "field.quantityStep",
                        false,
                        false,
                        "content"
                    ]),
                    json!(["min_quantity", "integer", "field.minQuantity", false, false, "content"]),
                    json!(["max_quantity", "integer", "field.maxQuantity", false, false, "content"]),
                    json!(["sort", "integer", "field.sort", false, false, "content"]),
                    json!(["is_active", "checkbox", "field.isActive", false, false, "content"]),
                    json!(["seo_title", "countedText", "seo.title", false, true, "seo"]),
                    json!(["seo_description", "countedText", "seo.description", false, true, "seo"]),
                    json!(["seo_no_index", "switch", "seo.noIndex", false, true, "seo"]),
                ]
        })
        .satisfies("fields", |fields: Vec<Value>| {
            fields
                .iter()
                .filter(|field| field["span"].is_number())
                .map(|field| {
                    json!([
                        field["key"],
                        field["span"],
                        field["step"],
                        field["extraMsg"],
                        field["tip"]
                    ])
                })
                .collect::<Vec<_>>()
                == [
                    json!(["code", 6, null, null, null]),
                    json!(["ean13", 6, null, null, null]),
                    json!(["price", 6, "0.01", null, null]),
                    json!(["full_price", 6, "0.01", null, "form.fullPriceHint"]),
                    json!(["quantity", 6, null, null, null]),
                    json!(["quantity_step", 6, null, null, "form.quantityStepHint"]),
                    json!(["min_quantity", 6, null, null, "form.minQuantityHint"]),
                    json!(["max_quantity", 6, null, null, "form.maxQuantityHint"]),
                    json!(["sort", 6, null, null, null]),
                    json!(["is_active", 6, null, null, null]),
                ]
        })
        .equals(
            "fields.1.options",
            json!([{ "value": apps, "label": "Apps" }, { "value": sites, "label": "Sites" }]),
        )
        .equals("values.category_id", Value::Null)
        .equals("values.title", "")
        .equals("values.on_sale", false)
        .equals("values.price", Value::Null)
        .equals("values.quantity", 0)
        .equals("values.quantity_step", 1)
        .equals("values.min_quantity", 1)
        .equals("values.max_quantity", Value::Null)
        .equals("values.sort", Value::Null)
        .equals("values.is_active", false)
        .equals("values.seo_no_index", false);
    Ok(())
}

#[laravel::test(app = with_store)]
async fn a_product_is_created_and_reopened_with_both_languages(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let sites = category("Sites").await?;
    let response = authenticated(app.post(CREATE).json(payload(sites)), &session).await;
    let created = Product::query().sole().await?;
    response.assert_redirect_to(edit(created.id));
    assert_eq!(
        (created.category_id, created.sort, created.is_active),
        (Some(sites), Some(10), true)
    );

    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("title", "Big launch")
        .equals("values.category_id", sites)
        .equals("values.title", "Big launch")
        .equals("values.subtitle", "At last")
        .equals("values.slug", "launch")
        .equals("values.description", "<p>A <strong>launch</strong></p>")
        .equals("values.on_sale", true)
        .equals("values.code", "KIT-1")
        .equals("values.ean13", "8001234567890")
        .equals("values.price", "10.50")
        .equals("values.full_price", "15.00")
        .equals("values.quantity", 4)
        .equals("values.quantity_step", 2)
        .equals("values.min_quantity", 2)
        .equals("values.max_quantity", 100)
        .equals("values.permalink", "products/launch")
        .equals("values.video", "3LXr89pMU2Q")
        .equals("values.sort", 10)
        .equals("values.is_active", true)
        .equals("values.seo_title", "About it")
        .equals("values.seo_description", "What it is")
        .equals("values.seo_no_index", true)
        .equals("values.secondary.it.title", "Grande lancio")
        .equals("values.secondary.it.subtitle", "Finalmente")
        .equals("values.secondary.it.slug", "lancio")
        .equals("values.secondary.it.description", "<p>Un <em>lancio</em></p>")
        .equals("values.secondary.it.permalink", "progetti/lancio")
        .equals("values.secondary.it.seo_title", "Informazioni")
        .equals("values.secondary.it.seo_description", "Che cosa è")
        .equals("values.secondary.it.seo_no_index", false);
    Ok(())
}

#[laravel::test(app = with_store)]
async fn an_edit_keeps_what_it_omits_and_clears_what_it_empties(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let sites = category("Sites").await?;
    authenticated(app.post(CREATE).json(payload(sites)), &session)
        .await
        .assert_redirect();
    let mut created = Product::query().sole().await?;
    let id = created.id;
    let url = edit(id);
    let long_ago = at("2026-12-01T08:00:00Z");
    assert!(created.created_at > long_ago && created.updated_at > long_ago);
    update!(created {
        created_at: long_ago,
        updated_at: long_ago
    })
    .await?;
    let mut expected = stored(id).await?;

    authenticated(app.put(&url).json(required(sites, "Big launch")), &session)
        .await
        .assert_redirect_to(&url);
    let saved = stored(id).await?;
    expected[0]["updated_at"] = saved[0]["updated_at"].clone();
    expected[1][0]["updated_at"] = saved[1][0]["updated_at"].clone();
    assert_eq!(saved, expected);

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised", "is_active": false, "on_sale": false, "category_id": sites, "code": "", "ean13": "", "price": "", "full_price": "",
            "quantity": 0, "quantity_step": 1, "min_quantity": 1, "max_quantity": "", "permalink": "", "subtitle": "", "description": "",
            "video": "", "sort": null,
            "seo_title": "", "seo_description": "", "seo_no_index": false,
            "secondary": { "it": { "title": "Rivista", "subtitle": "", "permalink": "", "description": "", "seo_no_index": true } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    let saved = Product::find_or_fail(id).await?;
    assert_eq!((saved.sort, saved.is_active, saved.on_sale), (None, false, false));
    assert_eq!(
        (saved.code, saved.ean13, saved.price, saved.full_price),
        (None, None, None, None)
    );
    assert_eq!((saved.quantity, saved.max_quantity), (0, None));
    assert!(saved.created_at == long_ago && saved.updated_at > long_ago);
    assert_eq!(saved.video, None);
    let (en, it) = (text(id, "en").await?, text(id, "it").await?);
    assert_eq!((en.permalink, it.permalink), (None, None), "the category has no slug");
    assert_eq!((en.title.as_str(), en.slug.as_deref()), ("Revised", Some("launch")));
    assert_eq!((en.seo_title, en.seo_description, en.seo_no_index), (None, None, false));
    for text in [en.subtitle, en.description, it.subtitle, it.description] {
        assert!(text.is_none_or(|text| text.is_empty()));
    }
    assert_eq!((it.title.as_str(), it.slug.as_deref()), ("Rivista", Some("lancio")));
    assert_eq!((it.seo_title.as_deref(), it.seo_no_index), (Some("Informazioni"), true));

    authenticated(
        app.put(&url).json(json!({
            "title": "Revised", "is_active": true, "on_sale": false, "category_id": sites, "quantity": 0, "quantity_step": 1, "min_quantity": 1,
            "secondary": { "it": {
                "title": "", "subtitle": "", "slug": "", "description": "", "permalink": "",
                "seo_title": "", "seo_description": "", "seo_no_index": false
            } }
        })),
        &session,
    )
    .await
    .assert_redirect_to(&url);
    assert!(Product::find_or_fail(id).await?.translation_in("it").await?.is_none());
    assert_eq!(text(id, "en").await?.title, "Revised");
    Ok(())
}

#[laravel::test]
async fn editing_one_language_leaves_the_other_unchanged(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let sites = category("Sites").await?;
    let id = product("Launch", Some(1)).await?.id;
    let (en, it) = (text(id, "en").await?, text(id, "it").await?);

    authenticated(
        app.put(edit(id)).json(with(
            required(sites, "Changed"),
            json!({ "description": "<p>Changed</p>" }),
        )),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    assert_eq!(json!(text(id, "it").await?), json!(it));

    authenticated(
        app.put(edit(id)).json(with(
            required(sites, &en.title),
            json!({
                "description": en.description,
                "secondary": { "it": { "title": "Cambiata", "description": "<p>Cambiata</p>" } }
            }),
        )),
        &session,
    )
    .await
    .assert_redirect_to(edit(id));
    let kept = text(id, "en").await?;
    assert_eq!(
        (kept.title, kept.slug, kept.description),
        (en.title, en.slug, en.description)
    );
    assert_eq!(text(id, "it").await?.title, "Cambiata");
    Ok(())
}

#[laravel::test]
async fn a_blank_slug_comes_from_the_title_and_takes_the_first_free_suffix_of_its_language(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let sites = category("Sites").await?;
    let untitled =
        json!({ "code": "", "ean13": "", "slug": "", "secondary": { "it": { "title": "Big launch", "slug": "" } } });
    for expected in ["big-launch", "big-launch-2"] {
        authenticated(app.post(CREATE).json(payload_with(sites, untitled.clone())), &session)
            .await
            .assert_redirect();
        let id = Product::query().order_by(Product::id.desc()).first_or_fail().await?.id;
        for locale in ["en", "it"] {
            assert_eq!(text(id, locale).await?.slug.as_deref(), Some(expected), "{locale}");
        }
    }
    let id = Product::query().order_by(Product::id.desc()).first_or_fail().await?.id;
    let save = |changes: Value| {
        authenticated(
            app.put(edit(id)).from(&edit(id)).json(payload_with(sites, changes)),
            &session,
        )
    };

    save(json!({ "slug": "chosen", "title": "Other" }))
        .await
        .assert_redirect_to(edit(id));
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("chosen"));
    save(json!({ "slug": "", "title": "Other" }))
        .await
        .assert_redirect_to(edit(id));
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("other"));
    for (changes, field) in [
        (json!({ "slug": "big-launch" }), "slug"),
        (json!({ "slug": "Not a slug" }), "slug"),
        (
            json!({ "secondary": { "it": { "title": "Altro", "slug": "big-launch" } } }),
            "secondary.it.slug",
        ),
    ] {
        save(changes).await.assert_invalid(&[field]);
    }
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("other"));
    Ok(())
}

#[laravel::test(app = with_store)]
async fn invalid_values_are_refused_and_change_nothing(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let sites = category("Sites").await?;
    let id = product("Kept", Some(5)).await?.id;
    let before = stored(id).await?;
    let long = json!("x".repeat(256));

    for (field, value) in [
        ("category_id", json!(999_999)),
        ("category_id", json!("first")),
        ("category_id", Value::Null),
        ("code", long.clone()),
        ("ean13", json!("80012345678901")),
        ("price", json!(-1)),
        ("price", json!("10.555")),
        ("price", json!("100000000")),
        ("full_price", json!("dear")),
        ("quantity", Value::Null),
        ("quantity", json!(-1)),
        ("quantity_step", Value::Null),
        ("quantity_step", json!(-1)),
        ("min_quantity", Value::Null),
        ("min_quantity", json!("few")),
        ("min_quantity", json!(-1)),
        ("max_quantity", json!(-1)),
        ("title", Value::Null),
        ("title", json!(" ")),
        ("title", long.clone()),
        ("subtitle", long.clone()),
        ("slug", long.clone()),
        ("video", long.clone()),
        ("permalink", long.clone()),
        ("sort", json!(-1)),
        ("sort", json!("first")),
        ("seo_title", long.clone()),
        ("seo_description", long.clone()),
    ] {
        for request in [app.post(CREATE).from(CREATE), app.put(edit(id)).from(&edit(id))] {
            authenticated(request.json(payload_with(sites, json!({ field: value }))), &session)
                .await
                .assert_invalid(&[field]);
        }
    }
    for (secondary, field) in [
        (json!({ "title": "", "subtitle": "Senza" }), "secondary.it.title"),
        (json!({ "title": long }), "secondary.it.title"),
        (json!({ "title": "Titolo", "subtitle": long }), "secondary.it.subtitle"),
        (
            json!({ "title": "Titolo", "permalink": long }),
            "secondary.it.permalink",
        ),
        (
            json!({ "title": "Titolo", "seo_title": long }),
            "secondary.it.seo_title",
        ),
        (
            json!({ "title": "Titolo", "seo_description": long }),
            "secondary.it.seo_description",
        ),
    ] {
        authenticated(
            app.put(edit(id))
                .from(&edit(id))
                .json(payload_with(sites, json!({ "secondary": { "it": secondary } }))),
            &session,
        )
        .await
        .assert_invalid(&[field]);
    }
    authenticated(
        app.post(CREATE)
            .from(CREATE)
            .json(payload_with(sites, json!({ "category_id": 999_999 }))),
        &session,
    )
    .await
    .assert_invalid_messages(&[("category_id", "form.invalidCategory")]);

    assert_eq!(Product::query().count().await?, 1);
    assert_eq!(stored(id).await?, before);
    Ok(())
}

#[laravel::test]
async fn each_save_shows_its_notice(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let sites = category("Sites").await?;
    let created = json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "Big launch" } });
    let updated = json!({ "kind": "success", "label": "message.dataUpdated", "params": {} });

    authenticated(app.post(CREATE).json(payload(sites)), &session)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .flash("notice", created);
    let id = Product::query().sole().await?.id;
    for request in [
        app.put(edit(id)).json(payload(sites)),
        app.patch(row(id))
            .from(LIST)
            .json(json!({ "field": "sort", "value": 3 })),
    ] {
        authenticated(request, &session)
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("notice", updated.clone());
    }
    Ok(())
}

#[laravel::test]
async fn inline_edits_change_only_their_column(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let id = product("Inline", Some(1)).await?.id;
    create!(Product {
        code: Some("TAKEN".to_owned())
    })
    .await?;
    let patch = |field: &str, value: Value| {
        authenticated(
            app.patch(row(id))
                .from(LIST)
                .json(json!({ "field": field, "value": value })),
            &session,
        )
    };

    let mut expected = stored(id).await?;
    for (field, value) in [
        ("is_active", json!(false)),
        ("sort", json!(7)),
        ("is_active", json!(true)),
        ("on_sale", json!(true)),
        ("code", json!("KIT-9")),
        ("code", Value::Null),
    ] {
        patch(field, value.clone()).await.assert_redirect_to(LIST);
        let saved = stored(id).await?;
        expected[0][field] = value;
        expected[0]["updated_at"] = saved[0]["updated_at"].clone();
        assert_eq!(saved, expected, "{field}");
    }

    for (field, value, message) in [
        ("sort", json!(-1), "list.sortInvalid"),
        ("sort", json!(""), "list.sortInvalid"),
        ("is_active", json!("maybe"), "list.booleanInvalid"),
        ("on_sale", json!("maybe"), "list.booleanInvalid"),
        ("code", json!("TAKEN"), "list.codeTaken"),
    ] {
        patch(field, value).await.assert_invalid_messages(&[(field, message)]);
    }
    for field in [
        "title",
        "slug",
        "price",
        "full_price",
        "category_id",
        "image_media_id",
        "created_at",
    ] {
        patch(field, json!("x")).await.assert_forbidden();
    }
    assert_eq!(stored(id).await?, expected);
    Ok(())
}

#[laravel::test]
async fn the_form_attaches_keeps_replaces_and_clears_the_image_and_the_document(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = login(&app, "user").await?;
    let sites = category("Sites").await?;
    let pdf = |name: &str| Attachment::from_data(PDF.to_vec(), name.to_owned());
    let image = |name: &str| Attachment::fake_image(name, 64, 48);
    send(&app, &session, UPLOAD, pdf("scheda.pdf"))
        .await
        .assert_invalid(&["file"]);
    let images = [
        upload_media(&app, &session, UPLOAD, image("first.png")).await,
        upload_media(&app, &session, UPLOAD, image("second.png")).await,
    ];
    let docs = [
        upload_media(&app, &session, UPLOAD_DOC, pdf("first.pdf")).await,
        upload_media(&app, &session, UPLOAD_DOC, pdf("second.pdf")).await,
    ];
    let taken = upload_media(&app, &session, UPLOAD, image("taken.png")).await;
    create!(Article::factory() { image_media_id: Some(taken) }).await?;

    for (field, refused) in [
        ("image_media_id", taken),
        ("image_media_id", docs[0]),
        ("image_media_id", 999_999),
        ("doc_media_id", images[0]),
        ("doc_media_id", 999_999),
    ] {
        authenticated(
            app.post(CREATE).json(payload_with(sites, json!({ field: refused }))),
            &session,
        )
        .await
        .assert_invalid(&[field]);
    }
    app.assert_database_empty("products").await;

    let both = |image: Value, doc: Value| payload_with(sites, json!({ "image_media_id": image, "doc_media_id": doc }));
    authenticated(app.post(CREATE).json(both(json!(images[0]), json!(docs[0]))), &session)
        .await
        .assert_redirect();
    let id = Product::query().sole().await?.id;
    app.get(edit(id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("values.image_media_id", images[0])
        .equals("values.doc_media_id", docs[0])
        .equals("fields.11.uploadUrl", absolute(UPLOAD))
        .equals("fields.11.stored.name", "first.png")
        .equals("fields.12.uploadUrl", absolute(UPLOAD_DOC))
        .equals("fields.12.stored.name", "first.pdf")
        .equals("fields.11.extensions", json!(["jpeg", "jpg", "png", "gif", "webp"]))
        .equals("fields.11.maxKilobytes", 2048)
        .equals("fields.11.maxDimension", 3000)
        .equals("fields.12.extensions", json!(["pdf", "zip", "doc"]))
        .equals("fields.12.maxKilobytes", 2048);
    app.get(LIST).with_cookies_from(&session).await.assert_inertia().equals(
        "rows.0.cells.2.value",
        json!({
            "thumbnail": absolute(&format!("/media/images/cache/products/first.png-{}-admin.jpg", images[0])),
            "url": absolute("/media/images/products/first.png"),
        }),
    );

    // Omitted, replaced, cleared.
    for (input, expected) in [
        (payload(sites), (Some(images[0]), Some(docs[0]))),
        (both(json!(images[1]), json!(docs[1])), (Some(images[1]), Some(docs[1]))),
        (both(json!(images[1]), Value::Null), (Some(images[1]), None)),
        (both(Value::Null, Value::Null), (None, None)),
    ] {
        authenticated(app.put(edit(id)).json(input), &session)
            .await
            .assert_redirect_to(edit(id));
        let saved = Product::find_or_fail(id).await?;
        assert_eq!((saved.image_media_id, saved.doc_media_id), expected);
    }

    authenticated(app.put(edit(id)).json(both(json!(images[0]), json!(docs[0]))), &session)
        .await
        .assert_redirect_to(edit(id));
    authenticated(app.delete(row(id)), &session).await.assert_redirect();
    disk.assert_exists("images/products/first.png").await;
    assert_eq!(Media::query().count().await?, 5);

    let detached = product("Detached", None).await?.id;
    authenticated(
        app.put(edit(detached)).json(both(json!(images[0]), json!(docs[0]))),
        &session,
    )
    .await
    .assert_redirect_to(edit(detached));
    for media in [images[0], docs[0]] {
        Media::find_or_fail(media).await?.delete().await?;
    }
    let saved = Product::find_or_fail(detached).await?;
    assert_eq!((saved.image_media_id, saved.doc_media_id), (None, None));
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn the_list_shows_the_primary_language_whatever_the_admin_speaks(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let mut shown = product("Launch", Some(1)).await?;
    update!(shown {
        category_id: Some(category("Sites").await?)
    })
    .await?;
    app.get(LIST)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("rows.0.label", "Titolo Launch")
        .equals("rows.0.cells.1.value", "Categoria Sites")
        .equals("rows.0.cells.4.value", "Titolo Launch");
    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn a_website_with_one_language_has_no_second_panel(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let sites = category("Sites").await?;
    authenticated(app.post(CREATE).json(payload(sites)), &session)
        .await
        .assert_redirect();
    let created = Product::query().sole().await?;
    app.get(edit(created.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("locales", json!(["en"]))
        .missing("values.secondary");
    assert_eq!(created.translations().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_factory_makes_an_active_product_with_a_position_and_its_text(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    assert!(product.is_active);
    assert!(
        product
            .code
            .is_some_and(|code| code.len() == 5 && code.parse::<u32>().is_ok())
    );
    assert!(product.sort.is_some_and(|sort| (1..=10).contains(&sort)));
    let text = text(product.id, "en").await?;
    assert!(!text.title.is_empty());
    assert!(text.slug.is_some_and(|slug| !slug.is_empty()));
    assert!(text.description.is_some_and(|description| !description.is_empty()));
    Ok(())
}

#[laravel::test]
async fn deleting_a_category_leaves_its_products_without_one(_app: Application) -> laravel::Result<()> {
    let removed = Category::factory().create().await?;
    let mut filed = product("Filed", None).await?;
    update!(filed {
        category_id: Some(removed.id)
    })
    .await?;

    removed.delete().await?;

    assert_eq!(Product::find_or_fail(filed.id).await?.category_id, None);
    assert_eq!(CategoryTranslation::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_sku_and_an_ean13_belong_to_one_product_and_many_have_none(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let sites = category("Sites").await?;
    authenticated(app.post(CREATE).json(payload(sites)), &session)
        .await
        .assert_redirect();
    let id = Product::query().sole().await?.id;

    authenticated(app.put(edit(id)).json(payload(sites)), &session)
        .await
        .assert_redirect_to(edit(id));
    authenticated(app.post(CREATE).json(payload(sites)), &session)
        .await
        .assert_invalid_messages(&[("code", "list.codeTaken"), ("ean13", "list.ean13Taken")]);
    for _ in 0..2 {
        authenticated(
            app.post(CREATE).json(payload_with(
                sites,
                json!({ "code": "", "ean13": "", "slug": "", "secondary": null }),
            )),
            &session,
        )
        .await
        .assert_redirect();
    }
    assert_eq!(Product::query().filter(Product::code.is_null()).count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn a_missing_price_is_not_a_price_of_zero(app: Application) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let sites = category("Sites").await?;
    let id = product("Priced", None).await?.id;
    for (price, stored, shown) in [
        (json!("0"), Some(Decimal::from(0)), json!("0.00")),
        (json!(""), None, Value::Null),
        (json!("99999999.99"), Some("99999999.99".parse()?), json!("99999999.99")),
        (Value::Null, None, Value::Null),
    ] {
        authenticated(
            app.put(edit(id)).json(payload_with(sites, json!({ "price": price }))),
            &session,
        )
        .await
        .assert_redirect_to(edit(id));
        assert_eq!(Product::find_or_fail(id).await?.price, stored);
        app.get(LIST)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("rows.0.cells.5.value", shown);
    }
    Ok(())
}

fn without_store() -> Application {
    app::testing::configure()
        .with_env("ERACMS_STORE_ENABLED", "false")
        .create()
}

#[laravel::test(app = without_store)]
async fn without_the_store_the_form_has_no_quantities_and_keeps_the_stored_ones(
    app: Application,
) -> laravel::Result<()> {
    let session = login(&app, "user").await?;
    let sites = category("Sites").await?;
    app.get(CREATE)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            fields.len() == 19
                && !fields
                    .iter()
                    .any(|field| field["key"].as_str().unwrap().contains("quantity"))
        });

    authenticated(app.post(CREATE).json(payload(sites)), &session)
        .await
        .assert_redirect();
    let mut created = Product::query().sole().await?;
    let quantities = |product: &Product| {
        (
            product.quantity,
            product.quantity_step,
            product.min_quantity,
            product.max_quantity,
        )
    };
    assert_eq!(quantities(&created), (1, 1, 1, None));

    update!(created {
        quantity: 9,
        max_quantity: Some(50)
    })
    .await?;
    authenticated(
        app.put(edit(created.id))
            .json(json!({ "title": "Big launch", "category_id": sites, "is_active": true, "on_sale": false })),
        &session,
    )
    .await
    .assert_redirect_to(edit(created.id));
    assert_eq!(
        quantities(&Product::find_or_fail(created.id).await?),
        (9, 1, 1, Some(50))
    );
    Ok(())
}

#[laravel::test]
async fn a_blank_permalink_is_generated_once_its_category_has_a_slug(app: Application) -> laravel::Result<()> {
    let session = login(&app, "admin").await?;
    let (sites, tools) = (category("Sites").await?, category("Tools").await?);
    let give_slug = async |category_id: u64, locale: &str, slug: &str| -> laravel::Result<()> {
        let category = Category::find_or_fail(category_id).await?;
        let mut text = category.translation_in(locale).await?.expect("the translation");
        update!(text {
            slug: Some(slug.to_owned())
        })
        .await
    };
    give_slug(sites, "en", "sites").await?;
    give_slug(tools, "en", "tools").await?;
    give_slug(tools, "it", "strumenti").await?;

    let blank = |category_id: u64| {
        payload_with(
            category_id,
            json!({ "permalink": "", "secondary": { "it": { "title": "Grande lancio", "slug": "lancio" } } }),
        )
    };
    authenticated(app.post(CREATE).json(blank(sites)), &session)
        .await
        .assert_redirect();
    let id = Product::query().sole().await?.id;
    let permalinks =
        async || -> laravel::Result<_> { Ok((text(id, "en").await?.permalink, text(id, "it").await?.permalink)) };
    assert_eq!(permalinks().await?, (Some("products/sites/launch".to_owned()), None));

    // The save moves the product: the blank Italian address follows the new category, the English one stays.
    let mut moved = required(tools, "Big launch");
    moved["slug"] = json!("renamed");
    moved["secondary"] = json!({ "it": { "title": "Grande lancio" } });
    authenticated(app.put(edit(id)).json(moved), &session)
        .await
        .assert_redirect();
    assert_eq!(text(id, "en").await?.slug.as_deref(), Some("renamed"));
    assert_eq!(
        permalinks().await?,
        (
            Some("products/sites/launch".to_owned()),
            Some("prodotti/strumenti/lancio".to_owned())
        )
    );

    authenticated(app.put(edit(id)).json(blank(tools)), &session)
        .await
        .assert_redirect();
    assert_eq!(
        text(id, "en").await?.permalink.as_deref(),
        Some("products/tools/launch")
    );

    // A permalink holds 255 characters: a longer address is not written.
    let long = with(blank(tools), json!({ "slug": "a".repeat(250) }));
    authenticated(app.put(edit(id)).json(long), &session)
        .await
        .assert_redirect();
    assert_eq!(text(id, "en").await?.permalink, None);
    Ok(())
}
