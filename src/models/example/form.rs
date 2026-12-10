use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_form::{self, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::UploadField;

const IMAGE_UPLOAD: UploadField = UploadField::image(Example::SECTION);
const DOC_UPLOAD: UploadField = UploadField::document(Example::SECTION);

impl Example {
    /// The Admin Section of the Example form, which names its upload routes and its media folder.
    pub const SECTION: &str = "examples";

    /// The form of a new Example, or of the saved `example`.
    pub async fn form_fields(example: Option<&Example>) -> laravel::Result<Vec<FormField>> {
        let mut fields = vec![
            FormField::new("id", "field.id", FieldKind::ReadOnly).saved_record_only(),
            FormField::new("title", "field.title", FieldKind::Input)
                .required()
                .per_locale(),
            FormField::new("slug", "field.slug", FieldKind::ClearableInput).per_locale(),
            FormField::new("description", "field.description", FieldKind::Textarea).per_locale(),
            FormField::new("description_2", "field.description2", FieldKind::RichText).per_locale(),
            FormField::new(
                "image_media_id",
                "field.image",
                admin_form::media_upload(
                    Example::SECTION,
                    "image_media_id",
                    IMAGE_UPLOAD,
                    example.and_then(|example| example.image_media_id),
                )
                .await?,
            ),
            FormField::new(
                "doc_media_id",
                "field.doc",
                admin_form::media_upload(
                    Example::SECTION,
                    "doc_media_id",
                    DOC_UPLOAD,
                    example.and_then(|example| example.doc_media_id),
                )
                .await?,
            ),
            FormField::new("link", "field.extUrl", FieldKind::Link),
            FormField::new("color", "field.color", FieldKind::Colour),
            FormField::new("sort", "field.sort", FieldKind::Sort).start_row(),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox)
                .width("col-span-12 md:col-span-2 justify-end")
                .stop_row(),
        ];
        fields.extend(admin_form::seo_fields());
        fields.extend(["created_at", "updated_at"].map(|key| {
            FormField::new(
                key,
                if key == "created_at" {
                    "column.createdAt"
                } else {
                    "column.updatedAt"
                },
                FieldKind::ReadOnly,
            )
            .saved_record_only()
        }));
        Ok(fields)
    }

    /// The upload field of the form named `key`.
    pub fn upload_field(key: &str) -> Option<UploadField> {
        match key {
            "image_media_id" => Some(IMAGE_UPLOAD),
            "doc_media_id" => Some(DOC_UPLOAD),
            _ => None,
        }
    }

    pub async fn form_values(example: Option<&Example>) -> laravel::Result<Value> {
        let config = laravel::config();
        let mut values = ExampleTranslation::form_text_values(example.map(|example| &*example.translation));
        values.extend(
            [
                ("color", json!(example.and_then(|example| example.color.as_ref()))),
                ("link", json!(example.and_then(|example| example.link.as_ref()))),
                (
                    "image_media_id",
                    json!(example.and_then(|example| example.image_media_id)),
                ),
                ("doc_media_id", json!(example.and_then(|example| example.doc_media_id))),
                ("sort", json!(example.map(|example| example.sort))),
                ("is_active", json!(example.is_none_or(|example| example.is_active))),
            ]
            .map(|(name, value)| (name.to_owned(), value)),
        );
        if let Some(example) = example {
            values.insert("id".into(), json!(example.id));
            values.insert("created_at".into(), json!(example.created_at.to_string()));
            values.insert("updated_at".into(), json!(example.updated_at.to_string()));
        } else {
            values.insert("title".into(), json!(""));
        }

        if let Some(locale) = config.section::<WebsiteLocales>().secondary() {
            let text = match example {
                Some(example) => example.translation_in(locale).await?,
                None => None,
            };
            values.insert(
                "secondary".into(),
                Value::Object(ExampleTranslation::form_text_values(text.as_ref())),
            );
        }
        Ok(Value::Object(values))
    }
}
