use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::translated_text::translated_fields;
use crate::config::website_locales::WebsiteLocales;
use crate::models::Domain;

mod builder;
mod factory;
mod fields;
mod form;
mod home;
mod hooks;
mod input;
mod list;
pub(crate) mod placeholder_content;
mod presenter;
mod protection;
mod slug;
mod tree;

pub use builder::{ArticleBuilder, ArticleTranslationBuilder};
pub use factory::ArticleFactory;
pub use home::ArticleHomeProtected;
pub use hooks::ArticleHasChildren;
pub use input::ArticleInput;
pub(crate) use presenter::{path_from_chain, paths_for_locale};
pub(in crate::models) use protection::with_article_write_lock;
pub(crate) use slug::reserved_slug;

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

    #[has_one]
    pub localized_translation: HasOne<Option<ArticleTranslation>>,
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
    localized: localized_translation,
    text_input: ArticleTextInput,
    input: ArticleInput,
    text_fields: {
        #[validate(max_length(255), label = "menu title")]
        menu_title,
        #[validate(max_length(255), label = "subtitle")]
        subtitle,
        #[validate(label = "abstract")]
        r#abstract,
        #[validate(label = "description")]
        description,
    },
    slug_and_seo: slug(Some(reserved_slug), parent: parent_id),
    rich_text: [r#abstract, description],
}

impl super::Sluggable for ArticleTranslation {
    fn slug_column() -> laravel::model::Column<Self, Option<String>> {
        Self::slug
    }

    fn slug(&self) -> Option<&str> {
        self.slug.as_deref()
    }
}
