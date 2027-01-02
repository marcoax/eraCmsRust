use std::collections::{HashMap, HashSet};

use percent_encoding::percent_decode_str;

use super::ArticleTranslationBuilder;
use super::slug::is_reserved_slug;
use super::{Article, ArticleTranslation, HOME_SLUG};
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::{hidden_by_application_route, is_segment};
use crate::models::{HasTree, SlugBuilder, Sluggable, Translation, TranslationQuery};

/// Whether an Article has a public address in a Website Locale, and that address when it has one.
#[derive(Clone, Debug)]
pub(crate) struct LocaleAddress {
    /// The Article has an Available Translation in the locale.
    pub translated: bool,
    pub path: Option<String>,
}

fn locales() -> WebsiteLocales {
    laravel::config().section::<WebsiteLocales>().clone()
}

fn usable_slug(text: &ArticleTranslation) -> Option<&str> {
    let slug = text.public_slug()?;
    is_segment(slug).then_some(slug)
}

fn identified_slug(text: &ArticleTranslation) -> Option<&str> {
    let slug = text.slug.as_deref().filter(|slug| !slug.trim().is_empty())?;
    is_segment(slug).then_some(slug)
}

fn address_from_chain(chain: &[&ArticleTranslation], locale: &str, require_available: bool) -> Option<String> {
    let locales = locales();
    let slugs: Option<Vec<&str>> = chain
        .iter()
        .map(|text| {
            if require_available {
                usable_slug(text)
            } else {
                identified_slug(text)
            }
        })
        .collect();
    let slugs = slugs?;
    if slugs.is_empty() {
        return None;
    }
    if slugs[0] == HOME_SLUG {
        return (slugs.len() == 1).then(|| locales.address(locale, ""));
    }
    if !locales.is_multilingual() && is_reserved_slug(slugs[0]) {
        return None;
    }
    let relative = slugs.join("/");
    if hidden_by_application_route(locale, &relative) {
        return None;
    }

    Some(locales.address(locale, &relative))
}

/// The address of a chain of translations from the root to the Article, all in `locale`.
pub(crate) fn path_from_chain(chain: &[&ArticleTranslation], locale: &str) -> Option<String> {
    address_from_chain(chain, locale, true)
}

/// The ids of the Article and its ancestors, from the root to the Article; `None` for a cycle or a missing parent.
async fn lineage(id: u64) -> laravel::Result<Option<Vec<u64>>> {
    let links = Article::parent_links().await?;
    if !links.contains_key(&id) {
        return Ok(None);
    }
    let mut chain = vec![id];
    let mut seen: HashSet<u64> = HashSet::from([id]);
    let mut current = id;
    while let Some(parent) = links.get(&current).copied().flatten() {
        if !links.contains_key(&parent) || !seen.insert(parent) {
            return Ok(None);
        }
        chain.push(parent);
        current = parent;
    }
    chain.reverse();

    Ok(Some(chain))
}

async fn texts_of(ids: &[u64]) -> laravel::Result<Vec<ArticleTranslation>> {
    ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.is_in(ids))
        .get()
        .await
}

/// For each configured Website Locale, whether the Article has an Available Translation and its full address when it
/// has one.
pub(crate) async fn localized_addresses(article_id: u64) -> laravel::Result<HashMap<String, LocaleAddress>> {
    let locales = locales();
    let mut result: HashMap<String, LocaleAddress> = locales
        .locales
        .iter()
        .map(|locale| {
            (
                locale.clone(),
                LocaleAddress {
                    translated: false,
                    path: None,
                },
            )
        })
        .collect();
    let Some(ids) = lineage(article_id).await? else {
        return Ok(result);
    };
    let texts = texts_of(&ids).await?;
    let by: HashMap<(u64, &str), &ArticleTranslation> = texts
        .iter()
        .map(|text| ((text.article_id, text.locale.as_str()), text))
        .collect();
    for locale in &locales.locales {
        let translated = by
            .get(&(article_id, locale.as_str()))
            .is_some_and(|text| text.is_available());
        let chain: Option<Vec<&ArticleTranslation>> =
            ids.iter().map(|id| by.get(&(*id, locale.as_str())).copied()).collect();
        let path = chain.and_then(|chain| path_from_chain(&chain, locale));
        result.insert(locale.clone(), LocaleAddress { translated, path });
    }

    Ok(result)
}

impl Article {
    pub(crate) async fn localized_addresses(&self) -> laravel::Result<HashMap<String, LocaleAddress>> {
        localized_addresses(self.id).await
    }

    pub(crate) async fn localized_paths(&self) -> laravel::Result<HashMap<String, Option<String>>> {
        Ok(self
            .localized_addresses()
            .await?
            .into_iter()
            .map(|(locale, address)| (locale, address.path))
            .collect())
    }

    pub(crate) async fn primary_page_path(&self) -> laravel::Result<Option<String>> {
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();

        Ok(self.localized_paths().await?.get(&primary).cloned().flatten())
    }
}

