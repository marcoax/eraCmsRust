//! The validation messages an Admin User reads: the framework's in their Admin Locale, ours as Label keys.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use app::admin_list::{ColumnKind, ListSection};
use app::config::admin_list::SECTIONS;
use app::models::{Article, Example, ExampleInput, Setting, Social, State};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::validation::{Rule, Rules, ValidationError};
use laravel::{Application, lang};
use serde_json::{Map, Value, json};

use crate::common::{self, authenticated, italian_superuser, login, login_in_italian, with_store};

const ITALIAN_LABELS: &str = include_str!("../../resources/js/i18n/it/admin.json");
const ENGLISH_LABELS: &str = include_str!("../../resources/js/i18n/en/admin.json");
const ITALIAN_MESSAGES: &str = include_str!("../../lang/it.json");

fn catalog(json: &str) -> Value {
    serde_json::from_str(json).expect("a valid catalog")
}

fn label<'a>(catalog: &'a Value, key: &str) -> Option<&'a str> {
    key.split('.')
        .try_fold(catalog, |group, part| group.get(part))?
        .as_str()
}

async fn submit(request: TestRequest, session: &TestResponse, body: &Value) -> Map<String, Value> {
    let response = authenticated(request, session)
        .header("Accept", "application/json")
        .json(body)
        .await;
    response.assert_status(422);
    response.json()["errors"]
        .as_object()
        .expect("the errors by field")
        .clone()
}

/// The name the framework gives the field in the current language.
async fn field_name(field: &str) -> String {
    let rules = Rules::new().field(field, [Rule::required().message(":attribute")]);
    let Err(ValidationError::Invalid(errors)) = rules.validate(&Map::new()).await else {
        panic!("{field} is missing");
    };
    errors.errors()[field][0].clone()
}

/// The Label key each input key of a form is drawn with, a control with two inputs giving both.
fn drawn_labels(fields: &Value) -> BTreeMap<String, String> {
    let mut labels = BTreeMap::new();
    for field in fields.as_array().expect("the form's fields") {
        let mut add = |key: &Value, label: &Value| {
            if let (Some(key), Some(label)) = (key.as_str(), label.as_str()) {
                labels.insert(key.to_owned(), label.to_owned());
            }
        };
        add(&field["key"], &field["label"]);
        add(&field["end"], &field["endLabel"]);
        add(&field["lng"], &field["label"]);
        add(&field["cropped"], &field["label"]);
    }
    labels
}

struct Form {
    section: &'static ListSection,
    labels: BTreeMap<String, String>,
    /// Every key the form draws or fills, the Secondary Locale's as `secondary.it.<key>`.
    inputs: Vec<String>,
}

async fn forms(app: &Application, session: &TestResponse) -> Vec<Form> {
    let mut forms = Vec::new();
    for section in SECTIONS.iter().filter(|section| section.routes.form.is_some()) {
        let url = format!("/admin-era/create/{}", section.routes.key);
        let page = app.get(&url).with_cookies_from(session).await;
        let page = page.assert_inertia();
        let labels = drawn_labels(page.prop("fields").expect("the form's fields"));
        let values = page
            .prop("values")
            .and_then(Value::as_object)
            .expect("the form's values");
        let secondary = values.get("secondary").and_then(|panels| panels["it"].as_object());
        let mut inputs: Vec<String> = labels
            .keys()
            .chain(values.keys())
            .filter(|key| *key != "secondary")
            .cloned()
            .chain(
                secondary
                    .into_iter()
                    .flat_map(Map::keys)
                    .map(|key| format!("secondary.it.{key}")),
            )
            .collect();
        inputs.sort();
        inputs.dedup();
        forms.push(Form {
            section,
            labels,
            inputs,
        });
    }
    forms
}

/// A request giving each of `inputs` a value no field accepts.
fn unreadable<'a>(inputs: impl IntoIterator<Item = &'a String>) -> Value {
    let mut body = json!({});
    for input in inputs {
        match input.strip_prefix("secondary.it.") {
            Some(key) => body["secondary"]["it"][key] = json!({ "unreadable": true }),
            None => body[input] = json!({ "unreadable": true }),
        }
    }
    body
}

