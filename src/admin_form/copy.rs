//! The values a Copy starts from: those of its source that the new record form shows and the Admin User may write.

use serde_json::{Map, Value};

use super::{AdminForm, FieldKind, FormField, form_values};
use crate::models::AdminUser;

/// Writes the values of `source` over those of a new record, for the `fields` its form shows to `actor`. Nothing else of
/// the source is read into `values`, such as its id or its timestamps.
pub async fn copy_values<S: AdminForm>(
    source: &S,
    fields: &[FormField],
    actor: &AdminUser,
    values: &mut Value,
) -> laravel::Result<()> {
    let spec = S::field_spec();
    for key in S::NOT_COPIED.iter().chain(S::COPIED_RELATIONS) {
        assert!(spec.declares(key), "{key} of a Copy is not declared in {}", S::SECTION);
    }

    let source = form_values(Some(source)).await?;
    let (Some(source), Some(values)) = (source.as_object(), values.as_object_mut()) else {
        return Ok(());
    };
    for field in fields
        .iter()
        .filter(|field| is_copied::<S>(field) && spec.can_write(field.key, actor))
    {
        for key in field.keys() {
            copy_value(key, source, values);
            if field.per_locale {
                copy_translations(key, source, values);
            }
        }
    }

    Ok(())
}

fn is_copied<S: AdminForm>(field: &FormField) -> bool {
    !S::NOT_COPIED.contains(&field.key)
        && match field.kind {
            FieldKind::MultipleSelect { .. } | FieldKind::RelationCheckboxes { .. } => {
                S::COPIED_RELATIONS.contains(&field.key)
            }
            // A media belongs to one record only.
            FieldKind::DocumentUpload(_) | FieldKind::ImageUpload(_) | FieldKind::ImageCrop(_) => false,
            FieldKind::ReadOnly | FieldKind::Password { .. } | FieldKind::PasswordGenerator => false,
            _ => true,
        }
}

fn copy_value(key: &str, source: &Map<String, Value>, values: &mut Map<String, Value>) {
    if let Some(value) = source.get(key) {
        values.insert(key.to_owned(), value.clone());
    }
}

/// The text of every Secondary Locale: a missing translation leaves its panel empty.
fn copy_translations(key: &str, source: &Map<String, Value>, values: &mut Map<String, Value>) {
    let panels = source.get("secondary").and_then(Value::as_object);
    for (locale, panel) in panels.into_iter().flatten() {
        let copied = values.get_mut("secondary").and_then(|panels| panels.get_mut(locale));
        if let (Some(panel), Some(copied)) = (panel.as_object(), copied.and_then(Value::as_object_mut)) {
            copy_value(key, panel, copied);
        }
    }
}
