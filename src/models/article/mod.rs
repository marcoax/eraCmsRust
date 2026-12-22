use std::collections::HashMap;

use laravel::db::{self, Builder, Condition, Driver};
use laravel::errors::Status;
use laravel::model::{BelongsTo, Changes, Draft, HasMany, HasOne, Hooks, create, model, update};
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rule, Validate};

use super::media::delete_unless_kept;
use super::translated_text::translated_fields;
use crate::admin_fields::resolve_optional;
use crate::admin_form::{AdminSection, TreeNode};
use crate::config::admin_path::{AdminPath, RESERVED_PREFIXES};
use crate::config::website_locales::WebsiteLocales;
use crate::models::{Domain, DomainBuilder, StatusBuilder};

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;
pub(crate) mod placeholder_content;

pub use factory::ArticleFactory;
pub use input::ArticleInput;

pub const HOME_SLUG: &str = "home";
/// The Domain whose values an Article picks its template from.
const TEMPLATE_DOMAIN: &str = "template";

#[model(hooks)]
pub struct Article {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub template_id: Option<u64>,
    pub color: Option<String>,
    pub link: Option<String>,
    pub video: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    #[default]
    pub top_menu: bool,
    #[default]
    pub footer_menu: bool,
    #[default]
    pub ignore_slug_translation: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ArticleTranslation>,
    #[has_one(filter = ArticleTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ArticleTranslation>,
    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Article>>,
    #[belongs_to(foreign_key = "template_id")]
    pub template: BelongsTo<Option<Domain>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Article>,
}

translated_fields! {
    record: Article,
    translation: ArticleTranslation(article_id, article),
    text_input: ArticleTextInput,
    input: ArticleInput,
    text_fields: {
        #[validate(max_length(255))]
        menu_title,
        #[validate(max_length(255))]
        subtitle,
        r#abstract,
        description,
    },
    slug_and_seo: slug(Some(is_reserved_slug)),
    rich_text: [r#abstract, description],
}

impl Article {
    pub fn with_translation() -> Builder<Article> {
        Article::query().with(Article::translation)
    }

    pub fn published() -> Builder<Article> {
        Article::with_translation().active()
    }

    /// The Home text in this Website Locale, without content fallback.
    pub fn home(locale: &str) -> Builder<ArticleTranslation> {
        Article::page(locale, HOME_SLUG)
    }

    /// The text with this slug in this Website Locale of a Published Article, without content fallback.
    pub fn page(locale: &str, slug: &str) -> Builder<ArticleTranslation> {
        Article::published_texts(locale).filter(ArticleTranslation::slug.eq(slug))
    }

    /// The texts in this Website Locale of the Published Articles: an Article without one does not exist in that locale.
    pub fn published_texts(locale: &str) -> Builder<ArticleTranslation> {
        ArticleTranslation::query()
            .filter(ArticleTranslation::locale.eq(locale))
            .has_where(ArticleTranslation::article, Article::is_active.eq(true))
    }

    /// Siblings in reading order: by `sort`, then by `id`. `None` reads the root Articles, those without a parent.
    pub fn children_of(parent_id: Option<u64>) -> Builder<Article> {
        Article::with_translation()
            .filter(sits_under(parent_id))
            .order_by(Article::sort)
            .order_by(Article::id)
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

    /// Creates an Article with its text: the only way to create one outside factories.
    ///
    /// Generates the slug from the title when none is given and puts the Article after the last of its siblings.
    pub async fn compose(mut input: ArticleInput) -> laravel::Result<Article> {
        input.validate_own_fields().await?;
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            super::media::validate_attachments::<Self>(input.image_media_id, input.doc_media_id, None, None).await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;
            let template_id = resolve_optional(input.template_id, None);
            reject_unavailable_template(template_id).await?;

            let sort = match input.sort {
                Some(sort) => sort,
                None => sort_after_children_of(input.parent_id).await?,
            };
            let spec = Self::field_spec();
            let article = create!(Article {
                parent_id: input.parent_id,
                template_id,
                color: resolve_optional(input.color, None),
                link: resolve_optional(input.link, None),
                video: resolve_optional(input.video, None),
                image_media_id: input.image_media_id,
                doc_media_id: input.doc_media_id,
                sort: sort,
                is_active: input.is_active,
                top_menu: input.top_menu.unwrap_or_else(|| spec.checkbox_default("top_menu")),
                footer_menu: input
                    .footer_menu
                    .unwrap_or_else(|| spec.checkbox_default("footer_menu")),
                ignore_slug_translation: input
                    .ignore_slug_translation
                    .unwrap_or_else(|| spec.checkbox_default("ignore_slug_translation")),
            })
            .await?;

            article.save_texts(&texts).await?;

            Ok(article)
        })
        .await
    }

    /// Updates an Article and its text together: the only way to save changes to its text.
    ///
    /// Rejects a parent that is the Article itself or one of its descendants.
    /// The slug never follows a changed title: only a blank one is generated again, from the current title.
    pub async fn revise(&mut self, mut input: ArticleInput) -> laravel::Result<()> {
        input.validate_own_fields().await?;
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let id = self.id;

        let article = db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            super::media::validate_attachments::<Self>(input.image_media_id, input.doc_media_id, Some(id), None)
                .await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;

            if ancestors_from(input.parent_id).await?.contains(&id) {
                return Err(rejected_parent(
                    "An Article cannot sit under itself or one of its descendants.",
                ));
            }

            let mut article = Article::find_or_fail(id).await?;
            let template_id = resolve_optional(input.template_id, article.template_id);
            if template_id != article.template_id {
                reject_unavailable_template(template_id).await?;
            }
            let sort = input.sort.unwrap_or(article.sort);
            let stored_image = article.image_media_id;
            let stored_doc = article.doc_media_id;

            update!(article {
                parent_id: input.parent_id,
                template_id,
                color: resolve_optional(input.color, article.color.clone()),
                link: resolve_optional(input.link, article.link.clone()),
                video: resolve_optional(input.video, article.video.clone()),
                image_media_id: input.image_media_id,
                doc_media_id: input.doc_media_id,
                sort: sort,
                is_active: input.is_active,
                top_menu: input.top_menu.unwrap_or(article.top_menu),
                footer_menu: input.footer_menu.unwrap_or(article.footer_menu),
                ignore_slug_translation: input.ignore_slug_translation.unwrap_or(article.ignore_slug_translation),
            })
            .await?;
            delete_unless_kept(stored_image, input.image_media_id).await?;
            delete_unless_kept(stored_doc, input.doc_media_id).await?;

            article.save_texts(&texts).await?;

            Article::with_translation().find_or_fail(id).await
        })
        .await?;

        *self = article;
        Ok(())
    }
}

