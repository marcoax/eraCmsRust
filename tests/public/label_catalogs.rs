use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

#[test]
fn the_website_label_catalogs_have_matching_keys_in_english_and_italian() {
    let keys = |catalog| labels(catalog).into_keys().collect::<BTreeSet<_>>();
    assert_eq!(
        keys(include_str!("../../resources/js/i18n/en/website.json")),
        keys(include_str!("../../resources/js/i18n/it/website.json")),
    );
}

/// Reads whatever files are there, so a new language needs no change here.
#[test]
fn every_label_catalog_and_server_message_file_agrees_with_english() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let languages: Value = serde_json::from_str(&read(&root.join("resources/languages.json"))).expect("valid JSON");
    let listed: BTreeSet<&str> = languages
        .as_array()
        .expect("a list of languages")
        .iter()
        .map(|language| language["code"].as_str().expect("a code"))
        .collect();
    let catalogs = root.join("resources/js/i18n");
    let mut problems = Vec::new();
    let mut checked = 0;

    for directory in entries(&catalogs).into_iter().filter(|path| path.is_dir()) {
        let code = directory.file_name().unwrap().to_str().unwrap();
        if !listed.contains(code) {
            problems.push(format!("{code} is not in resources/languages.json"));
        }
        for file in entries(&directory) {
            let name = file.file_name().unwrap();
            let english = read(&catalogs.join("en").join(name));
            let found = label_problems(&english, &read(&file));
            problems.extend(
                found
                    .into_iter()
                    .map(|problem| format!("{}: {problem}", file.display())),
            );
            checked += 1;
        }
    }
    for file in entries(&root.join("lang")) {
        let code = file.file_stem().unwrap().to_str().unwrap();
        if !listed.contains(code) {
            problems.push(format!("{code} is not in resources/languages.json"));
        }
        let found = message_problems(&read(&file));
        problems.extend(
            found
                .into_iter()
                .map(|problem| format!("{}: {problem}", file.display())),
        );
        checked += 1;
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(checked >= 5, "only {checked} files found");
}

#[test]
fn a_different_placeholder_or_an_unknown_label_is_a_problem() {
    let english = r#"{"a": {"hello": "Hello {{name}}", "item_one": "One item", "item_other": "{{count}} items"}}"#;
    for (translation, problems) in [
        (r#"{}"#, 0),
        (r#"{"a": {"hello": "Salut {{name}}"}}"#, 0),
        (
            r#"{"a": {"item_few": "{{count}} x", "item_zero": "none", "item_many": "{{count}} y"}}"#,
            0,
        ),
        (r#"{"a": {"hello": "Salut {{nom}}"}}"#, 1),
        (r#"{"a": {"hello": "Salut"}}"#, 1),
        (r#"{"a": {"item_other": "items"}}"#, 1),
        (r#"{"a": {"item_few": "{{total}} x"}}"#, 1),
        (r#"{"a": {"bye": "Salut"}}"#, 1),
    ] {
        assert_eq!(label_problems(english, translation).len(), problems, "{translation}");
    }

    for (messages, problems) in [
        (r#"{"The :attribute field.": ""}"#, 0),
        (r#"{"The :attribute field.": "Le champ :Attribute."}"#, 0),
        (
            r#"{":count files": {"one": "un fichier", "other": ":count fichiers"}}"#,
            0,
        ),
        (r#"{"The :attribute field.": "Le champ :ATTRIBUTE."}"#, 0),
        (r#"{"The :attribute field.": "Le champ :aTtribute."}"#, 1),
        (r#"{"The :attribute field.": "Le champ."}"#, 1),
        (r#"{"The :attribute field.": "Le champ :attribut."}"#, 1),
        (r#"{":count files": {"other": ":total fichiers"}}"#, 1),
    ] {
        assert_eq!(message_problems(messages).len(), problems, "{messages}");
    }
}

/// A translation may omit any Label. A plural form may also be one English does not have, and may leave out the count.
fn label_problems(english: &str, translation: &str) -> Vec<String> {
    let english = labels(english);
    labels(translation)
        .into_iter()
        .filter_map(|(key, text)| {
            let plural = key.rsplit_once('_').filter(|(_, form)| is_plural_form(form));
            let original = english
                .get(&key)
                .or_else(|| english.get(&format!("{}_other", plural?.0)));
            let Some(original) = original else {
                return Some(format!("`{key}` does not exist in English"));
            };
            let mut expected = placeholders(original);
            let mut found = placeholders(&text);
            if let Some((_, form)) = plural
                && form != "other"
            {
                expected.remove("{{count}}");
                found.remove("{{count}}");
            }
            (expected != found).then(|| format!("`{key}` has {found:?}, English has {expected:?}"))
        })
        .collect()
}

/// A server message is keyed by its English text, and an empty translation is a missing one.
fn message_problems(messages: &str) -> Vec<String> {
    let messages: BTreeMap<String, Value> = serde_json::from_str(messages).expect("valid server messages");
    let mut problems = Vec::new();
    for (english, translation) in &messages {
        let (forms, is_plural): (Vec<&Value>, bool) = match translation {
            Value::Object(forms) => (forms.values().collect(), true),
            text => (vec![text], false),
        };
        for form in forms {
            let form = form.as_str().expect("a text");
            let mut expected = placeholders(english);
            let mut found = placeholders(form);
            if is_plural {
                expected.remove(":count");
                found.remove(":count");
            }
            if !form.is_empty() && expected != found {
                problems.push(format!("`{english}` is translated as `{form}`"));
            }
        }
    }
    problems
}

fn is_plural_form(form: &str) -> bool {
    ["zero", "one", "two", "few", "many", "other"].contains(&form)
}

/// The `{{name}}` of a Label, or the `:name` of a server message in its supported capitalizations.
fn placeholders(text: &str) -> BTreeSet<String> {
    let labels = text
        .split("{{")
        .skip(1)
        .filter_map(|rest| rest.split_once("}}"))
        .map(|(name, _)| format!("{{{{{}}}}}", name.trim()));
    let messages = text.split(':').skip(1).filter_map(|rest| {
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return None;
        }
        let mut canonical = name;
        if canonical == canonical.to_ascii_uppercase() {
            canonical.make_ascii_lowercase();
        } else {
            canonical[..1].make_ascii_lowercase();
        }
        Some(format!(":{canonical}"))
    });
    labels.chain(messages).collect()
}

/// Each Label of a catalog by its dotted key.
fn labels(catalog: &str) -> BTreeMap<String, String> {
    fn walk(value: &Value, path: &str, labels: &mut BTreeMap<String, String>) {
        match value {
            Value::Object(group) => {
                for (key, value) in group {
                    let child = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    walk(value, &child, labels);
                }
            }
            Value::String(label) if !path.is_empty() && !label.trim().is_empty() => {
                labels.insert(path.to_owned(), label.clone());
            }
            _ => panic!("Invalid Label at `{path}`"),
        }
    }

    let value = serde_json::from_str(catalog).expect("valid Label catalog JSON");
    let mut labels = BTreeMap::new();
    walk(&value, "", &mut labels);
    labels
}

fn entries(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .expect("a directory")
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| !path.file_name().unwrap().to_string_lossy().starts_with('.'))
        .collect()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