impl ArticleTranslation {
    /// The full address of this translation, including its ancestors' slugs in its locale.
    pub async fn page_path(&self) -> laravel::Result<Option<String>> {
        Ok(localized_addresses(self.article_id)
            .await?
            .get(&self.locale)
            .and_then(|address| address.path.clone()))
    }

    /// The Article at `path` in `locale`, as its translations from the root to the Article, each found under the one
    /// before it: one lookup per segment. Only the requested Article must be Published.
    pub async fn resolve_path(locale: &str, path: &str) -> laravel::Result<Option<Vec<ArticleTranslation>>> {
        resolve_path_in(locale, path, true).await
    }

    /// The text in `locale` of the Published Article whose full Primary Locale path is `path`, without content
    /// fallback.
    pub async fn resolve_primary_path(locale: &str, path: &str) -> laravel::Result<Option<ArticleTranslation>> {
        let config = laravel::config();
        let primary = config.section::<WebsiteLocales>().primary.clone();
        let Some(chain) = resolve_path_in(&primary, path, false).await? else {
            return Ok(None);
        };
        let refs: Vec<&ArticleTranslation> = chain.iter().collect();
        if address_from_chain(&refs, &primary, false).is_none() {
            return Ok(None);
        }
        let Some(last) = chain.last() else {
            return Ok(None);
        };

        ArticleTranslation::query()
            .for_locale(locale)
            .published()
            .filter(ArticleTranslation::article_id.eq(last.article_id))
            .first()
            .await
    }
}

async fn resolve_path_in(
    locale: &str,
    path: &str,
    published: bool,
) -> laravel::Result<Option<Vec<ArticleTranslation>>> {
    let Some(segments) = path_segments(path) else {
        return Ok(None);
    };
    let multilingual = laravel::config().section::<WebsiteLocales>().is_multilingual();
    if !multilingual && is_reserved_slug(&segments[0]) {
        return Ok(None);
    }
    let mut parent: Option<u64> = None;
    let mut chain = Vec::with_capacity(segments.len());
    let last = segments.len() - 1;
    for (index, segment) in segments.iter().enumerate() {
        let under_parent = match parent {
            Some(id) => ArticleTranslation::parent_id.eq(id),
            None => ArticleTranslation::parent_id.is_null(),
        };
        let mut query = ArticleTranslation::query()
            .for_locale(locale)
            .by_slug(segment)
            .filter(under_parent);
        if index == last && published {
            query = query.has_where(ArticleTranslation::article, Article::is_active.eq(true));
        }
        let Some(text) = query.first().await? else {
            return Ok(None);
        };
        let usable = if published {
            usable_slug(&text).is_some()
        } else {
            identified_slug(&text).is_some()
        };
        if !usable {
            return Ok(None);
        }
        if parent.is_none() && text.slug.as_deref() == Some(HOME_SLUG) {
            return Ok(None);
        }
        parent = Some(text.article_id);
        chain.push(text);
    }
    let refs: Vec<&ArticleTranslation> = chain.iter().collect();
    if address_from_chain(&refs, locale, published).is_none() {
        return Ok(None);
    }

    Ok(Some(chain))
}

fn path_segments(path: &str) -> Option<Vec<String>> {
    if path.contains('\0') {
        return None;
    }
    let path = path.strip_prefix('/').unwrap_or(path);
    let path = if path.len() > 1 {
        path.strip_suffix('/').unwrap_or(path)
    } else {
        path
    };
    if path.is_empty() {
        return None;
    }
    let mut segments = Vec::new();
    for raw in path.split('/') {
        if raw.is_empty() {
            return None;
        }
        let decoded = percent_decode_str(raw).decode_utf8().ok()?;
        if decoded.is_empty() || decoded.contains('/') || decoded.contains('\0') {
            return None;
        }
        segments.push(decoded.into_owned());
    }

    Some(segments)
}

/// The full address of each of `articles` in `locale`, read from the translations each carries. `articles` holds every
/// ancestor of the ones that get an address.
pub(crate) fn paths_for_locale(articles: &[Article], locale: &str) -> HashMap<u64, Option<String>> {
    let by_id: HashMap<u64, &Article> = articles.iter().map(|article| (article.id, article)).collect();

    articles
        .iter()
        .map(|article| {
            let path = loaded_chain(article, &by_id).and_then(|chain| path_from_chain(&chain, locale));
            (article.id, path)
        })
        .collect()
}

/// The translations from the root to `article`; `None` for a cycle, a missing ancestor or a missing translation.
fn loaded_chain<'a>(article: &'a Article, by_id: &HashMap<u64, &'a Article>) -> Option<Vec<&'a ArticleTranslation>> {
    let mut chain = Vec::new();
    let mut next = Some(article);
    while let Some(article) = next {
        if chain.len() == by_id.len() {
            return None;
        }
        chain.push(article.localized_translation.as_ref()?);
        next = match article.parent_id {
            Some(parent_id) => Some(*by_id.get(&parent_id)?),
            None => None,
        };
    }
    chain.reverse();

    Some(chain)
}
