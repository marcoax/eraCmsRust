use laravel::db;
use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;
use serde_json::{Map, Value, json};

use super::{
    Article, ArticleInput, ArticleTextInput, lock_article_writes, reject_missing_parent, reject_parent_cycle,
    reject_unavailable_template, sort_after_children_of, templates,
};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::website_locales::WebsiteLocales;
use crate::models::translated_text::Texts;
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
        let mut populated = vec![
            ("parent_id", parents),
            ("template_id", FieldKind::Select { options: templates }),
        ];
        populated.extend(admin_form::media_uploads(article).await?);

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
        Article::save_form(None, input).await
    }

    async fn update_record(self, input: ArticleInput, _: &AdminUser) -> laravel::Result<()> {
        Article::save_form(Some(self.id), input).await.map(drop)
    }
}

#[derive(Fill)]
#[fills(Article)]
pub struct ArticleValues {
    parent_id: Option<u64>,
    template_id: Sometimes<Option<u64>>,
    color: Sometimes<Option<String>>,
    link: Sometimes<Option<String>>,
    video: Sometimes<Option<String>>,
    image_media_id: Option<u64>,
    doc_media_id: Option<u64>,
    is_active: bool,
    top_menu: Sometimes<bool>,
    footer_menu: Sometimes<bool>,
    ignore_slug_translation: Sometimes<bool>,
    /// `None` keeps the stored position, and puts a new Article after the last of its siblings.
    #[fill(skip)]
    sort: Option<i32>,
    #[fill(skip)]
    texts: Texts<ArticleTextInput>,
}

impl ArticleValues {
    /// A checkbox left out keeps its stored value, and takes the default of the field spec in a new Article.
    async fn new(is_new: bool, mut input: ArticleInput) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let spec = Article::field_spec();
        let checkbox = |key, submitted: Option<bool>| match submitted {
            Some(value) => Sometimes::Present(value),
            None if is_new => Sometimes::Present(spec.checkbox_default(key)),
            None => Sometimes::Missing,
        };

        Ok(Self {
            parent_id: input.parent_id,
            template_id: input.template_id,
            color: input.color,
            link: input.link,
            video: input.video,
            image_media_id: input.image_media_id,
            doc_media_id: input.doc_media_id,
            is_active: input.is_active,
            top_menu: checkbox("top_menu", input.top_menu),
            footer_menu: checkbox("footer_menu", input.footer_menu),
            ignore_slug_translation: checkbox("ignore_slug_translation", input.ignore_slug_translation),
            sort: input.sort,
            texts,
        })
    }
}

/// `insert` and `change` run under the Article write lock, so the parent, the template and the siblings they read stay
/// as they are until the save ends.
impl AdminFormProcessor for Article {
    type Prepared = ArticleValues;

    async fn prepare(record: Option<&Self>, input: ArticleInput, _: &AdminUser) -> laravel::Result<ArticleValues> {
        ArticleValues::new(record.is_none(), input).await
    }

    fn media_claims(values: &ArticleValues) -> Vec<(&'static str, Option<u64>)> {
        vec![
            ("image_media_id", values.image_media_id),
            ("doc_media_id", values.doc_media_id),
        ]
    }

    async fn insert(values: &ArticleValues) -> laravel::Result<Self> {
        reject_missing_parent(values.parent_id).await?;
        reject_unavailable_template(resolve_optional(values.template_id, None)).await?;
        let sort = match values.sort {
            Some(sort) => sort,
            None => sort_after_children_of(values.parent_id).await?,
        };
        create!(Article { sort: sort, ..values }).await
    }

    async fn change(&mut self, values: &ArticleValues) -> laravel::Result<()> {
        reject_missing_parent(values.parent_id).await?;
        reject_parent_cycle(self.id, values.parent_id).await?;
        // The template an Article already has stays, even if no longer Published.
        let template_id = resolve_optional(values.template_id, self.template_id);
        if template_id != self.template_id {
            reject_unavailable_template(template_id).await?;
        }
        update!(self {
            sort: values.sort.unwrap_or(self.sort),
            ..values
        })
        .await
    }

    async fn write_dependents(&self, values: &ArticleValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}

impl Article {
    /// Saves a new Article, or the one `id` names, retrying a transaction the database cancels. A saved one comes back
    /// with its Primary Locale text.
    pub(super) async fn save_form(id: Option<u64>, input: ArticleInput) -> laravel::Result<Article> {
        let values = ArticleValues::new(id.is_none(), input).await?;
        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            match id {
                Some(id) => {
                    Article::find_or_fail(id).await?.write_changes(&values).await?;
                    Article::with_translation().find_or_fail(id).await
                }
                None => Article::write_new(&values).await,
            }
        })
        .await
    }
}
