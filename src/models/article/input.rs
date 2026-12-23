use laravel::http::Request;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes, Validate, ValidatesRequest, ValidationError};
use serde::Serialize;
use serde_json::{Map, Value};

use super::{Article, ArticleTextInput};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;
use crate::models::media::claim_media;
use crate::models::page_link::PageLink;

/// What `Article::compose` and `Article::revise` take: the Article's own fields and its required Primary Locale text, plus optional Secondary Locale text.
///
/// An omitted `slug` is generated on create and kept on update. Sending a blank slug regenerates it from the title.
/// A `sort` left as `None` is filled in by `compose` and kept by `revise`.
/// `parent_id: None` moves an Article to the root.
/// `secondary: None` leaves any Secondary Locale text unchanged on `revise`, and a field the panel leaves out keeps its stored value.
/// A panel whose sent fields are all empty, its title among them, removes the translation on `revise`.
///
/// Validation reports Article, Primary Locale, and Secondary Locale field errors together.
/// `image_media_id: None` and `doc_media_id: None` detach the Article's image and document, whose files stay.
#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct ArticleInput {
    pub parent_id: Option<u64>,
    /// A Published Domain Value of the `template` Domain, or the one the Article already has.
    #[serde(serialize_with = "serialize_optional")]
    pub template_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub color: Sometimes<Option<String>>,
    #[validate(label = "external url")]
    #[serde(serialize_with = "serialize_optional")]
    pub link: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub video: Sometimes<Option<String>>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub sort: Option<i32>,
    pub top_menu: Option<bool>,
    pub footer_menu: Option<bool>,
    pub ignore_slug_translation: Option<bool>,
    pub is_active: bool,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub menu_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub subtitle: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub r#abstract: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`.
    #[serde(skip_serializing)]
    pub secondary: Option<ArticleTextInput>,
}

impl Default for ArticleInput {
    fn default() -> Self {
        Self {
            parent_id: None,
            template_id: Sometimes::Missing,
            color: Sometimes::Missing,
            link: Sometimes::Missing,
            video: Sometimes::Missing,
            image_media_id: None,
            doc_media_id: None,
            sort: None,
            top_menu: None,
            footer_menu: None,
            ignore_slug_translation: None,
            is_active: Article::field_spec().checkbox_default("is_active"),
            title: None,
            menu_title: Sometimes::Missing,
            subtitle: Sometimes::Missing,
            slug: Sometimes::Missing,
            r#abstract: Sometimes::Missing,
            description: Sometimes::Missing,
            seo_title: Sometimes::Missing,
            seo_description: Sometimes::Missing,
            seo_no_index: Sometimes::Missing,
            secondary: None,
        }
    }
}

impl ArticleInput {
    /// An input with only its title, for code that builds one outside a request.
    pub fn titled(title: &str) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::default()
        }
    }

    /// The field spec's rules, plus `PageLink`, which the spec cannot express.
    fn with_field_rules(rules: Rules, current_id: Option<u64>) -> Rules {
        Article::field_spec()
            .rules(rules, current_id)
            .field("link", [Rule::custom(PageLink)])
    }

    /// Claims the Attached Media for the Article `id`, or for a new one, in the transaction that saves it.
    pub(super) async fn claim_media(&self, id: Option<u64>) -> laravel::Result<()> {
        let claims = [
            ("image_media_id", self.image_media_id),
            ("doc_media_id", self.doc_media_id),
        ];
        claim_media::<Article>(id, &claims).await
    }

    /// The same rules for a write outside a request, the errors of both locales together.
    pub(super) async fn validate_own_fields(&self, current_id: Option<u64>) -> laravel::Result<()> {
        let mut values = serde_json::from_value::<Map<String, Value>>(serde_json::to_value(self)?)?;
        // An omitted field shows as `null`, which the rules would check as a value...
        values.retain(|_, value| !value.is_null());

        let mut errors = InvalidInput::new();
        for result in [
            Self::with_field_rules(Rules::new(), current_id).validate(&values).await,
            self.validate().await,
        ] {
            match result {
                Ok(()) => {}
                Err(ValidationError::Invalid(invalid)) => {
                    for (field, messages) in invalid.errors() {
                        for message in messages {
                            errors.add(field, message);
                        }
                    }
                }
                Err(failed) => return Err(failed.into()),
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

impl From<&Article> for ArticleInput {
    /// The Article's own fields: its text comes from the translated text block.
    fn from(article: &Article) -> Self {
        Self {
            parent_id: article.parent_id,
            template_id: Sometimes::Present(article.template_id),
            color: Sometimes::Present(article.color.clone()),
            link: Sometimes::Present(article.link.clone()),
            video: Sometimes::Present(article.video.clone()),
            image_media_id: article.image_media_id,
            doc_media_id: article.doc_media_id,
            sort: Some(article.sort),
            top_menu: Some(article.top_menu),
            footer_menu: Some(article.footer_menu),
            ignore_slug_translation: Some(article.ignore_slug_translation),
            is_active: article.is_active,
            ..Self::default()
        }
    }
}

/// Any Admin User may submit it: the admin routes taking it already require the admin login.
impl ValidatesRequest for ArticleInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("article").and_then(|id| id.parse().ok());
        Ok(Self::with_field_rules(rules, current_id))
    }
}
