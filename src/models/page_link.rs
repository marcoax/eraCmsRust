//! The link of a site button as a model's input receives it: a full URL, used as is, or the id of the Article whose
//! address the button takes.

use laravel::http::client::reqwest::Url;
use laravel::validation::{Field, RuleError, ValidationRule};

use super::{Article, ArticleTranslation, ArticleTranslationBuilder, TranslationQuery};

/// A full `http` or `https` URL, or the id of an existing Article.
pub struct PageLink;

impl ValidationRule for PageLink {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(link) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };
        let accepted = if link.bytes().all(|byte| byte.is_ascii_digit()) {
            match link.parse::<u64>() {
                Ok(id) => Article::query().filter(Article::id.eq(id)).exists().await?,
                Err(_) => false,
            }
        } else {
            is_full_url(link)
        };

        if accepted {
            Ok(())
        } else {
            Err(field.reject("form.invalidPageLink"))
        }
    }
}

impl PageLink {
    /// The address a stored link leads to in this Website Locale: a full URL as it is, an Article id as that Article's
    /// page. `None` for anything else, and for an Article that is not Published or has no text in this locale.
    pub(crate) async fn address(link: &str, locale: &str) -> laravel::Result<Option<String>> {
        if is_full_url(link) {
            return Ok(Some(link.to_owned()));
        }
        let Ok(id) = link.parse::<u64>() else {
            return Ok(None);
        };
        let text = ArticleTranslation::query()
            .for_locale(locale)
            .published()
            .filter(ArticleTranslation::article_id.eq(id))
            .first()
            .await?;

        match text {
            Some(text) => text.page_path().await,
            None => Ok(None),
        }
    }
}

/// Parsing alone would also take `https:example.com` and a URL with spaces.
pub(crate) fn is_full_url(link: &str) -> bool {
    link.contains("://")
        && !link.contains(|c: char| c.is_whitespace() || c.is_control() || c == '\\')
        && Url::parse(link).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}
