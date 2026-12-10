//! The Article's admin form, after eraCms PHP `Article::getFieldSpec`: fields in the same order and rows.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::{Article, ArticleTranslation};
use crate::admin_form::{self, FieldKind, FormField, TreeNode};
use crate::config::website_locales::WebsiteLocales;
use crate::models::UploadField;

const IMAGE_UPLOAD: UploadField = UploadField::image(Article::SECTION);
const DOC_UPLOAD: UploadField = UploadField::document(Article::SECTION);

/// The lengths search engines show in full, from eraCms PHP `seotools.lara_setting`.
const SEO_TITLE_LENGTH: u16 = 65;
const SEO_DESCRIPTION_LENGTH: u16 = 160;
const SEO_DESCRIPTION_LINES: u8 = 8;

impl Article {
    /// The Admin Section of the Article form, which names its upload routes and its media folder.
    pub const SECTION: &str = "articles";

    /// The form of a new Article, or of the saved `article`.
    pub async fn form_fields(article: Option<&Article>) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::new("id", "field.id", FieldKind::ReadOnly).saved_record_only(),
            FormField::new("parent_id", "field.parent", Article::parent_tree(article).await?),
            FormField::new("color", "field.color", FieldKind::Colour),
            FormField::new("menu_title", "field.menuTitle", FieldKind::Input).per_locale(),
            FormField::new("title", "field.title", FieldKind::Input)
                .required()
                .per_locale(),
            FormField::new("subtitle", "field.subtitle", FieldKind::Input)
                .per_locale()
                .width("col-span-12 md:col-span-4")
                .start_row(),
            FormField::new("slug", "field.slug", FieldKind::ClearableInput)
                .per_locale()
                .stop_row()
                .width("col-span-12 md:col-span-4"),
            FormField::new("description", "field.description", FieldKind::RichText).per_locale(),
            FormField::new("abstract", "field.additional", FieldKind::RichText).per_locale(),
            FormField::new("link", "field.extUrl", FieldKind::Link),
            FormField::new(
                "image_media_id",
                "field.image",
                admin_form::media_upload(
                    Article::SECTION,
                    "image_media_id",
                    IMAGE_UPLOAD,
                    article.and_then(|article| article.image_media_id),
                )
                .await?,
            ),
            FormField::new(
                "doc_media_id",
                "field.doc",
                admin_form::media_upload(
                    Article::SECTION,
                    "doc_media_id",
                    DOC_UPLOAD,
                    article.and_then(|article| article.doc_media_id),
                )
                .await?,
            ),
            FormField::new("video", "field.video", FieldKind::Input),
            FormField::new("sort", "field.sort", FieldKind::Sort).start_row(),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox)
                .width("col-span-12 md:col-span-2 justify-end")
                .stop_row(),
            FormField::new(
                "seo_title",
                "seo.title",
                FieldKind::CountedText {
                    recommended_length: SEO_TITLE_LENGTH,
                    lines: None,
                    hint: "seo.titleHint",
                },
            )
            .per_locale()
            .in_seo_tab(),
            FormField::new(
                "seo_description",
                "seo.description",
                FieldKind::CountedText {
                    recommended_length: SEO_DESCRIPTION_LENGTH,
                    lines: Some(SEO_DESCRIPTION_LINES),
                    hint: "seo.descriptionHint",
                },
            )
            .per_locale()
            .in_seo_tab(),
            FormField::new("seo_no_index", "seo.noIndex", FieldKind::Switch)
                .per_locale()
                .in_seo_tab(),
        ])
    }

    /// The upload field of the form named `key`.
    pub fn upload_field(key: &str) -> Option<UploadField> {
        match key {
            "image_media_id" => Some(IMAGE_UPLOAD),
            "doc_media_id" => Some(DOC_UPLOAD),
            _ => None,
        }
    }

    /// Every Article titled in the Primary Locale, read with two queries whatever the size of the tree.
    ///
    /// Titles are matched here rather than eager loaded: `with(Article::translation)` grew quadratically past a thousand Articles...
    async fn parent_tree(article: Option<&Article>) -> laravel::Result<FieldKind> {
        let config = laravel::config();
        let primary = &config.section::<WebsiteLocales>().primary;
        let mut titles: HashMap<u64, String> = ArticleTranslation::query()
            .filter(ArticleTranslation::locale.eq(primary))
            .get()
            .await?
            .into_iter()
            .map(|text| (text.article_id, text.title))
            .collect();
        let nodes = Article::query()
            .get()
            .await?
            .into_iter()
            .map(|node| TreeNode {
                id: node.id,
                parent_id: node.parent_id,
                sort: node.sort,
                title: titles.remove(&node.id).unwrap_or_default(),
            })
            .collect();

        Ok(admin_form::parent_tree(nodes, article.map(|article| article.id)))
    }

    /// What the form starts from: every field of `ArticleInput` but `template_id`, which the form never writes.
    ///
    /// Per-locale fields hold the Primary Locale text (`translation` must be loaded) and, on a multilingual installation,
    /// `secondary` holds the Secondary Locale text, blank when the Article has none: the form always posts it back.
    pub async fn form_values(article: Option<&Article>) -> laravel::Result<Value> {
        let config = laravel::config();
        let mut values = ArticleTranslation::form_text_values(article.map(|article| &*article.translation));
        values.extend(
            [
                ("parent_id", json!(article.and_then(|article| article.parent_id))),
                ("color", json!(article.and_then(|article| article.color.as_ref()))),
                ("link", json!(article.and_then(|article| article.link.as_ref()))),
                ("video", json!(article.and_then(|article| article.video.as_ref()))),
                (
                    "image_media_id",
                    json!(article.and_then(|article| article.image_media_id)),
                ),
                ("doc_media_id", json!(article.and_then(|article| article.doc_media_id))),
                ("sort", json!(article.map(|article| article.sort))),
                ("is_active", json!(article.is_some_and(|article| article.is_active))),
            ]
            .map(|(name, value)| (name.to_owned(), value)),
        );
        if let Some(article) = article {
            values.insert("id".into(), json!(article.id));
        } else {
            values.insert("title".into(), json!(""));
        }

        if let Some(locale) = config.section::<WebsiteLocales>().secondary() {
            let text = match article {
                Some(article) => article.translation_in(locale).await?,
                None => None,
            };
            values.insert(
                "secondary".into(),
                Value::Object(ArticleTranslation::form_text_values(text.as_ref())),
            );
        }
        Ok(Value::Object(values))
    }
}