/// Which fields a form validates is asked to the server: every input is sent with a value no field accepts, then the
/// ones it did not refuse are sent alone, so that the rules behind a value of any type run too.
///
/// It cannot see an input neither drawn by the form nor among its values. Those of the requests that are not a form
/// are listed by hand in `every_validated_input_outside_a_form_has_its_italian_name`.
#[laravel::test(app = with_store)]
async fn every_validated_form_field_has_its_italian_form_label(app: Application) -> laravel::Result<()> {
    let session = italian_superuser(&app).await?;
    lang::set_locale("it");
    let italian = catalog(ITALIAN_LABELS);
    let messages = catalog(ITALIAN_MESSAGES);
    let templates = messages.as_object().unwrap();
    let forms = forms(&app, &session).await;
    // A field without a control, as the slug of a Faq, takes the Label another section draws it with.
    let shared: BTreeMap<_, _> = forms.iter().flat_map(|form| form.labels.clone()).collect();

    let mut wrong = Vec::new();
    for form in &forms {
        let key = form.section.routes.key;
        let url = format!("/admin-era/create/{key}");
        let mut errors = submit(app.post(&url), &session, &unreadable(&form.inputs)).await;
        let accepted: Vec<_> = form
            .inputs
            .iter()
            .filter(|input| !errors.contains_key(*input))
            .collect();
        errors.extend(submit(app.post(&url), &session, &unreadable(accepted)).await);

        for (field, messages) in errors {
            let input = field.strip_prefix("secondary.it.").unwrap_or(&field);
            let Some(expected) = form
                .labels
                .get(input)
                .or_else(|| shared.get(input))
                .and_then(|key| label(&italian, key))
            else {
                wrong.push(format!("{key}.{field} has no form label"));
                continue;
            };
            let message = messages[0].as_str().expect("a message");
            let is_named = if label(&italian, message).is_some() {
                field_name(input).await == expected
            } else {
                templates
                    .values()
                    .filter_map(Value::as_str)
                    .any(|template| template.replace(":attribute", expected) == message)
            };
            if !is_named {
                wrong.push(format!("{key}.{field} is not named `{expected}`: {message}"));
            }
        }
    }

    assert!(wrong.is_empty(), "Translate in lang/it.json:\n{}", wrong.join("\n"));
    Ok(())
}

fn with_placeholder_content() -> Application {
    app::testing::configure()
        .with_env("ERACMS_PLACEHOLDER_CONTENT", "true")
        .create()
}

/// A new validated input outside a form must be added here: nothing lists them.
#[laravel::test(app = with_placeholder_content)]
async fn every_validated_input_outside_a_form_has_its_italian_name(app: Application) -> laravel::Result<()> {
    let session = italian_superuser(&app).await?;

    for (request, field, name) in [
        (app.delete("/admin-era/list/states"), "ids", "Elementi selezionati"),
        (app.post("/admin-era/media/articles/doc_media_id"), "file", "File"),
        (
            app.post("/admin-era/list/articles/placeholder-content"),
            "size",
            "Lunghezza del testo",
        ),
    ] {
        let errors = submit(request, &session, &json!({})).await;
        assert_eq!(
            Value::Object(errors),
            json!({ field: [format!("Il campo {name} è richiesto.")] }),
            "Translate `{field}` in lang/it.json"
        );
    }
    Ok(())
}

/// An inline edit is refused beside the list, so its field may also have the name of its column.
#[laravel::test]
async fn every_editable_column_has_its_italian_label(app: Application) -> laravel::Result<()> {
    let session = italian_superuser(&app).await?;
    lang::set_locale("it");
    let italian = catalog(ITALIAN_LABELS);
    let labels: BTreeMap<_, _> = forms(&app, &session)
        .await
        .into_iter()
        .map(|form| (form.section.routes.key, form.labels))
        .collect();

    for section in SECTIONS {
        for column in section
            .columns
            .iter()
            .filter(|column| column.kind == ColumnKind::Editable)
        {
            let form_label = labels
                .get(section.routes.key)
                .and_then(|labels| labels.get(column.key))
                .and_then(|key| label(&italian, key));
            let name = field_name(column.key).await;
            assert!(
                Some(name.as_str()) == form_label || Some(name.as_str()) == label(&italian, column.label),
                "{}.{} is named `{name}`: translate it in lang/it.json",
                section.routes.key,
                column.key
            );
        }
    }
    Ok(())
}

/// `lang:publish` lists the framework's messages: here it writes them all to a new file, outside the repository.
async fn published_messages() -> Value {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let app = app::testing::on_empty_database("testing")
        .with_env("APP_BASE_PATH", directory.path().to_str().unwrap())
        .create();
    app.command("lang:publish it").await.assert_successful();
    catalog(&fs::read_to_string(directory.path().join("lang/it.json")).unwrap())
}

