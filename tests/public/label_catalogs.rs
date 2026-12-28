use std::collections::BTreeSet;

use serde_json::Value;

#[test]
fn the_website_label_catalogs_have_matching_keys_in_english_and_italian() {
    let keys = |catalog| {
        let value: Value = serde_json::from_str(catalog).expect("valid Label catalog JSON");
        let mut keys = BTreeSet::new();
        label_keys(&value, "", &mut keys);
        keys
    };
    assert_eq!(
        keys(include_str!("../../resources/js/i18n/en/website.json")),
        keys(include_str!("../../resources/js/i18n/it/website.json")),
    );
}

fn label_keys(value: &Value, path: &str, keys: &mut BTreeSet<String>) {
    match value {
        Value::Object(group) => {
            for (key, value) in group {
                let child = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                label_keys(value, &child, keys);
            }
        }
        Value::String(label) if !path.is_empty() && !label.trim().is_empty() => {
            keys.insert(path.to_owned());
        }
        _ => panic!("Invalid Label at `{path}`"),
    }
}
