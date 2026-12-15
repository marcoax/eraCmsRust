//! The Article's admin form, after eraCms PHP `Article::getFieldSpec`: fields in the same order and rows.

use std::collections::HashMap;

use laravel::prelude::route;
use serde_json::{Value, json};

use super::{Article, ArticleHasChildren, ArticleInput, ArticleTranslation};
use crate::admin_form::{self, AdminForm, AdminSection, FieldKind, FormField, TreeNode};
use crate::config::website_locales::WebsiteLocales;
use crate::http::handlers::admin::lists;
use crate::models::UploadField;

const IMAGE_UPLOAD: UploadField = UploadField::image(Article::SECTION);
const DOC_UPLOAD: UploadField = UploadField::document(Article::SECTION);

impl AdminSection for Article {
    const SECTION: &'static str = "articles";
    const PAGE_TITLE: &'static str = "Pages";

    fn id(&self) -> u64 {
        self.id
    }

    fn list_url() -> laravel::Result<String> {
        route!(lists::index::<Article>)
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Article::with_translation().find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.translation.title
    }

    fn attached_media(&self) -> Vec<u64> {
        [self.image_media_id, self.doc_media_id].into_iter().flatten().collect()
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }

    fn refused_deletion(error: &laravel::Error) -> Option<&'static str> {
        error.is::<ArticleHasChildren>().then_some("list.hasChildren")
    }
}

impl AdminForm for Article {
    type Input = ArticleInput;

    /// The form of a new Article, or of the saved `article`.
    async fn form_fields(article: Option<&Article>) -> laravel::Result<Vec<FormField>> {
        let mut fields = vec![
            FormField::new("id", "field.id", FieldKind::ReadOnly).saved_record_only(),
            FormField::new(
                "parent_id",
                "field.parent",
                admin_form::parent_tree(Article::tree_nodes().await?, article.map(|article| article.id)),
            ),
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
            FormField::new("top_menu", "field.topMenu", FieldKind::Checkbox).width("col-span-12 md:col-span-2"),
            FormField::integer("sort", "field.sort", &super::SORT).start_row(),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox)
                .width("col-span-12 md:col-span-2 justify-end")
                .stop_row(),
        ];
        fields.extend(admin_form::seo_fields());
        Ok(fields)
    }

    /// What the form starts from: every field of `ArticleInput` but `template_id`, which the form never writes.
    ///
    /// Per-locale fields come from the translated text block: `translation` must be loaded.
    async fn form_values(article: Option<&Article>) -> laravel::Result<Value> {
        let mut values = Article::text_form_values(article).await?;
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
                ("top_menu", json!(article.is_none_or(|article| article.top_menu))),
                ("is_active", json!(article.is_some_and(|article| article.is_active))),
            ]
            .map(|(name, value)| (name.to_owned(), value)),
        );
        if let Some(article) = article {
            values.insert("id".into(), json!(article.id));
        }

        Ok(Value::Object(values))
    }

    /// The Article's page on the website in the Primary Locale, as eraCms PHP `ma_get_admin_preview_url` but at the
    /// address `page_path` gives (the Website Locale's root for Home, else the slug, after the locale with more than
    /// one Website Locale): PHP's permalink also carries the parent's slug. No preview where the Article has no address.
    fn page_url(&self) -> Option<String> {
        let path = self.translation.page_path()?;

        Some(format!("{}{path}", laravel::config().app.url))
    }

    /// The template is not part of the form yet: whatever template id is posted is ignored.
    async fn create_from_form(input: ArticleInput) -> laravel::Result<Self> {
        Article::compose(ArticleInput {
            template_id: None,
            ..input
        })
        .await
    }

    /// The template is not part of the form yet: the Article keeps its own whatever is posted.
    async fn update_from_form(mut self, input: ArticleInput) -> laravel::Result<()> {
        let template_id = self.template_id;

        self.revise(ArticleInput { template_id, ..input }).await
    }
}

impl Article {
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
    pub(in crate::models) async fn tree_nodes() -> laravel::Result<Vec<TreeNode>> {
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

        Ok(nodes)
    }
}
