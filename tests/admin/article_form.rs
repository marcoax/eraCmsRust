use std::sync::{Arc, Mutex};

use crate::common::{absolute, article, edit_article as edit, italian_superuser as logged_in, single_website_locale};
use app::models::{Article, ArticleInput, ArticleTextInput, ArticleTranslation, Domain, TranslationBuilder, sent};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::validation::Sometimes::Present;
use serde_json::Value;

const LOGIN: &str = "/admin-era/login";
const LIST: &str = "/admin-era/list/articles";
const CREATE: &str = "/admin-era/create/articles";

/// What the page posts when every field is filled in correctly.
fn filled_in() -> Vec<(&'static str, String)> {
    [
        ("color", "#1a2b3c"),
        ("menu_title", "Chi siamo"),
        ("title", "Chi siamo davvero"),
        ("subtitle", "La nostra storia"),
        ("slug", "chi-siamo"),
        ("link", "https://example.com/storia"),
        ("video", "https://www.youtube.com/watch?v=abc"),
        ("top_menu", "0"),
        ("sort", "7"),
        ("is_active", "1"),
    ]
    .map(|(name, value)| (name, value.to_owned()))
    .into()
}

async fn title_of(id: u64) -> laravel::Result<String> {
    Ok(Article::query()
        .with_translation()
        .find_or_fail(id)
        .await?
        .translation
        .title
        .clone())
}

fn without(key: &str) -> Vec<(&'static str, String)> {
    filled_in().into_iter().filter(|(name, _)| *name != key).collect()
}

#[laravel::test]
async fn a_guest_is_sent_to_the_admin_login_for_the_form_and_its_writes(app: Application) -> laravel::Result<()> {
    let contacts = Article::compose(article("Contatti", 0)).await?;

    app.get(CREATE).await.assert_redirect_to(LOGIN);
    app.post(CREATE).form(filled_in()).await.assert_redirect_to(LOGIN);
    app.get(edit(contacts.id)).await.assert_redirect_to(LOGIN);
    app.put(edit(contacts.id))
        .form(filled_in())
        .await
        .assert_redirect_to(LOGIN);

    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(title_of(contacts.id).await?, "Contatti");

    Ok(())
}

#[laravel::test]
async fn form_writes_without_a_valid_csrf_token_are_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 0)).await?;

    for token in [None, Some("forged")] {
        for request in [app.post(CREATE), app.put(edit(contacts.id))] {
            let request = request
                .form(filled_in())
                .with_cookies_from(&login)
                .header("sec-fetch-site", "same-origin");
            let request = match token {
                Some(token) => request.header("X-CSRF-TOKEN", token),
                None => request,
            };
            request.await.assert_forbidden();
        }
    }

    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(title_of(contacts.id).await?, "Contatti");

    Ok(())
}

#[laravel::test]
async fn the_create_page_preserves_the_list_query_and_shows_the_initial_values(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    app.get(format!("{CREATE}?title=chi&page=2"))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("section", "articles")
        .equals("title", Value::Null)
        .equals("method", "post")
        .equals("action", absolute(&format!("{CREATE}?title=chi&page=2")))
        .equals("listUrl", absolute(&format!("{LIST}?title=chi&page=2")))
        .equals("createUrl", absolute(&format!("{CREATE}?title=chi&page=2")))
        .equals("pageUrl", Value::Null)
        .equals("values.title", "")
        .equals("values.top_menu", true)
        .equals("values.is_active", false)
        .equals("values.template_id", Value::Null)
        .equals("values.sort", Value::Null)
        .equals("values.footer_menu", false)
        .equals("values.ignore_slug_translation", false)
        .equals("values.image_media_id", Value::Null)
        .equals("values.doc_media_id", Value::Null)
        .equals("values.seo_title", Value::Null)
        .equals("values.seo_description", Value::Null)
        .equals("values.seo_no_index", false);

    Ok(())
}

/// The form's whole `fields`: `parents` are the options of the parent tree.
fn declared_fields(parents: Value) -> Value {
    let plain = |key: &str, kind: &str, label: &str, per_locale: bool| {
        json!({
            "key": key, "kind": kind, "label": label, "required": false, "perLocale": per_locale,
            "width": null, "modalWidth": null, "tab": "content",
        })
    };
    let with = |mut field: Value, changes: Value| {
        field
            .as_object_mut()
            .unwrap()
            .extend(changes.as_object().unwrap().clone());
        field
    };
    let in_row = |field: Value, row: u8, span: u8| with(field, json!({ "row": row, "span": span }));
    let upload = |key: &str, kind: &str, label: &str, changes: Value| {
        let shared = json!({
            "uploadUrl": absolute(&format!("/admin-era/media/articles/{key}")), "maxKilobytes": 2048, "stored": null,
        });
        with(with(plain(key, kind, label, false), shared), changes)
    };

    json!([
        with(
            plain("parent_id", "parentTree", "field.parent", false),
            json!({ "options": parents })
        ),
        plain("color", "colour", "field.color", false),
        with(
            plain("template_id", "select", "field.template", false),
            json!({ "options": [] })
        ),
        plain("menu_title", "input", "field.menuTitle", true),
        with(
            plain("title", "input", "field.title", true),
            json!({ "required": true })
        ),
        in_row(plain("subtitle", "input", "field.subtitle", true), 5, 6),
        in_row(plain("slug", "clearableInput", "field.slug", true), 5, 6),
        plain("description", "richText", "field.description", true),
        plain("abstract", "richText", "field.additional", true),
        with(
            plain("link", "link", "field.extUrl", false),
            json!({ "extraMsg": "form.linkOrArticleHelp" })
        ),
        upload(
            "image_media_id",
            "imageUpload",
            "field.image",
            json!({
                "accept": ["image/jpeg", "image/png", "image/gif", "image/webp"],
                "extensions": ["jpeg", "jpg", "png", "gif", "webp"],
                "maxDimension": 3000,
            }),
        ),
        upload(
            "doc_media_id",
            "documentUpload",
            "field.doc",
            json!({
                "accept": ["application/pdf", "application/zip", "application/x-zip-compressed", "application/msword"],
                "extensions": ["pdf", "zip", "doc"],
                "maxDimension": null,
            }),
        ),
        plain("video", "input", "field.video", false),
        in_row(plain("top_menu", "checkbox", "field.topMenu", false), 13, 4),
        in_row(plain("footer_menu", "checkbox", "field.footerMenu", false), 13, 4),
        in_row(
            plain(
                "ignore_slug_translation",
                "checkbox",
                "field.ignoreSlugTranslation",
                false
            ),
            13,
            4
        ),
        in_row(
            with(
                plain("sort", "integer", "field.sort", false),
                json!({ "min": 0, "max": null, "width": "col-span-12 sm:col-span-9 lg:col-span-10", "modalWidth": "col-span-4 sm:col-span-2 lg:col-span-1", "class": "w-[80px] min-w-[80px]" })
            ),
            16,
            4
        ),
        in_row(plain("is_active", "checkbox", "field.isActive", false), 16, 4),
        with(
            plain("seo_title", "countedText", "seo.title", true),
            json!({ "recommendedLength": 65, "lines": null, "hint": "seo.titleHint", "tab": "seo" }),
        ),
        with(
            plain("seo_description", "countedText", "seo.description", true),
            json!({ "recommendedLength": 160, "lines": 8, "hint": "seo.descriptionHint", "tab": "seo" }),
        ),
        with(
            plain("seo_no_index", "switch", "seo.noIndex", true),
            json!({ "tab": "seo" })
        ),
    ])
}

#[laravel::test]
async fn create_and_edit_draw_the_article_field_spec(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;

    for (url, itself) in [(CREATE.to_owned(), false), (edit(company.id), true)] {
        app.get(&url).with_cookies_from(&login).await.assert_inertia().equals(
            "fields",
            declared_fields(json!([
                { "value": null, "label": "", "disabled": false },
                { "value": company.id, "label": "Azienda", "disabled": itself },
            ])),
        );
    }

    Ok(())
}