#[tokio::test]
async fn the_language_skill_checks_every_framework_message_before_publication() {
    let reference = include_str!("../../.agents/skills/eracms-rust-adding-a-language/scripts/framework-messages.json");
    assert_eq!(
        catalog(reference),
        published_messages().await,
        "Regenerate framework-messages.json with lang:publish it in an empty directory"
    );
}

#[tokio::test]
async fn every_framework_validation_message_is_translated_with_its_placeholders() {
    let published = published_messages().await;

    let placeholders = |text: &str| {
        let mut names: Vec<String> = text
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
            .filter(|word| word.len() > 1 && word.starts_with(':'))
            .map(str::to_owned)
            .collect();
        names.sort();
        names
    };
    let messages = catalog(ITALIAN_MESSAGES);
    let validation = published
        .as_object()
        .unwrap()
        .keys()
        .filter(|english| english.contains(":attribute") || *english == "The password is incorrect.");
    let mut count = 0;
    for english in validation {
        let italian = messages[english].as_str().unwrap_or_default();
        assert!(!italian.is_empty(), "`{english}` has no translation");
        assert_eq!(placeholders(english), placeholders(italian), "{english}");
        count += 1;
    }
    assert!(count > 100, "the framework published only {count} validation messages");
}

/// The page would show a key missing from a catalog as written.
#[test]
fn every_message_key_in_the_code_is_in_both_label_catalogs() {
    let catalogs = [catalog(ENGLISH_LABELS), catalog(ITALIAN_LABELS)];
    let is_label = |catalog: &Value, key: &str| {
        // A Label with a count has only its plural forms.
        label(catalog, key).is_some() || label(catalog, &format!("{key}_other")).is_some()
    };
    let mut directories = vec![PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
    let mut count = 0;
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            // Unit tests, last in their file, use keys of their own.
            let source = source.split("#[cfg(test)]").next().unwrap();
            let keys = source.split('"').filter(|text| {
                text.split_once('.').is_some_and(|(group, key)| {
                    catalogs.iter().any(|catalog| catalog[group].is_object())
                        && key.chars().all(|c| c.is_ascii_alphanumeric())
                })
            });
            for key in keys {
                assert!(
                    catalogs.iter().all(|catalog| is_label(catalog, key)),
                    "{key} of {} is missing from a catalog",
                    path.display()
                );
                count += 1;
            }
        }
    }
    assert!(count > 50, "only {count} keys found");
}

/// The messages that were written in English in our code.
#[laravel::test]
async fn our_messages_are_label_keys(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "su").await?;
    let last = Article::compose(common::article("Ultimo", i32::MAX)).await?;
    let mut example = ExampleInput::titled("Ultimo");
    example.sort = Some(i32::MAX);
    example.article_2_id = Some(last.id);
    Example::save_form(None, example).await?;

    let article = |changes: Value| merged(json!({ "title": "Nuovo", "is_active": true }), changes);
    let example = |changes: Value| {
        let secondary = json!({ "title": "Nuovo" });
        merged(
            json!({ "title": "New", "is_active": true, "article_2_id": last.id, "secondary": { "it": secondary } }),
            changes,
        )
    };
    let articles = "/admin-era/create/articles";
    let examples = "/admin-era/create/examples";
    for (url, body, field, key) in [
        (
            articles,
            article(json!({ "parent_id": 999_999 })),
            "parent_id",
            "form.invalidParent",
        ),
        (articles, article(json!({})), "sort", "form.siblingSortUnavailable"),
        (
            articles,
            article(json!({ "title": "???", "sort": 1 })),
            "slug",
            "form.slugNotGenerated",
        ),
        (
            articles,
            article(json!({ "slug": "ultimo", "sort": 1 })),
            "slug",
            "form.slugTaken",
        ),
        (
            examples,
            example(json!({ "article_2_id": null })),
            "article_2_id",
            "form.articleRequired",
        ),
        (
            examples,
            example(json!({ "article_id": 999_999 })),
            "article_id",
            "form.invalidArticle",
        ),
        (
            examples,
            example(json!({ "example_articles": [999_999] })),
            "example_articles",
            "form.invalidArticles",
        ),
        (examples, example(json!({})), "sort", "form.sortUnavailable"),
        (
            "/admin-era/create/faqs",
            article(json!({})),
            "description",
            "form.descriptionRequired",
        ),
    ] {
        assert_eq!(
            submit(app.post(url), &session, &body).await[field],
            json!([key]),
            "{body}"
        );
    }

    let own_parent = article(json!({ "parent_id": last.id }));
    let errors = submit(app.put(common::edit_article(last.id)), &session, &own_parent).await;
    assert_eq!(errors["parent_id"], json!(["form.parentCycle"]));
    assert_eq!(
        (Article::query().count().await?, Example::query().count().await?),
        (1, 1)
    );
    Ok(())
}

