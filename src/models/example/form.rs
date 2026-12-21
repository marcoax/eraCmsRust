use serde_json::{Map, Value, json};

use super::{Article, Example, ExampleInput};
use crate::admin_form::{self, AdminForm, AdminSection, FieldKind, FormField, RelationOption};
use crate::field_spec::FieldSpec;

/// The fields that show a Field Kind without a column to save it in.
const UNSAVED: [&str; 6] = [
    "password",
    "file_name",
    "multiple_articles",
    "language",
    "email",
    "typed_password",
];
impl AdminSection for Example {
    const SECTION: &'static str = "examples";
    const PAGE_TITLE: &'static str = "Examples";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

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
        let spec = Self::field_spec();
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
        let upload =
            async |key, media_id: Option<u64>| admin_form::media_upload(Example::SECTION, key, &spec, media_id).await;
        let populated = [
            (
                "article_id",
                FieldKind::Select {
                    options: options.clone(),
                },
            ),
            (
                "article_2_id",
                FieldKind::SearchableSelect {
                    options: options.clone(),
                },
            ),
            ("article_3_id", tree),
            (
                "multiple_articles",
                FieldKind::MultipleSelect {
                    options: options.clone(),
                },
            ),
            (
                "image_media_id",
                upload("image_media_id", example.and_then(|example| example.image_media_id)).await?,
            ),
            (
                "image_crop_media_id",
                admin_form::image_crop(
                    "image_crop",
                    admin_form::SQUARE_CROPPER,
                    example.and_then(|example| example.image_crop_media_id),
                )
                .await?,
            ),
            (
                "doc_media_id",
                upload("doc_media_id", example.and_then(|example| example.doc_media_id)).await?,
            ),
            ("example_articles", FieldKind::RelationCheckboxes { options }),
        ];
        Ok(spec.form_fields_with(populated))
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
                values.insert(
                    "is_active".into(),
                    json!(Self::field_spec().checkbox_default("is_active")),
                );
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