#[laravel::test]
async fn store_and_update_report_the_article_field_errors_together(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    let long = "a".repeat(256);
    let long_url = format!("https://example.com/{long}");
    let refused: [(Vec<(&str, &str)>, Value); 3] = [
        (
            vec![
                ("title", ""),
                ("color", "verde"),
                ("slug", "Non valido"),
                ("link", "not a url"),
                ("video", "not a url"),
                ("sort", "-1"),
            ],
            json!({
                "title": ["list.titleRequired"],
                "color": ["Il formato del campo Colore non è valido."],
                "slug": ["Il formato del campo Slug non è valido."],
                "link": ["form.invalidPageLink"],
                "sort": ["Ordinamento deve essere almeno 0."],
            }),
        ),
        (
            vec![
                ("title", &long),
                ("menu_title", &long),
                ("subtitle", &long),
                ("slug", &long),
                ("link", &long_url),
                ("video", &long_url),
                ("seo_title", &long),
                ("seo_description", &long),
            ],
            json!({
                "title": ["Titolo non può contenere più di 255 caratteri."],
                "menu_title": ["Titolo menu non può contenere più di 255 caratteri."],
                "subtitle": ["Sottotitolo non può contenere più di 255 caratteri."],
                "slug": ["Slug non può contenere più di 255 caratteri."],
                "link": ["Url esterno non può contenere più di 255 caratteri."],
                "video": ["Video ID Youtube non può contenere più di 255 caratteri."],
                "seo_title": ["Titolo Seo non può contenere più di 255 caratteri."],
                "seo_description": ["Descrizione Seo non può contenere più di 255 caratteri."],
            }),
        ),
        (
            vec![("color", "verde")],
            json!({ "color": ["Il formato del campo Colore non è valido."], "title": ["list.titleRequired"] }),
        ),
    ];
    for (mut input, messages) in refused {
        input.push(("is_active", "1"));
        for request in [
            app.post(CREATE).from(CREATE),
            app.put(edit(company.id)).from(&edit(company.id)),
        ] {
            let response = request
                .with_cookies_from(&login)
                .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
                .header("accept", "application/json")
                .form(input.clone())
                .await;
            response.assert_unprocessable();
            assert_eq!(response.json()["errors"], messages);
        }
    }

    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(title_of(company.id).await?, "Azienda");

    Ok(())
}

#[laravel::test]
async fn the_edit_page_shows_the_saved_values(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    let history = Article::compose(ArticleInput {
        parent_id: Some(company.id),
        color: sent("#00ff00"),
        link: sent("https://example.com"),
        video: sent("https://youtu.be/abc"),
        is_active: true,
        menu_title: sent("Storia breve"),
        subtitle: sent("Dal 1990"),
        slug: sent("storia"),
        description: sent("<p>Testo <strong>in grassetto</strong></p>"),
        r#abstract: sent("<ul><li>Uno</li></ul>"),
        ..article("Storia", 4)
    })
    .await?;

    app.get(format!("{}?page=3", edit(history.id)))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("title", "Storia")
        .equals("method", "put")
        .equals("action", absolute(&format!("{}?page=3", edit(history.id))))
        .equals("listUrl", absolute(&format!("{LIST}?page=3")))
        .equals("createUrl", absolute(&format!("{CREATE}?page=3")))
        .equals("pageUrl", absolute("/en/azienda/storia"))
        .scope("values", |values| {
            values
                .equals("parent_id", company.id)
                .equals("color", "#00ff00")
                .equals("menu_title", "Storia breve")
                .equals("title", "Storia")
                .equals("subtitle", "Dal 1990")
                .equals("slug", "storia")
                .equals("link", "https://example.com")
                .equals("video", "https://youtu.be/abc")
                .equals("image_media_id", Value::Null)
                .equals("doc_media_id", Value::Null)
                .equals("sort", 4)
                .equals("template_id", Value::Null)
                .equals("top_menu", true)
                .equals("footer_menu", false)
                .equals("ignore_slug_translation", false)
                .equals("is_active", true)
                .equals("abstract", "<ul><li>Uno</li></ul>")
                .equals("description", "<p>Testo <strong>in grassetto</strong></p>")
                .equals("seo_title", Value::Null)
                .equals("seo_description", Value::Null)
                .equals("seo_no_index", false)
                .equals(
                    "secondary.it",
                    json!({
                        "title": null,
                        "menu_title": null,
                        "subtitle": null,
                        "slug": null,
                        "abstract": null,
                        "description": null,
                        "seo_title": null,
                        "seo_description": null,
                        "seo_no_index": false,
                    }),
                )
        });

    Ok(())
}

#[laravel::test]
async fn a_missing_article_has_no_edit_page(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    app.get(edit(999)).with_cookies_from(&login).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn article_sort_is_optional_and_accepts_zero_but_not_negative_values(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let article = Article::compose(article("Storia", 7)).await?;
    let url = edit(article.id);

    for (sort, expected) in [("-1", 7), ("", 7), ("0", 0)] {
        let response = app
            .put(&url)
            .from(&url)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form([("title", "Storia"), ("is_active", "1"), ("sort", sort)])
            .await;
        if sort == "-1" {
            response.assert_invalid(&["sort"]);
        } else {
            response.assert_valid(&["sort"]);
        }
        assert_eq!(Article::find_or_fail(article.id).await?.sort, expected);
    }
    Ok(())
}

#[laravel::test]
async fn store_creates_the_article_and_leads_to_its_edit_page(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    let response = app
        .post(format!("{CREATE}?page=2"))
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(filled_in())
        .await;

    let article = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    response.assert_redirect_to(absolute(&format!("{}?page=2", edit(article.id))));
    assert_eq!(article.color.as_deref(), Some("#1a2b3c"));
    assert_eq!(article.link.as_deref(), Some("https://example.com/storia"));
    assert_eq!(article.video.as_deref(), Some("https://www.youtube.com/watch?v=abc"));
    assert_eq!(article.sort, 7);
    assert!(article.is_active);
    assert!(!article.top_menu);
    assert_eq!(article.translation.title, "Chi siamo davvero");
    assert_eq!(article.translation.menu_title.as_deref(), Some("Chi siamo"));
    assert_eq!(article.translation.subtitle.as_deref(), Some("La nostra storia"));
    assert_eq!(article.translation.slug.as_deref(), Some("chi-siamo"));

    app.get(edit(article.id))
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.itemCreated", "params": { "record": "Chi siamo davvero" } }),
        );

    Ok(())
}

#[laravel::test]
async fn update_saves_and_stays_on_the_edit_page_with_the_notice(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(article("Azienda", 0)).await?;
    let history = Article::compose(ArticleInput {
        parent_id: Some(company.id),
        description: sent("<p>Testo</p>"),
        ..article("Storia", 4)
    })
    .await?;
    let page = format!("{}?title=sto", edit(history.id));

    let mut input = filled_in();
    input.push(("parent_id", company.id.to_string()));
    input.push(("description", "<p>Testo</p>".to_owned()));
    app.put(&page)
        .from(&page)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .url(&page)
        .flash(
            "notice",
            json!({ "kind": "success", "label": "message.dataUpdated", "params": {} }),
        )
        .equals("values.top_menu", false)
        .equals("values.title", "Chi siamo davvero");

    let history = Article::query().with_translation().find_or_fail(history.id).await?;
    assert_eq!(history.parent_id, Some(company.id));
    assert_eq!(history.sort, 7);
    assert!(history.is_active);
    assert!(!history.top_menu);
    assert_eq!(history.translation.title, "Chi siamo davvero");
    assert_eq!(history.translation.slug.as_deref(), Some("chi-siamo"));
    assert_eq!(history.translation.description.as_deref(), Some("<p>Testo</p>"));

    Ok(())
}