fn merged(mut body: Value, changes: Value) -> Value {
    body.as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    body
}

#[laravel::test]
async fn a_refused_form_answers_in_the_locale_of_each_admin_user(app: Application) -> laravel::Result<()> {
    let italian = login_in_italian(&app, "su").await?;
    let english = login(&app, "su").await?;
    let long = "a".repeat(256);
    let social = json!({
        "title": "", "icon": "a".repeat(65), "link": long, "sort": -1, "is_active": true,
    });
    let expected_italian = json!({
        "title": ["list.titleRequired"],
        "icon": ["Font-Awesome class non può contenere più di 64 caratteri."],
        "link": ["Social link non può contenere più di 255 caratteri."],
        "sort": ["Ordinamento deve essere almeno 0."],
    });
    let expected_english = json!({
        "title": ["list.titleRequired"],
        "icon": ["The Font-Awesome class field must not be greater than 64 characters."],
        "link": ["The social link field must not be greater than 255 characters."],
        "sort": ["The sort field must be at least 0."],
    });

    // Italian on both sides of English: a request's language must not reach the next one.
    for (session, expected) in [
        (&italian, &expected_italian),
        (&english, &expected_english),
        (&italian, &expected_italian),
    ] {
        let errors = submit(app.post("/admin-era/create/socials"), session, &social).await;
        assert_eq!(&Value::Object(errors), expected);
    }
    assert_eq!(Social::query().count().await?, 0);

    let state = json!({ "country_id": null, "title": long, "is_active": true });
    let errors = submit(app.post("/admin-era/create/states"), &italian, &state).await;
    assert_eq!(errors["title"], json!(["Nome non può contenere più di 255 caratteri."]));
    assert_eq!(State::query().count().await?, 0);
    Ok(())
}

/// The message names the other fields of the panel too, each by its Label.
#[laravel::test]
async fn a_secondary_locale_error_names_its_fields_in_italian(app: Application) -> laravel::Result<()> {
    let session = login_in_italian(&app, "su").await?;
    let faq = json!({
        "title": "Orari", "description": "<p>Testo</p>", "is_active": true,
        "secondary": { "it": { "title": "", "description": "<p>Text</p>" } },
    });

    let errors = submit(app.post("/admin-era/create/faqs"), &session, &faq).await;

    let message = errors["secondary.it.title"][0].as_str().unwrap();
    assert!(message.starts_with("Il campo Titolo è richiesto quando "), "{message}");
    assert!(
        message.contains("Descrizione") && !message.contains("secondary"),
        "{message}"
    );
    Ok(())
}

#[laravel::test]
async fn a_refused_inline_edit_answers_in_the_locale_of_each_admin_user(app: Application) -> laravel::Result<()> {
    let italian = login_in_italian(&app, "su").await?;
    let english = login(&app, "su").await?;
    let setting = create!(Setting::factory() { value: "Kept" }).await?;
    let url = format!("/admin-era/list/settings/{}", setting.id);
    let change = json!({ "field": "value", "value": "a".repeat(256) });

    for (session, message) in [
        (&italian, "Valore non può contenere più di 255 caratteri."),
        (&english, "The value field must not be greater than 255 characters."),
        (&italian, "Valore non può contenere più di 255 caratteri."),
    ] {
        let errors = submit(app.patch(&url), session, &change).await;
        assert_eq!(errors["value"], json!([message]));
    }
    assert_eq!(Setting::find_or_fail(setting.id).await?.value.as_deref(), Some("Kept"));
    Ok(())
}

/// The login has no Admin User yet: its messages are Label keys, and a type error stays in English.
#[laravel::test]
async fn a_page_without_an_admin_user_stays_in_english(app: Application) -> laravel::Result<()> {
    login_in_italian(&app, "su").await?;

    app.post("/admin-era/login")
        .header("Accept", "application/json")
        .header("Accept-Language", "it")
        .json(json!({ "email": { "unreadable": true }, "password": "secret" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.email", ["The email field must be a string."]);
    Ok(())
}