#[derive(Debug, thiserror::Error, Status)]
#[error("An Article with children cannot be deleted.")]
#[status(409)]
pub struct ArticleHasChildren;

impl Hooks for Article {
    async fn deleting(&self) -> laravel::Result<()> {
        let has_children = Article::query().filter(sits_under(Some(self.id))).exists().await?;

        if has_children {
            return Err(ArticleHasChildren.into());
        }

        Ok(())
    }
}

pub(super) async fn lock_article_writes() -> laravel::Result<()> {
    // Take the write lock before reading ancestors, sibling order, or available slugs...
    if db::default_connection()?.driver() == Driver::Postgres {
        db::query!("LOCK TABLE articles IN SHARE ROW EXCLUSIVE MODE")
            .statement()
            .await?;
    } else {
        // SQLite enters a write transaction even when the update matches no rows...
        db::query!("UPDATE articles SET sort = sort WHERE 1 = 0")
            .update()
            .await?;
    }

    Ok(())
}

fn sits_under(parent_id: Option<u64>) -> Condition {
    match parent_id {
        Some(parent_id) => Article::parent_id.eq(parent_id),
        None => Article::parent_id.is_null(),
    }
}

async fn sort_after_children_of(parent_id: Option<u64>) -> laravel::Result<i32> {
    let last: Option<i32> = Article::query()
        .filter(sits_under(parent_id))
        .max(Article::sort)
        .await?;

    let Some(last) = last else {
        return Ok(0);
    };

    last.checked_add(1).ok_or_else(|| {
        InvalidInput::new()
            .with("sort", "No automatic sort value is available for these siblings.")
            .into()
    })
}

async fn reject_missing_parent(parent_id: Option<u64>) -> laravel::Result<()> {
    let Some(parent_id) = parent_id else {
        return Ok(());
    };

    if Article::find(parent_id).await?.is_none() {
        return Err(rejected_parent("The parent Article does not exist."));
    }

    Ok(())
}

/// The Published Domain Values an Article may take as its template.
fn templates() -> Builder<Domain> {
    Domain::query().by_domain(TEMPLATE_DOMAIN)
}

async fn reject_unavailable_template(template_id: Option<u64>) -> laravel::Result<()> {
    let Some(template_id) = template_id else {
        return Ok(());
    };

    if !templates().filter(Domain::id.eq(template_id)).exists().await? {
        return Err(InvalidInput::new().with("template_id", "form.invalidTemplate").into());
    }

    Ok(())
}

async fn ancestors_from(parent_id: Option<u64>) -> laravel::Result<Vec<u64>> {
    let mut ancestors = Vec::new();
    let mut next = parent_id;

    // A cycle already in the data must end the walk, not loop forever.
    while let Some(id) = next.filter(|id| !ancestors.contains(id)) {
        ancestors.push(id);
        next = Article::find(id).await?.and_then(|ancestor| ancestor.parent_id);
    }

    Ok(ancestors)
}

fn rejected_parent(message: &str) -> laravel::Error {
    InvalidInput::new().with("parent_id", message).into()
}

/// With a single Website Locale, pages sit at `/{slug}` beside the application's own first path segments, which win.
pub(crate) fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_PREFIXES.contains(&slug) || laravel::config().section::<AdminPath>().prefix.as_str() == slug
}

impl ArticleTranslation {
    /// The address of this text's page on the website, Home sitting at the root of its Website Locale.
    ///
    /// `None` without a slug, and with a single Website Locale for a reserved slug saved before such slugs were
    /// refused: that address belongs to another part of the website. The page itself shows only once Published.
    pub fn page_path(&self) -> Option<String> {
        let slug = self.slug.as_deref()?;
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        if !locales.is_multilingual() && is_reserved_slug(slug) {
            return None;
        }
        let path = if slug == HOME_SLUG { "" } else { slug };

        Some(locales.address(&self.locale, path))
    }
}