/// What the rich text editor posts, with what an Admin User could paste through its source view.
const RICH_TEXT: &str = concat!(
    r#"<h2>Storia</h2><p><strong>Dal</strong> <i>1990</i> <a href="https://example.com">sito</a></p>"#,
    r#"<ol><li>Uno</li></ol><script>alert(1)</script><p onclick="steal()">Fine</p>"#,
);
/// The same text as the translation hooks keep it: formatting stays, scripts and handlers go.
const RICH_TEXT_CLEANED: &str = concat!(
    r#"<h2>Storia</h2><p><strong>Dal</strong> <i>1990</i> <a href="https://example.com" rel="noopener noreferrer">sito</a></p>"#,
    r#"<ol><li>Uno</li></ol><p>Fine</p>"#,
);

#[laravel::test]
async fn store_and_update_save_the_rich_text_cleaned_by_the_translation_hooks(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut input = filled_in();
    input.push(("description", RICH_TEXT.to_owned()));
    input.push(("abstract", "<p>Breve</p>".to_owned()));

    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let stored = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(stored.translation.description.as_deref(), Some(RICH_TEXT_CLEANED));
    assert_eq!(stored.translation.r#abstract.as_deref(), Some("<p>Breve</p>"));

    let mut input = filled_in();
    input.push(("description", "<p>Nuova <em>descrizione</em></p>".to_owned()));
    input.push(("abstract", RICH_TEXT.to_owned()));
    app.put(edit(stored.id))
        .from(&edit(stored.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let updated = Article::query().with_translation().find_or_fail(stored.id).await?;
    assert_eq!(
        updated.translation.description.as_deref(),
        Some("<p>Nuova <em>descrizione</em></p>")
    );
    assert_eq!(updated.translation.r#abstract.as_deref(), Some(RICH_TEXT_CLEANED));

    Ok(())
}

/// What each entry of the rich text toolbar's Formats menu, its indent and its page break write, as the editor posts it.
const TOOLBAR_MARKUP: &str = concat!(
    r#"<h1>Uno</h1><h6>Sei</h6>"#,
    r#"<p><u>sotto</u> <s>barrato</s> x<sup>2</sup> H<sub>2</sub>O <code>codice</code></p>"#,
    r#"<blockquote><p>Citazione</p></blockquote><div>Blocco</div><pre>a  b</pre>"#,
    r#"<p style="text-align:left;">S</p><p style="text-align:center;">C</p>"#,
    r#"<p style="text-align:right;">D</p><h2 style="text-align:justify;">G</h2>"#,
    r#"<p style="padding-left:30px;">Rientro</p><p style="padding-left:60px;text-align:center;">Due</p>"#,
    r#"<!-- pagebreak --><p>Seconda pagina</p>"#,
);
/// The same markup as TinyMCE wrote it.
const TINYMCE_MARKUP: &str = concat!(
    r#"<p style="padding-left: 30px;">Rientro</p><p style="text-align: center; padding-left: 60px;">Due</p>"#,
    r#"<p><!-- pagebreak --></p><p>Seconda pagina</p>"#,
);

#[laravel::test]
async fn the_rich_text_toolbar_markup_is_kept_on_store_and_update(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut input = filled_in();
    input.push(("description", TOOLBAR_MARKUP.to_owned()));
    input.push(("abstract", TINYMCE_MARKUP.to_owned()));
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let stored = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(stored.translation.description.as_deref(), Some(TOOLBAR_MARKUP));
    assert_eq!(stored.translation.r#abstract.as_deref(), Some(TINYMCE_MARKUP));

    let mut input = filled_in();
    input.push(("description", TINYMCE_MARKUP.to_owned()));
    input.push(("abstract", TOOLBAR_MARKUP.to_owned()));
    app.put(edit(stored.id))
        .from(&edit(stored.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let updated = Article::query().with_translation().find_or_fail(stored.id).await?;
    assert_eq!(updated.translation.description.as_deref(), Some(TINYMCE_MARKUP));
    assert_eq!(updated.translation.r#abstract.as_deref(), Some(TOOLBAR_MARKUP));

    Ok(())
}

/// Markup the editor keeps for texts written with TinyMCE, byte for byte as it posts it (read from the editor in the
/// browser): images, tables, and alignment and indent on the blocks the toolbar has no native support for.
const EDITOR_KEPT_MARKUP: &str = concat!(
    r#"<p><img alt="Una foto" height="200" width="320" src="https://example.com/a.jpg"></p>"#,
    r#"<table><thead><tr><th scope="col"><p>Anno</p></th></tr></thead>"#,
    r#"<tbody><tr><td colspan="2"><p>1990</p></td></tr></tbody></table>"#,
    r#"<blockquote style="text-align:center;"><p>Citazione</p></blockquote>"#,
    r#"<ul><li style="padding-left:30px;">Rientro</li></ul><div style="text-align:right;">Blocco</div>"#,
);

#[laravel::test]
async fn the_images_tables_and_block_styles_the_editor_keeps_are_saved_unchanged(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut input = filled_in();
    input.push(("description", EDITOR_KEPT_MARKUP.to_owned()));
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let stored = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(stored.translation.description.as_deref(), Some(EDITOR_KEPT_MARKUP));

    Ok(())
}

/// Links and images with the URL schemes richTextAllowlist.test.ts shows the editor rejecting too.
const FOREIGN_SCHEMES: &str = concat!(
    r#"<p><a href="javascript:alert(1)">A</a><a href="data:text/html,x">B</a><a href="vbscript:x">C</a></p>"#,
    r#"<p><img src="file:///etc/passwd" alt="D"></p>"#,
);
const FOREIGN_SCHEMES_CLEANED: &str = concat!(
    r#"<p><a rel="noopener noreferrer">A</a><a rel="noopener noreferrer">B</a><a rel="noopener noreferrer">C</a></p>"#,
    r#"<p><img alt="D"></p>"#,
);

#[laravel::test]
async fn urls_with_a_scheme_outside_the_allowlist_are_dropped(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut input = filled_in();
    input.push(("description", FOREIGN_SCHEMES.to_owned()));
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let stored = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(stored.translation.description.as_deref(), Some(FOREIGN_SCHEMES_CLEANED));

    Ok(())
}

/// Styles and comments the toolbar does not write, as an Admin User could paste them through the source view.
const FOREIGN_MARKUP: &str = concat!(
    r#"<p style="color:red;padding-left:30px;">A</p><p style="text-align:center;background:url(https://evil.test/x)">B</p>"#,
    r#"<p style="padding-left:calc(100% - 1px)">C</p><span style="text-align:center;">D</span>"#,
    r#"<!-- note --><!--pagebreak--><p title="<!-- pagebreak -->">E</p>"#,
);
/// What the translation hooks keep of it: only the toolbar's declarations on blocks, and only the page break comment.
const FOREIGN_MARKUP_CLEANED: &str = concat!(
    r#"<p style="padding-left:30px;">A</p><p style="text-align:center;">B</p>"#,
    r#"<p>C</p><span>D</span>"#,
    r#"<p title="&lt;!-- pagebreak --&gt;">E</p>"#,
);

#[laravel::test]
async fn styles_and_comments_the_toolbar_does_not_write_are_dropped(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut input = filled_in();
    input.push(("description", FOREIGN_MARKUP.to_owned()));
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    let stored = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(stored.translation.description.as_deref(), Some(FOREIGN_MARKUP_CLEANED));

    Ok(())
}

#[laravel::test]
async fn validation_errors_come_back_keyed_by_field_with_the_input(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 0)).await?;

    for (url, request) in [
        (CREATE.to_owned(), app.post(CREATE)),
        (edit(contacts.id), app.put(edit(contacts.id))),
    ] {
        let mut input = without("title");
        input.retain(|(name, _)| !matches!(*name, "color" | "link"));
        input.extend(
            [("title", ""), ("color", "verde"), ("link", "not a url")].map(|(name, value)| (name, value.to_owned())),
        );

        request
            .from(&url)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_back_with_errors(&["title", "color", "link"])
            .assert_session_has_input("subtitle", "La nostra storia")
            .assert_session_has_input("color", "verde");
    }

    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(title_of(contacts.id).await?, "Contatti");

    Ok(())
}

#[laravel::test]
async fn every_field_declared_required_is_refused_when_missing(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut required: Vec<String> = Vec::new();
    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            required = fields
                .iter()
                .filter(|field| field["required"] == true)
                .map(|field| field["key"].as_str().unwrap().to_owned())
                .collect();
            true
        });
    assert!(!required.is_empty());

    for key in &required {
        app.post(CREATE)
            .from(CREATE)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(without(key))
            .await
            .assert_redirect_back_with_errors(&[key.as_str()]);
    }

    assert_eq!(Article::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_list_leads_to_the_create_and_edit_pages(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let contacts = Article::compose(article("Contatti", 0)).await?;

    app.get(LIST)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("actions.1.key", "create")
        .equals("actions.1.url", absolute(CREATE))
        .equals("rows.0.actions.0.key", "edit")
        .equals("rows.0.actions.0.url", absolute(&edit(contacts.id)));

    Ok(())
}

/// Azienda (sort 1) holds Storia (2) and Team (1), Team holds Persone; Contatti (0) is a root of its own.
struct Tree {
    company: Article,
    contacts: Article,
    history: Article,
    team: Article,
    people: Article,
}

async fn tree() -> laravel::Result<Tree> {
    let company = Article::compose(article("Azienda", 1)).await?;
    let contacts = Article::compose(ArticleInput {
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Contacts".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..article("Contatti", 0)
    })
    .await?;
    let under = |parent: &Article, title: &str, sort: i32| ArticleInput {
        parent_id: Some(parent.id),
        ..article(title, sort)
    };
    let history = Article::compose(under(&company, "Storia", 2)).await?;
    let team = Article::compose(under(&company, "Team", 1)).await?;
    let people = Article::compose(under(&team, "Persone", 0)).await?;

    Ok(Tree {
        company,
        contacts,
        history,
        team,
        people,
    })
}

fn parent_options(fields: &[Value]) -> Vec<Value> {
    let parent = fields
        .iter()
        .find(|field| field["key"] == "parent_id")
        .expect("the form declares the parent");
    parent["options"]
        .as_array()
        .expect("the parent carries its options")
        .clone()
}

#[laravel::test]
async fn the_parent_options_come_in_tree_order_by_sort_indented_with_an_empty_root_entry(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let Tree {
        company,
        contacts,
        history,
        team,
        people,
    } = tree().await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            parent_options(&fields)
                == [
                    json!({ "value": null, "label": "", "disabled": false }),
                    json!({ "value": contacts.id, "label": "Contatti", "disabled": false }),
                    json!({ "value": company.id, "label": "Azienda", "disabled": false }),
                    json!({ "value": team.id, "label": "|____Team", "disabled": false }),
                    json!({ "value": people.id, "label": "|______Persone", "disabled": false }),
                    json!({ "value": history.id, "label": "|____Storia", "disabled": false }),
                ]
        });

    Ok(())
}

#[laravel::test]
async fn the_parent_tree_reads_the_articles_with_one_query_whatever_their_number(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let queries = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&queries);
    db::listen(move |query| {
        if query.sql.contains("articles") || query.sql.contains("article_translations") {
            seen.lock()
                .expect("no test panics while holding it")
                .push(query.sql.to_string());
        }
    });
    let count = async || {
        queries.lock().expect("unpoisoned").clear();
        app.get(CREATE).with_cookies_from(&login).await.assert_ok();
        queries.lock().expect("unpoisoned").len()
    };

    let empty = count().await;
    tree().await?;

    assert_eq!(empty, 1);
    assert_eq!(count().await, 1);

    Ok(())
}

#[laravel::test]
async fn on_edit_the_article_and_its_descendants_are_disabled_in_the_parent_options(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let Tree {
        company,
        contacts,
        history,
        team,
        people,
    } = tree().await?;

    app.get(edit(team.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.parent_id", company.id)
        .satisfies("fields", |fields: Vec<Value>| {
            let disabled: Vec<(u64, bool)> = parent_options(&fields)
                .iter()
                .skip(1)
                .map(|option| (option["value"].as_u64().unwrap(), option["disabled"] == true))
                .collect();
            disabled
                == [
                    (contacts.id, false),
                    (company.id, false),
                    (team.id, true),
                    (people.id, true),
                    (history.id, false),
                ]
        });

    Ok(())
}

#[laravel::test]
async fn store_and_update_save_the_chosen_parent_or_the_root(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let Tree { company, team, .. } = tree().await?;
    let token = login.cookie("XSRF-TOKEN").unwrap();

    let mut input = filled_in();
    input.push(("parent_id", team.id.to_string()));
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", token.clone())
        .form(input)
        .await
        .assert_redirect();
    let created = Article::query()
        .order_by(Article::id.desc())
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(created.parent_id, Some(team.id));

    let mut input = filled_in();
    input.push(("parent_id", company.id.to_string()));
    app.put(edit(created.id))
        .from(&edit(created.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", token.clone())
        .form(input)
        .await
        .assert_redirect_to(absolute(&edit(created.id)));
    assert_eq!(Article::find_or_fail(created.id).await?.parent_id, Some(company.id));

    let mut input = filled_in();
    input.push(("parent_id", String::new()));
    app.put(edit(created.id))
        .from(&edit(created.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", token)
        .form(input)
        .await
        .assert_redirect_to(absolute(&edit(created.id)));
    assert_eq!(Article::find_or_fail(created.id).await?.parent_id, None);

    Ok(())
}

#[laravel::test]
async fn a_cyclic_parent_posted_anyway_is_refused_on_the_parent_field(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let Tree {
        company, team, people, ..
    } = tree().await?;

    for parent in [&team, &people] {
        let mut input = filled_in();
        input.push(("parent_id", parent.id.to_string()));
        app.put(edit(team.id))
            .from(&edit(team.id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_back_with_errors(&["parent_id"]);
    }

    let team = Article::query().with_translation().find_or_fail(team.id).await?;
    assert_eq!(team.parent_id, Some(company.id));
    assert_eq!(team.translation.title, "Team");

    Ok(())
}

/// About us, with its text in the Secondary Locale as well.
async fn bilingual() -> laravel::Result<Article> {
    Article::compose(ArticleInput {
        slug: sent("about-us"),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Chi siamo".into())),
                    menu_title: Present(Some("Noi".into())),
                    subtitle: Present(Some("La storia".into())),
                    slug: Present(Some("chi-siamo".into())),
                    r#abstract: Present(Some("<p>In breve</p>".into())),
                    description: Present(Some("<p>Testo</p>".into())),
                    seo_title: Present(Some("Chi siamo · Acme".into())),
                    seo_description: Present(Some("La storia di Acme".into())),
                    seo_no_index: Present(true),
                },
            )]
            .into(),
        ),
        ..article("About us", 0)
    })
    .await
}

/// The page's own fields as filled in, with the Secondary Locale panel as given.
fn with_secondary_panel(panel: [(&'static str, &str); 6]) -> Vec<(&'static str, String)> {
    let mut input = filled_in();
    input.extend(panel.map(|(name, value)| (name, value.to_owned())));
    input
}

const EMPTY_SECONDARY_PANEL: [(&str, &str); 6] = [
    ("secondary[it][title]", ""),
    ("secondary[it][menu_title]", ""),
    ("secondary[it][subtitle]", ""),
    ("secondary[it][slug]", ""),
    ("secondary[it][abstract]", ""),
    ("secondary[it][description]", ""),
];

#[laravel::test]
async fn on_a_multilingual_installation_the_form_carries_the_secondary_locale_values(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("locales", json!(["en", "it"]))
        .equals(
            "values.secondary.it",
            json!({
                "title": null,
                "menu_title": null,
                "subtitle": null,
                "slug": null,
                "abstract": null,
                "description": null,
                "seo_title": null,
                "seo_description": null,
                "seo_no_index": false,
            }),
        );

    app.get(edit(about.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("locales", json!(["en", "it"]))
        .equals("values.title", "About us")
        .equals(
            "values.secondary.it",
            json!({
                "title": "Chi siamo",
                "menu_title": "Noi",
                "subtitle": "La storia",
                "slug": "chi-siamo",
                "abstract": "<p>In breve</p>",
                "description": "<p>Testo</p>",
                "seo_title": "Chi siamo · Acme",
                "seo_description": "La storia di Acme",
                "seo_no_index": true,
            }),
        );

    Ok(())
}

#[laravel::test]
async fn partial_secondary_panels_keep_omitted_article_fields_and_clear_only_submitted_ones(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;
    for (key, value, title, subtitle) in [
        ("secondary[it][subtitle]", "", "Chi siamo", None),
        ("secondary[it][subtitle]", "Novità", "Chi siamo", Some("Novità")),
        ("secondary[it][title]", "Nuovo titolo", "Nuovo titolo", Some("Novità")),
    ] {
        let mut input = filled_in();
        input.push((key, value.to_owned()));
        app.put(edit(about.id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_to(absolute(&edit(about.id)));
        let kept = about.translation_in("it").await?.unwrap();
        assert_eq!(kept.title, title);
        assert_eq!(kept.subtitle.as_deref(), subtitle);
        assert_eq!(kept.slug.as_deref(), Some("chi-siamo"));
        assert_eq!(kept.r#abstract.as_deref(), Some("<p>In breve</p>"));
        assert_eq!(kept.seo_title.as_deref(), Some("Chi siamo · Acme"));
        assert!(kept.seo_no_index);
    }
    Ok(())
}

#[laravel::test]
async fn a_secondary_panel_that_omits_the_title_and_empties_the_rest_keeps_the_translation(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;
    let mut input = filled_in();
    input.extend(
        EMPTY_SECONDARY_PANEL
            .into_iter()
            .skip(1)
            .map(|(name, value)| (name, value.to_owned())),
    );

    app.put(edit(about.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect_to(absolute(&edit(about.id)));

    let kept = about.translation_in("it").await?.unwrap();
    assert_eq!(kept.title, "Chi siamo");
    assert_eq!(kept.subtitle, None);
    assert_eq!(kept.r#abstract, None);
    assert_eq!(kept.description, None);
    assert_eq!(kept.seo_title.as_deref(), Some("Chi siamo · Acme"));
    Ok(())
}

#[laravel::test]
async fn an_empty_secondary_locale_panel_on_update_deletes_the_secondary_text(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;

    app.put(edit(about.id))
        .from(&edit(about.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_secondary_panel(EMPTY_SECONDARY_PANEL))
        .await
        .assert_redirect_to(absolute(&edit(about.id)));

    assert!(about.translation_in("it").await?.is_none());
    assert_eq!(title_of(about.id).await?, "Chi siamo davvero");
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_empty_secondary_locale_panel_on_store_creates_the_article_only_in_the_primary_locale(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_secondary_panel(EMPTY_SECONDARY_PANEL))
        .await
        .assert_redirect();

    let created = Article::query().first().await?.expect("the Article was created");
    assert!(created.translation_in("it").await?.is_none());
    assert_eq!(title_of(created.id).await?, "Chi siamo davvero");
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_update_that_does_not_send_the_secondary_locale_panel_keeps_the_secondary_text(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;

    app.put(edit(about.id))
        .from(&edit(about.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(filled_in())
        .await
        .assert_redirect_to(absolute(&edit(about.id)));

    let kept = about.translation_in("it").await?.expect("Secondary Locale text kept");
    assert_eq!(kept.title, "Chi siamo");
    assert_eq!(kept.description.as_deref(), Some("<p>Testo</p>"));

    Ok(())
}

#[laravel::test]
async fn a_secondary_locale_panel_filled_in_without_a_title_is_refused_on_its_title(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;
    let mut partial = EMPTY_SECONDARY_PANEL;
    partial[5] = ("secondary[it][description]", "<p>Solo il testo</p>");

    for (url, request) in [
        (CREATE.to_owned(), app.post(CREATE)),
        (edit(about.id), app.put(edit(about.id))),
    ] {
        request
            .from(&url)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(with_secondary_panel(partial))
            .await
            .assert_redirect_back_with_errors(&["secondary.it.title"])
            .assert_session_has_input("secondary.it.description", "<p>Solo il testo</p>");
    }

    assert_eq!(Article::query().count().await?, 1);
    let kept = about.translation_in("it").await?.expect("Secondary Locale text kept");
    assert_eq!(kept.description.as_deref(), Some("<p>Testo</p>"));

    Ok(())
}

#[laravel::test]
async fn a_filled_secondary_locale_panel_is_saved_on_store_and_update(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let panel = [
        ("secondary[it][title]", "Chi siamo"),
        ("secondary[it][menu_title]", "Noi"),
        ("secondary[it][subtitle]", ""),
        ("secondary[it][slug]", ""),
        ("secondary[it][abstract]", "<p>Sintesi</p>"),
        ("secondary[it][description]", "<p>Testo</p>"),
    ];

    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_secondary_panel(panel))
        .await
        .assert_redirect();
    let created = Article::query().first().await?.expect("the Article was created");
    let text = created.translation_in("it").await?.expect("Secondary Locale text");
    assert_eq!(text.title, "Chi siamo");
    assert_eq!(text.menu_title.as_deref(), Some("Noi"));
    assert_eq!(text.slug.as_deref(), Some("chi-siamo"));
    assert_eq!(text.description.as_deref(), Some("<p>Testo</p>"));

    app.get(edit(created.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.secondary.it.abstract", "<p>Sintesi</p>")
        .equals("values.secondary.it.description", "<p>Testo</p>");

    let mut revised = panel;
    revised[0] = ("secondary[it][title]", "La nostra storia");
    revised[3] = ("secondary[it][slug]", "chi-siamo");
    app.put(edit(created.id))
        .from(&edit(created.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_secondary_panel(revised))
        .await
        .assert_redirect_to(absolute(&edit(created.id)));
    let text = created.translation_in("it").await?.expect("Secondary Locale text");
    assert_eq!(text.title, "La nostra storia");
    assert_eq!(text.slug.as_deref(), Some("chi-siamo"));

    Ok(())
}

#[laravel::test]
async fn on_update_an_empty_slug_is_generated_again_from_the_title_and_a_changed_title_keeps_the_slug(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;
    let put = |input: Vec<(&'static str, String)>| {
        app.put(edit(about.id))
            .from(&edit(about.id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
    };
    let slugs = async || -> laravel::Result<(Option<String>, Option<String>)> {
        Ok((
            about.translation_in("en").await?.unwrap().slug,
            about.translation_in("it").await?.unwrap().slug,
        ))
    };

    let mut changed_titles = with_secondary_panel([
        ("secondary[it][title]", "La nostra storia"),
        ("secondary[it][menu_title]", ""),
        ("secondary[it][subtitle]", ""),
        ("secondary[it][slug]", "chi-siamo"),
        ("secondary[it][abstract]", ""),
        ("secondary[it][description]", ""),
    ]);
    changed_titles.retain(|(name, _)| *name != "slug");
    changed_titles.push(("slug", "about-us".to_owned()));
    put(changed_titles).await.assert_redirect();
    assert_eq!(slugs().await?, (Some("about-us".into()), Some("chi-siamo".into())));

    let mut emptied_slugs = with_secondary_panel([
        ("secondary[it][title]", "La nostra storia"),
        ("secondary[it][menu_title]", ""),
        ("secondary[it][subtitle]", ""),
        ("secondary[it][slug]", ""),
        ("secondary[it][abstract]", ""),
        ("secondary[it][description]", ""),
    ]);
    emptied_slugs.retain(|(name, _)| *name != "slug");
    emptied_slugs.push(("slug", String::new()));
    put(emptied_slugs).await.assert_redirect();
    assert_eq!(
        slugs().await?,
        (Some("chi-siamo-davvero".into()), Some("la-nostra-storia".into()))
    );

    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_a_single_website_locale_the_form_has_no_secondary_locale_panel(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = Article::compose(article("About us", 0)).await?;

    for page in [CREATE.to_owned(), edit(about.id)] {
        app.get(page)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("locales", json!(["en"]))
            .missing("values.secondary");
    }

    app.put(edit(about.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .json(json!({"title":"Edited","is_active":true,"secondary":{ "it": {"slug":"INVALID!","title":false} }}))
        .await
        .assert_redirect();
    assert_eq!(about.translation_in("en").await?.unwrap().title, "Edited");
    assert!(about.translation_in("it").await?.is_none());
    Ok(())
}

#[laravel::test]
async fn text_longer_than_its_column_is_refused_on_its_field_in_both_locales(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;
    let long = "a".repeat(256);

    for (url, request) in [
        (CREATE.to_owned(), app.post(CREATE)),
        (edit(about.id), app.put(edit(about.id))),
    ] {
        let mut input = with_secondary_panel([
            ("secondary[it][title]", "Chi siamo"),
            ("secondary[it][menu_title]", &long),
            ("secondary[it][subtitle]", &long),
            ("secondary[it][slug]", ""),
            ("secondary[it][abstract]", ""),
            ("secondary[it][description]", ""),
        ]);
        input.retain(|(name, _)| !matches!(*name, "menu_title" | "subtitle"));
        input.extend([("menu_title", long.clone()), ("subtitle", long.clone())]);
        request
            .from(&url)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_back_with_errors(&[
                "menu_title",
                "subtitle",
                "secondary.it.menu_title",
                "secondary.it.subtitle",
            ]);
    }

    for (url, request) in [
        (CREATE.to_owned(), app.post(CREATE)),
        (edit(about.id), app.put(edit(about.id))),
    ] {
        let long_url = format!("https://example.com/{}", "a".repeat(250));
        let mut input = without("link");
        input.retain(|(name, _)| *name != "video");
        input.extend([("link", long_url.clone()), ("video", long_url)]);

        request
            .from(&url)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_back_with_errors(&["link", "video"]);
    }

    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(title_of(about.id).await?, "About us");

    Ok(())
}

async fn template(title: &str, domain: &str, is_active: bool) -> laravel::Result<Domain> {
    let template = create!(Domain::factory() {
        domain: domain,
        is_active: is_active,
    })
    .await?;
    let mut text = template.translation().first_or_fail().await?;
    update!(text { title: title }).await?;

    Ok(template)
}

#[laravel::test]
async fn the_form_picks_changes_and_clears_a_published_template(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let normal = template("Normal", "template", true).await?;
    let wide = template("Wide", "template", true).await?;
    template("Draft", "template", false).await?;
    template("Context", "context", true).await?;
    let about = Article::compose(article("About us", 0)).await?;

    for url in [CREATE.to_owned(), edit(about.id)] {
        app.get(url)
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .satisfies("fields", |fields: Vec<Value>| {
                let field = fields.iter().find(|field| field["key"] == "template_id").unwrap();
                field["kind"] == "select"
                    && field["options"]
                        == json!([
                            { "value": normal.id, "label": "Normal" },
                            { "value": wide.id, "label": "Wide" },
                        ])
            });
    }

    // Picked, changed, left out, cleared.
    for (sent, stored) in [
        (Some(normal.id.to_string()), Some(normal.id)),
        (Some(wide.id.to_string()), Some(wide.id)),
        (None, Some(wide.id)),
        (Some(String::new()), None),
    ] {
        let mut input = filled_in();
        input.extend(sent.map(|id| ("template_id", id)));
        app.put(edit(about.id))
            .from(&edit(about.id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_to(absolute(&edit(about.id)));

        assert_eq!(Article::find_or_fail(about.id).await?.template_id, stored);
        app.get(edit(about.id))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("values.template_id", stored);
    }

    Ok(())
}

#[laravel::test]
async fn an_unchanged_or_cleared_template_is_not_looked_up(_app: Application) -> laravel::Result<()> {
    let normal = template("Normal", "template", true).await?;
    let mut about = Article::compose(article("About us", 0)).await?;
    let lookups = Arc::new(Mutex::new(0));
    let seen = Arc::clone(&lookups);
    db::listen(move |query| {
        if query.sql.contains("from \"domains\"") {
            *seen.lock().expect("unpoisoned") += 1;
        }
    });

    // Picked, kept, cleared.
    for (sent, expected) in [(Some(normal.id), 1), (Some(normal.id), 1), (None, 1)] {
        about
            .revise(ArticleInput {
                template_id: Present(sent),
                ..article("About us", 0)
            })
            .await?;
        assert_eq!(*lookups.lock().expect("unpoisoned"), expected);
    }

    Ok(())
}

#[laravel::test]
async fn a_template_that_is_not_a_published_template_value_is_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let normal = template("Normal", "template", true).await?;
    let draft = template("Draft", "template", false).await?;
    let context = template("Context", "context", true).await?;
    let about = Article::compose(ArticleInput {
        template_id: Present(Some(normal.id)),
        ..article("About us", 0)
    })
    .await?;

    for id in [draft.id, context.id, context.id + 100] {
        for (url, request) in [
            (CREATE.to_owned(), app.post(CREATE)),
            (edit(about.id), app.put(edit(about.id))),
        ] {
            let mut input = filled_in();
            input.push(("template_id", id.to_string()));
            request
                .from(&url)
                .with_cookies_from(&login)
                .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
                .form(input)
                .await
                .assert_redirect_back_with_errors(&["template_id"]);
        }
    }
    assert_eq!(Article::query().count().await?, 1);
    assert_eq!(title_of(about.id).await?, "About us");
    assert_eq!(Article::find_or_fail(about.id).await?.template_id, Some(normal.id));

    // A template unpublished after it was picked does not block saving the Article.
    let mut unpublished = normal;
    update!(unpublished { is_active: false }).await?;
    let mut input = filled_in();
    input.push(("template_id", unpublished.id.to_string()));
    app.put(edit(about.id))
        .from(&edit(about.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect_to(absolute(&edit(about.id)));
    assert_eq!(Article::find_or_fail(about.id).await?.template_id, Some(unpublished.id));

    Ok(())
}

#[laravel::test]
async fn the_form_saves_the_footer_menu_and_slug_translation_choices(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = Article::compose(article("About us", 0)).await?;

    for (sent, stored) in [("1", true), ("0", false)] {
        let mut input = filled_in();
        input.extend([
            ("footer_menu", sent.to_owned()),
            ("ignore_slug_translation", sent.to_owned()),
        ]);
        app.put(edit(about.id))
            .from(&edit(about.id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_to(absolute(&edit(about.id)));
        app.get(edit(about.id))
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("values.footer_menu", stored)
            .equals("values.ignore_slug_translation", stored);
    }

    Ok(())
}

#[laravel::test]
async fn the_page_preview_opens_the_website_page_of_an_article_other_than_home(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = Article::compose(ArticleInput {
        is_active: true,
        slug: sent("chi-siamo"),
        ..article("Chi siamo", 0)
    })
    .await?;

    app.get(edit(about.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Admin/Edit")
        .equals("pageUrl", absolute("/en/chi-siamo"));

    app.get("/en/chi-siamo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("article.title", "Chi siamo");

    Ok(())
}

#[laravel::test]
async fn the_page_preview_of_the_home_opens_the_home(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let home = Article::compose(ArticleInput {
        is_active: true,
        slug: sent("home"),
        ..article("Benvenuti", 0)
    })
    .await?;

    app.get(edit(home.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("pageUrl", absolute("/en/"));

    app.get("/en/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("article.title", "Benvenuti");

    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_a_single_website_locale_the_page_preview_opens_the_page_without_a_locale_prefix(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = Article::compose(ArticleInput {
        is_active: true,
        slug: sent("about-us"),
        ..article("About us", 0)
    })
    .await?;

    app.get(edit(about.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("pageUrl", absolute("/about-us"));

    app.get("/about-us")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("article.title", "About us");

    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_a_single_website_locale_a_slug_owned_by_another_address_is_refused(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    for slug in ["admin-era", "up", "api", "build", "storage"] {
        let mut input = without("slug");
        input.push(("slug", slug.to_owned()));
        app.post(CREATE)
            .from(CREATE)
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
            .await
            .assert_redirect_back_with_errors(&["slug"]);
    }
    assert_eq!(Article::query().count().await?, 0);

    let mut input = without("slug");
    input.retain(|(name, _)| *name != "title");
    input.push(("title", "Up".to_owned()));
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(input)
        .await
        .assert_redirect();
    app.get("/up-2")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("article.title", "Up");

    Ok(())
}

/// An Article saved before reserved slugs were refused, its stored slug an address another route owns.
async fn saved_with_the_reserved_slug_up() -> laravel::Result<Article> {
    let article = Article::compose(ArticleInput {
        is_active: true,
        slug: sent("legacy"),
        ..article("Health", 0)
    })
    .await?;
    let mut text = article.translation_in("en").await?.unwrap();
    update!(text { slug: "up" }).await?;

    Ok(article)
}

#[laravel::test]
async fn an_article_keeps_its_stored_reserved_slug_on_update_but_cannot_move_to_another(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let health = saved_with_the_reserved_slug_up().await?;
    let put = |slug: &str| {
        let mut input = without("slug");
        input.push(("slug", slug.to_owned()));
        app.put(edit(health.id))
            .from(&edit(health.id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
            .form(input)
    };

    put("up").await.assert_redirect_back_without_errors();
    assert_eq!(health.translation_in("en").await?.unwrap().slug.as_deref(), Some("up"));
    app.get("/en/up")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "Chi siamo davvero");
    app.get(edit(health.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("pageUrl", absolute("/en/up"));

    put("api").await.assert_redirect_back_without_errors();
    assert_eq!(health.translation_in("en").await?.unwrap().slug.as_deref(), Some("api"));
    app.get("/en/api")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("article.title", "Chi siamo davvero");

    Ok(())
}

#[laravel::test(app = single_website_locale)]
async fn with_a_single_website_locale_a_stored_reserved_slug_has_no_page_preview(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let health = saved_with_the_reserved_slug_up().await?;

    app.get(edit(health.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("pageUrl", Value::Null);

    Ok(())
}

/// What the page posts with the SEO tab filled in for both Website Locales.
fn with_seo(primary: [&str; 3], secondary: [&str; 3]) -> Vec<(&'static str, String)> {
    let mut input = filled_in();
    input.extend(
        [
            ("seo_title", primary[0]),
            ("seo_description", primary[1]),
            ("seo_no_index", primary[2]),
            ("secondary[it][title]", "Chi siamo"),
            ("secondary[it][seo_title]", secondary[0]),
            ("secondary[it][seo_description]", secondary[1]),
            ("secondary[it][seo_no_index]", secondary[2]),
        ]
        .map(|(name, value)| (name, value.to_owned())),
    );
    input
}

#[laravel::test]
async fn the_seo_fields_are_saved_and_read_back_in_the_primary_and_the_secondary_locale(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;

    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_seo(
            ["About Acme", "Who we are", "0"],
            ["Chi è Acme", "Chi siamo noi", "1"],
        ))
        .await
        .assert_redirect();
    let created = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    let secondary = created.translation_in("it").await?.expect("Secondary Locale text");
    assert_eq!(created.translation.seo_title.as_deref(), Some("About Acme"));
    assert_eq!(created.translation.seo_description.as_deref(), Some("Who we are"));
    assert!(!created.translation.seo_no_index);
    assert_eq!(secondary.seo_title.as_deref(), Some("Chi è Acme"));
    assert_eq!(secondary.seo_description.as_deref(), Some("Chi siamo noi"));
    assert!(secondary.seo_no_index);

    app.put(edit(created.id))
        .from(&edit(created.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_seo(
            ["Acme, the story", "Since 1920", "1"],
            ["Acme, la storia", "Dal 1920", "0"],
        ))
        .await
        .assert_redirect_to(absolute(&edit(created.id)));

    app.get(edit(created.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.seo_title", "Acme, the story")
        .equals("values.seo_description", "Since 1920")
        .equals("values.seo_no_index", true)
        .equals("values.secondary.it.seo_title", "Acme, la storia")
        .equals("values.secondary.it.seo_description", "Dal 1920")
        .equals("values.secondary.it.seo_no_index", false);

    Ok(())
}

#[laravel::test]
async fn empty_seo_title_and_description_stay_empty_instead_of_taking_the_content(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;

    app.put(edit(about.id))
        .from(&edit(about.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_seo(["", "  ", "0"], ["", "", "0"]))
        .await
        .assert_redirect_to(absolute(&edit(about.id)));

    app.get(edit(about.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("values.seo_title", Value::Null)
        .equals("values.seo_description", Value::Null)
        .equals("values.secondary.it.title", "Chi siamo")
        .equals("values.secondary.it.seo_title", Value::Null)
        .equals("values.secondary.it.seo_description", Value::Null);

    Ok(())
}

#[laravel::test]
async fn seo_text_past_the_recommended_length_is_saved_up_to_the_column_length(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let long_title = "t".repeat(66);
    let long_description = "d".repeat(161);

    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_seo(
            [&long_title, &long_description, "0"],
            [&long_title, &long_description, "0"],
        ))
        .await
        .assert_redirect();
    let created = Article::query()
        .with_translation()
        .first()
        .await?
        .expect("the Article was created");
    assert_eq!(created.translation.seo_title.as_deref(), Some(long_title.as_str()));
    assert_eq!(
        created.translation.seo_description.as_deref(),
        Some(long_description.as_str())
    );

    let too_long = "x".repeat(256);
    app.put(edit(created.id))
        .from(&edit(created.id))
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(with_seo([&too_long, "", "0"], ["", &too_long, "0"]))
        .await
        .assert_redirect_back_with_errors(&["seo_title", "secondary.it.seo_description"]);

    Ok(())
}

#[laravel::test]
async fn secondary_seo_fields_require_a_translation_title(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let mut seo_only = with_seo(["", "", "0"], ["Chi è Acme", "", "0"]);
    seo_only.retain(|(name, _)| *name != "secondary[it][title]");

    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(seo_only)
        .await
        .assert_redirect_back_with_errors(&["secondary.it.title"]);

    let mut switch_only = with_seo(["", "", "0"], ["", "", "1"]);
    switch_only.retain(|(name, _)| *name != "secondary[it][title]");
    app.post(CREATE)
        .from(CREATE)
        .with_cookies_from(&login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .form(switch_only)
        .await
        .assert_redirect_back_with_errors(&["secondary.it.seo_no_index"]);

    app.assert_database_count("articles", 0).await;

    Ok(())
}

async fn put_json(app: &Application, login: &TestResponse, id: u64, body: Value) {
    app.put(edit(id))
        .from(&edit(id))
        .with_cookies_from(login)
        .header("X-CSRF-TOKEN", login.cookie("XSRF-TOKEN").unwrap())
        .json(body)
        .await
        .assert_redirect_to(edit(id));
}

#[laravel::test]
async fn an_update_keeps_the_omitted_fields_and_clears_the_empty_ones(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let page = Article::compose(ArticleInput {
        color: sent("#00ff00"),
        link: sent("https://example.com"),
        video: sent("https://youtu.be/abc"),
        menu_title: sent("Storia breve"),
        subtitle: sent("Dal 1990"),
        slug: sent("indirizzo-personalizzato"),
        seo_no_index: Present(true),
        description: sent("<p>Testo</p>"),
        is_active: true,
        ..ArticleInput::titled("Storia")
    })
    .await?;

    assert!(page.translation_in("en").await?.unwrap().seo_no_index);
    put_json(
        &app,
        &login,
        page.id,
        serde_json::json!({ "title": "Nuova storia", "is_active": true }),
    )
    .await;
    let kept = Article::query().with_translation().find_or_fail(page.id).await?;
    assert_eq!(
        (kept.color.as_deref(), kept.link.as_deref(), kept.video.as_deref()),
        (
            Some("#00ff00"),
            Some("https://example.com"),
            Some("https://youtu.be/abc")
        )
    );
    let text = &*kept.translation;
    assert!(text.seo_no_index);
    assert_eq!(
        (
            text.menu_title.as_deref(),
            text.subtitle.as_deref(),
            text.slug.as_deref(),
            text.description.as_deref()
        ),
        (
            Some("Storia breve"),
            Some("Dal 1990"),
            Some("indirizzo-personalizzato"),
            Some("<p>Testo</p>")
        )
    );

    put_json(
        &app,
        &login,
        page.id,
        serde_json::json!({ "title": "Nuova storia", "is_active": true, "color": "", "video": "", "subtitle": "", "slug": "", "seo_no_index": false }),
    )
    .await;
    let cleared = Article::query().with_translation().find_or_fail(page.id).await?;
    assert_eq!(
        (
            cleared.color.as_deref(),
            cleared.link.as_deref(),
            cleared.video.as_deref()
        ),
        (None, Some("https://example.com"), None)
    );
    let text = &*cleared.translation;
    assert!(!text.seo_no_index);
    assert_eq!(
        (
            text.menu_title.as_deref(),
            text.subtitle.as_deref(),
            text.slug.as_deref()
        ),
        (Some("Storia breve"), None, Some("nuova-storia"))
    );

    Ok(())
}

#[laravel::test]
async fn a_created_article_leaves_the_omitted_optional_fields_empty(_app: Application) -> laravel::Result<()> {
    let page = Article::compose(ArticleInput::titled("Storia")).await?;
    let page = Article::query().with_translation().find_or_fail(page.id).await?;
    let text = &*page.translation;

    assert_eq!((page.color, page.link, page.video), (None, None, None));
    assert_eq!(
        (
            text.menu_title.as_deref(),
            text.subtitle.as_deref(),
            text.description.as_deref()
        ),
        (None, None, None)
    );
    assert_eq!(text.slug.as_deref(), Some("storia"));

    Ok(())
}

#[laravel::test]
async fn editing_keeps_a_translation_with_a_blank_title(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let about = bilingual().await?;
    let mut italian = about.translation_in("it").await?.unwrap();
    update!(italian { title: "  " }).await?;
    app.get(edit(about.id))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("values.secondary.it.title", "  ")
        .equals("values.secondary.it.slug", "chi-siamo");
    Ok(())
}

#[laravel::test]
async fn the_parent_tree_keeps_untitled_ancestors_and_marks_a_stored_cycle(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let Tree {
        company,
        team,
        people,
        history,
        ..
    } = tree().await?;
    ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.eq(company.id))
        .delete()
        .await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            let options = parent_options(&fields);
            let labels: Vec<&str> = options.iter().filter_map(|option| option["label"].as_str()).collect();
            let placeholder = format!("Senza titolo #{}", company.id);
            labels
                == [
                    "",
                    "Contatti",
                    placeholder.as_str(),
                    "|____Team",
                    "|______Persone",
                    "|____Storia",
                ]
        });

    let mut closing = Article::find_or_fail(company.id).await?;
    update!(closing {
        parent_id: Some(people.id)
    })
    .await?;

    app.get(CREATE)
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .satisfies("fields", |fields: Vec<Value>| {
            let broken: Vec<u64> = parent_options(&fields)
                .iter()
                .filter(|option| {
                    option["label"]
                        .as_str()
                        .is_some_and(|label| label.ends_with("(collegamento al genitore interrotto)"))
                })
                .filter_map(|option| option["value"].as_u64())
                .collect();
            [company.id, team.id, people.id, history.id]
                .iter()
                .all(|id| broken.contains(id))
                && broken.len() == 4
        });
    assert_eq!(Article::find_or_fail(company.id).await?.parent_id, Some(people.id));

    Ok(())
}

#[laravel::test]
async fn a_missing_parent_and_reciprocal_moves_sent_together_are_refused(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let first = Article::compose(article("First", 0)).await?;
    let second = Article::compose(article("Second", 0)).await?;
    let token = login.cookie("XSRF-TOKEN").unwrap();
    let moved = |id: u64, parent: u64, title: &str| {
        let mut input = filled_in();
        input.retain(|(name, _)| !matches!(*name, "title" | "slug") && !name.starts_with("secondary"));
        input.push(("title", title.to_owned()));
        input.push(("slug", title.to_lowercase()));
        input.push(("parent_id", parent.to_string()));
        app.put(edit(id))
            .from(&edit(id))
            .with_cookies_from(&login)
            .header("X-CSRF-TOKEN", token.clone())
            .form(input)
    };

    moved(first.id, second.id + 100, "First")
        .await
        .assert_redirect_back_with_errors(&["parent_id"]);

    let _ = tokio::join!(async { moved(first.id, second.id, "First").await }, async {
        moved(second.id, first.id, "Second").await
    },);

    let links = [
        Article::find_or_fail(first.id).await?.parent_id,
        Article::find_or_fail(second.id).await?.parent_id,
    ];
    assert!(
        links == [Some(second.id), None] || links == [None, Some(first.id)],
        "{links:?}"
    );

    Ok(())
}

#[laravel::test]
async fn the_edit_page_warns_of_each_locale_whose_parent_chain_gives_no_address(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let company = Article::compose(ArticleInput::titled("Company")).await?;
    let history = Article::compose(ArticleInput {
        parent_id: Some(company.id),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: sent("Storia"),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..ArticleInput::titled("History")
    })
    .await?;

    app.get(edit(history.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals(
            "warnings",
            json!([{ "key": "form.noAddress", "params": { "locale": "it" } }]),
        );
    app.get(edit(company.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("warnings", json!([]));

    Ok(())
}

#[laravel::test]
async fn an_article_already_under_home_warns_that_it_has_no_address(app: Application) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let home = Article::compose(ArticleInput {
        slug: sent("home"),
        ..ArticleInput::titled("Home")
    })
    .await?;
    let team = Article::compose(ArticleInput::titled("Team")).await?;
    let edit_page = || async { app.get(edit(team.id)).with_cookies_from(&login).await };
    edit_page().await.assert_inertia().equals("warnings", json!([]));

    // The form refuses Home as a parent: this child is one saved before it did.
    for (table, key) in [("articles", "id"), ("article_translations", "article_id")] {
        db::table(table)
            .filter(db::col(key).eq(team.id))
            .update(db::values! { parent_id: home.id })
            .await?;
    }

    edit_page().await.assert_inertia().equals(
        "warnings",
        json!([{ "key": "form.noAddress", "params": { "locale": "en" } }]),
    );

    Ok(())
}

#[laravel::test]
async fn the_form_disables_home_as_a_parent_and_warns_of_an_address_an_application_route_takes(
    app: Application,
) -> laravel::Result<()> {
    let login = logged_in(&app).await?;
    let home = Article::compose(ArticleInput {
        slug: sent("home"),
        ..ArticleInput::titled("Home")
    })
    .await?;
    let italian_home = Article::compose(ArticleInput {
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: sent("Benvenuti"),
                    slug: sent("home"),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..ArticleInput::titled("Welcome")
    })
    .await?;
    let news = Article::compose(ArticleInput {
        slug: sent("news"),
        ..ArticleInput::titled("News")
    })
    .await?;
    let archive = Article::compose(ArticleInput {
        parent_id: Some(news.id),
        ..ArticleInput::titled("Archive")
    })
    .await?;

    app.get(edit(archive.id))
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals(
            "warnings",
            json!([{ "key": "form.noAddress", "params": { "locale": "en" } }]),
        )
        .satisfies("fields", |fields: Vec<Value>| {
            let options = parent_options(&fields);
            [home.id, italian_home.id].iter().all(|id| {
                options
                    .iter()
                    .any(|option| option["value"] == json!(id) && option["disabled"] == json!(true))
            })
        });

    Ok(())
}
