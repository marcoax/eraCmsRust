//! What the website draws of News, after eraCms PHP `app/View/Components/Website/News/`.

use std::collections::HashMap;

use laravel::time::civil::Date;
use serde::Serialize;

use crate::config::media::ImagePreset;
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes;
use crate::models::{Media, News, NewsTranslation, Tag, TagTranslation, drop_blank};

/// The `date_format` of eraCms PHP.
const DATE_FORMAT: &str = "%d.%m.%Y";

#[derive(Serialize)]
pub(crate) struct NewsCard {
    href: String,
    title: String,
    date: Option<String>,
    tag: Option<String>,
    excerpt: String,
    image: Option<String>,
}

/// A tag as the website shows it in one Website Locale.
#[derive(Serialize)]
pub(crate) struct TagLink {
    pub title: String,
    pub slug: String,
    pub href: String,
}

impl TagLink {
    /// `None` without a title in this locale or a slug that makes an address. The tag needs its translations loaded.
    pub(crate) fn of(tag: &Tag, locale: &str) -> Option<Self> {
        let title = drop_blank(
            tag.translations
                .iter()
                .find(|text| text.locale == locale)
                .map(|text: &TagTranslation| text.title.as_str()),
        )?;
        let slug = tag.slug.as_deref()?;
        let path = website_routes::NEWS_TAG.resolve(locale, &[("tag", slug)])?;

        Some(Self {
            title: title.to_owned(),
            slug: slug.to_owned(),
            href: laravel::config().section::<WebsiteLocales>().address(locale, &path),
        })
    }
}

/// The address of the News list in this Website Locale.
pub(crate) fn list_url(locale: &str) -> String {
    let path = website_routes::NEWS_LIST.resolve(locale, &[]).unwrap_or_default();

    laravel::config().section::<WebsiteLocales>().address(locale, &path)
}

/// The News tags in reading order. They need their translations loaded.
pub(crate) fn tag_links(news: &News, locale: &str) -> Vec<TagLink> {
    let mut tags: Vec<_> = news.tags.iter().collect();
    tags.sort_by_key(|tag| tag.id);

    tags.into_iter().filter_map(|tag| TagLink::of(tag, locale)).collect()
}

/// The cards of these News, which need their translations and their tags' translations loaded. A News without an
/// address in this locale has no card. `style` gives the image
/// variant and the excerpt length of the card at each position.
pub(crate) async fn cards(
    news: &[News],
    locale: &str,
    style: impl Fn(usize) -> (ImagePreset, usize),
) -> laravel::Result<Vec<NewsCard>> {
    let ids: Vec<u64> = news.iter().filter_map(|news| news.image_media_id).collect();
    let images: HashMap<u64, Media> = Media::query()
        .filter(Media::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|media| (media.id, media))
        .collect();
    let mut cards = Vec::new();
    for (position, news) in news.iter().enumerate() {
        let Some(text) = text_in(news, locale) else { continue };
        let Some(href) = text.page_path() else { continue };
        let (preset, excerpt_length) = style(position);
        let image = match news.image_media_id.and_then(|id| images.get(&id)) {
            Some(media) => media.variant_url(preset).await,
            None => None,
        };
        cards.push(NewsCard {
            href,
            title: text.title.clone(),
            date: date(news.published_at),
            tag: tag_links(news, locale).into_iter().next().map(|tag| tag.title),
            excerpt: excerpt(text.description.as_deref().unwrap_or_default(), excerpt_length),
            image,
        });
    }

    Ok(cards)
}

pub(crate) fn text_in<'a>(news: &'a News, locale: &str) -> Option<&'a NewsTranslation> {
    news.translations.iter().find(|text| text.locale == locale)
}

pub(crate) fn date(date: Option<Date>) -> Option<String> {
    date.map(|date| date.strftime(DATE_FORMAT).to_string())
}

/// The first whole words of the text of this sanitized HTML, as eraCms PHP `StringHelper::truncate`.
fn excerpt(html: &str, length: usize) -> String {
    // Blocks written without a line break between them must not join their words.
    let spaced = ["</p>", "</li>", "</h2>", "</h3>", "</td>", "<br>"]
        .iter()
        .fold(html.to_owned(), |html, tag| html.replace(tag, &format!("{tag} ")));
    let escaped = ammonia::Builder::empty().clean(&spaced).to_string();
    // The serializer escapes only these in a text.
    let text = escaped
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");

    let mut excerpt = String::new();
    for word in text.split_whitespace() {
        let separator = usize::from(!excerpt.is_empty());
        if excerpt.chars().count() + separator + word.chars().count() > length {
            excerpt.push_str("...");
            break;
        }
        if separator == 1 {
            excerpt.push(' ');
        }
        excerpt.push_str(word);
    }

    excerpt
}

#[cfg(test)]
mod tests {
    use super::excerpt;

    #[test]
    fn an_excerpt_keeps_whole_words_of_the_text_alone() {
        assert_eq!(
            excerpt("<p>Fish &amp; <strong>chips</strong></p><p>today</p>", 40),
            "Fish & chips today"
        );
        assert_eq!(excerpt("<p>one two three</p>", 7), "one two...");
        assert_eq!(excerpt("", 7), "");
    }
}
