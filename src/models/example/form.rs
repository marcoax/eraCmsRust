use serde_json::{Map, Value, json};

use super::{Article, Example, ExampleInput};
use crate::admin_form::{self, AdminForm, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::password_policy::PasswordPolicy;
use crate::models::UploadField;

const IMAGE_UPLOAD: UploadField = UploadField::image(Example::SECTION);
const DOC_UPLOAD: UploadField = UploadField::document(Example::SECTION);
/// The fields that show a Field Kind without a column to save it in.
const UNSAVED: [&str; 6] = [
    "password",
    "file_name",
    "multiple_articles",
    "language",
    "email",
    "typed_password",
];
/// eraCms PHP `GeoMap` `cssClassElement`.
const MAP_WIDTH: &str = "col-span-12 sm:col-span-10";

impl AdminSection for Example {
    const SECTION: &'static str = "examples";
    const PAGE_TITLE: &'static str = "Examples";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Example::query().with(Example::translation).find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.translation.title
    }

    fn attached_media(&self) -> Vec<u64> {
        [self.image_media_id, self.doc_media_id, self.image_crop_media_id]
            .into_iter()
            .flatten()
            .collect()
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

impl AdminForm for Example {
    type Input = ExampleInput;

    async fn fields(example: Option<&Example>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        let mut nodes = Article::tree_nodes().await?;
        nodes.sort_by(|a, b| a.title.cmp(&b.title).then(a.id.cmp(&b.id)));
        let options: Vec<_> = nodes
            .iter()
            .map(|node| RelationOption {
                value: node.id,
                label: node.title.clone(),
            })
            .collect();
        let tree = admin_form::parent_tree(nodes, None);
        let languages = [("en", "English"), ("it", "Italiano")]
            .map(|(value, label)| RelationOption {
                value: value.to_owned(),
                label: label.to_owned(),
            })
            .to_vec();
        let min_length = laravel::config().section::<PasswordPolicy>().required_length();
        let mut fields = vec![
            FormField::new(
                "article_id",
                "field.articleRelation",
                FieldKind::Select {
                    options: options.clone(),
                },
            ),
            FormField::new(
                "article_2_id",
                "field.searchableArticleRelation",
                FieldKind::SearchableSelect {
                    options: options.clone(),
                },
            )
            .required(),
            FormField::new("article_3_id", "field.articleRelationTree", tree),
            FormField::new(
                "multiple_articles",
                "field.articleRelationMultiple",
                FieldKind::MultipleSelect {
                    options: options.clone(),
                },
            ),
            FormField::new("language", "form.locale", FieldKind::TextSelect { options: languages }),
            FormField::new("title", "field.title", FieldKind::CopyableInput)
                .required()
                .per_locale(),
            FormField::new("date", "field.datePicker", FieldKind::Date).tip("field.datePickerTip"),
            FormField::new(
                "date_start",
                "field.dateStart",
                FieldKind::DateRange {
                    end: "date_end",
                    end_label: "field.dateEnd",
                },
            ),
            FormField::new("time", "field.timePicker", FieldKind::Time).tip("field.timePickerTip"),
            FormField::new("slug", "field.slug", FieldKind::ClearableInput).per_locale(),
            FormField::new("code", "field.code", FieldKind::CodeGenerator),
            FormField::new("password", "field.password", FieldKind::PasswordGenerator).required(),
            FormField::new("email", "column.email", FieldKind::Email),
            FormField::new(
                "typed_password",
                "field.typedPassword",
                FieldKind::Password {
                    min_length: Some(min_length),
                },
            ),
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
                "image_crop_media_id",
                "field.imageCrop",
                admin_form::image_crop(
                    "image_crop",
                    admin_form::SQUARE_CROPPER,
                    example.and_then(|example| example.image_crop_media_id),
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
            FormField::new("lat", "field.position", admin_form::coordinates("lng")).width(MAP_WIDTH),
            FormField::integer("sort", "field.sort", &super::SORT),
            FormField::new("file_name", "field.fileName", FieldKind::ReadOnly),
            FormField::new(
                "example_articles",
                "field.articleRelationCheckboxes",
                FieldKind::RelationCheckboxes { options },
            ),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox)
                .width("col-span-12 md:col-span-2 justify-end"),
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

    /// The per-locale fields come from the translated text block, and the checked Articles from their relation. A new
    /// Example starts active. eraCms PHP keeps neither the password nor a file name: the generated password is never
    /// saved, and an Example has no file name. The keys of `UNSAVED` only show their Field Kind.
    async fn extra_values(example: Option<&Example>) -> laravel::Result<Map<String, Value>> {
        let mut values = Example::text_form_values(example).await?;
        let example_articles = match example {
            Some(example) => {
                example
                    .articles()
                    .query()
                    .order_by(Article::id.asc())
                    .pluck(Article::id)
                    .await?
            }
            None => Vec::new(),
        };
        values.insert("example_articles".into(), json!(example_articles));
        values.extend(UNSAVED.map(|key| (key.to_owned(), Value::Null)));
        match example {
            Some(example) => {
                values.insert("created_at".into(), json!(example.created_at.to_string()));
                values.insert("updated_at".into(), json!(example.updated_at.to_string()));
            }
            None => {
                values.insert("is_active".into(), json!(true));
            }
        }

        Ok(values)
    }

    async fn create_record(input: ExampleInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        Example::save_form(None, input).await
    }

    async fn update_record(self, input: ExampleInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        Example::save_form(Some(self.id), input).await.map(drop)
    }
}

impl Example {
    /// The upload field of the form named `key`.
    pub fn upload_field(key: &str) -> Option<UploadField> {
        match key {
            "image_media_id" => Some(IMAGE_UPLOAD),
            "doc_media_id" => Some(DOC_UPLOAD),
            _ => None,
        }
    }
}
