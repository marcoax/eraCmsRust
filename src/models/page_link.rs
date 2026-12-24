//! The link of a site button as a model's input receives it: a full URL, used as is, or the id of the Article whose
//! address the button takes. Port of eraCms PHP `Rules\PageLink`.

use laravel::http::client::reqwest::Url;
use laravel::validation::{Field, RuleError, ValidationRule};

use super::Article;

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

/// Parsing alone would also take `https:example.com` and a URL with spaces.
pub(crate) fn is_full_url(link: &str) -> bool {
    link.contains("://")
        && !link.contains(|c: char| c.is_whitespace() || c.is_control() || c == '\\')
        && Url::parse(link).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}
