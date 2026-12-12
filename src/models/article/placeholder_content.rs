use std::collections::HashSet;
use std::path::Path;

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use super::{Article, ArticleInput, ArticleTextInput, ArticleTranslation, WebsiteLocales, db, lock_article_writes};
use crate::config::placeholder_content::PlaceholderContent;

const MARKER: &str = "Lorem ipsum";
// Article title and subtitle both allow 255 characters.
const SHORT_LIMIT: usize = 80;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TextSize {
    Small,
    Medium,
    Large,
}

impl TextSize {
    fn words(self) -> usize {
        match self {
            Self::Small => 25,
            Self::Medium => 80,
            Self::Large => 200,
        }
    }
}

#[derive(Deserialize)]
struct Pool {
    titles: Vec<String>,
    paragraphs: Vec<String>,
}

impl Pool {
    async fn load(config: &PlaceholderContent, locale: &str) -> laravel::Result<Self> {
        for language in [locale, &config.locale, &config.fallback_locale] {
            if !matches!(language, "en" | "it") {
                continue;
            }
            let path = Path::new(&config.directory).join(format!("{language}.json"));
            let Ok(bytes) = tokio::fs::read(path).await else {
                continue;
            };
            let Ok(mut pool) = serde_json::from_slice::<Self>(&bytes) else {
                continue;
            };
            pool.titles.retain(|text| !text.trim().is_empty());
            pool.paragraphs.retain(|text| !text.trim().is_empty());
            if !pool.titles.is_empty() && !pool.paragraphs.is_empty() {
                return Ok(pool);
            }
        }
        Err(InvalidInput::new().with("pool", "placeholderContent.noPool").into())
    }

    fn long_text(&self, size: TextSize, offset: usize) -> String {
        let words = self
            .paragraphs
            .iter()
            .cycle()
            .skip(offset % self.paragraphs.len())
            .flat_map(|paragraph| paragraph.split_whitespace());
        let text = MARKER
            .split_whitespace()
            .chain(words)
            .take(size.words())
            .collect::<Vec<_>>()
            .join(" ");
        format!("{}.", text.trim_end_matches([',', ';', ':', '.', '!', '?']))
    }

    async fn text(&self, locale: &str, size: TextSize) -> laravel::Result<ArticleTextInput> {
        let taken: HashSet<_> = ArticleTranslation::query()
            .filter(ArticleTranslation::locale.eq(locale))
            .filter(ArticleTranslation::title.contains(MARKER))
            .pluck(ArticleTranslation::title)
            .await?
            .into_iter()
            .collect();
        let mut index = 0;
        let title = loop {
            let round = index / self.titles.len();
            let suffix = if round == 0 {
                String::new()
            } else {
                format!(" {}", round + 1)
            };
            let title = short_text(&self.titles[index % self.titles.len()], &suffix);
            if !taken.contains(&title) {
                break title;
            }
            index += 1;
        };
        Ok(ArticleTextInput {
            title: Some(title),
            subtitle: Some(short_text(&self.titles[(index + 1) % self.titles.len()], "")),
            description: Some(self.long_text(size, index)),
            r#abstract: Some(self.long_text(TextSize::Small, index + 1)),
            ..Default::default()
        })
    }
}

fn short_text(title: &str, suffix: &str) -> String {
    let text = format!("{MARKER} {}", title.trim());
    let prefix: String = text.chars().take(SHORT_LIMIT - suffix.len()).collect();
    format!("{}{suffix}", prefix.trim_end())
}

impl Article {
    pub(crate) async fn compose_placeholder(size: TextSize) -> laravel::Result<Self> {
        let config = laravel::config();
        let pools = config.section::<PlaceholderContent>();
        let locales = config.section::<WebsiteLocales>();
        let primary = Pool::load(pools, &locales.primary).await?;
        let secondary = match locales.secondary() {
            Some(locale) => Some((locale, Pool::load(pools, locale).await?)),
            None => None,
        };

        // Reserve titles under the same write lock that compose uses for slugs.
        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            let text = primary.text(&locales.primary, size).await?;
            let secondary = match &secondary {
                Some((locale, pool)) => Some(pool.text(locale, size).await?),
                None => None,
            };
            Self::compose(ArticleInput {
                title: text.title.expect("generated text has a title"),
                subtitle: text.subtitle,
                description: text.description,
                r#abstract: text.r#abstract,
                secondary,
                is_active: false,
                ..Default::default()
            })
            .await
        })
        .await
    }
}
