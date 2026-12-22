use serde_json::{Map, Value, json};

use super::{Article, ArticleInput, templates};
use crate::admin_form::{self, AdminForm, AdminSection, FieldKind, FormField, RelationOption};
use crate::models::{AdminUser, Domain};

impl AdminForm for Article {
    type Input = ArticleInput;

    async fn fields(article: Option<&Article>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let parents = admin_form::parent_tree(Article::tree_nodes().await?, article.map(|article| article.id));
        let templates = templates()
            .with(Domain::translation)
            .order_by(Domain::id)
            .get()
            .await?
            .into_iter()
            .map(|template| RelationOption {
                value: template.id,
                label: template.translation.title.clone(),
            })
            .collect();
        let upload =
            async |key, media_id: Option<u64>| admin_form::media_upload(Article::SECTION, key, &spec, media_id).await;
        let populated = [
            ("parent_id", parents),
            ("template_id", FieldKind::Select { options: templates }),
            (
                "image_media_id",
                upload("image_media_id", article.and_then(|article| article.image_media_id)).await?,
            ),
            (
                "doc_media_id",
                upload("doc_media_id", article.and_then(|article| article.doc_media_id)).await?,
            ),
        ];

        Ok(spec.form_fields_with(populated))
    }

    /// The per-locale fields come from the translated text block: `translation` must be loaded. A new Article starts
    /// with the checkbox defaults of the field spec.
    async fn extra_values(article: Option<&Article>) -> laravel::Result<Map<String, Value>> {
        let mut values = Article::text_form_values(article).await?;
        if article.is_none() {
            let spec = Self::field_spec();
            for key in ["top_menu", "footer_menu", "ignore_slug_translation"] {
                values.insert(key.into(), json!(spec.checkbox_default(key)));
            }
        }

        Ok(values)
    }

    /// The Article's page on the website in the Primary Locale, as eraCms PHP `ma_get_admin_preview_url` but at the
    /// address `page_path` gives (the Website Locale's root for Home, else the slug, after the locale with more than
    /// one Website Locale): PHP's permalink also carries the parent's slug. No preview where the Article has no address.
    fn page_url(&self) -> Option<String> {
        let path = self.translation.page_path()?;

        Some(format!("{}{path}", laravel::config().app.url))
    }

    async fn create_record(input: ArticleInput, _: &AdminUser) -> laravel::Result<Self> {
        Self::compose_validated(input).await
    }

    async fn update_record(mut self, input: ArticleInput, _: &AdminUser) -> laravel::Result<()> {
        self.revise_validated(input).await
    }
}
