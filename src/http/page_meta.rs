//! The head metadata of the website pages, as eraCms PHP `app/eraCms/SeoTools/PageMeta.php`.

use laravel::head::{Head, OgImage, Robots, TwitterCard};
use laravel::prelude::Request;

use crate::http::plain_text::plain_text;
use crate::models::{ArticleTranslation, NewsTranslation, drop_blank};

const DEFAULT_SOCIAL_IMAGE: &str = "/website/images/logo-share.jpg";
const DESCRIPTION_LENGTH: usize = 160;

/// The text of an Article or News in one Website Locale that its page's metadata comes from.
pub(crate) struct PageMetaContent<'a> {
    title: &'a str,
    description: Option<&'a str>,
    seo_title: Option<&'a str>,
    seo_description: Option<&'a str>,
    seo_no_index: bool,
}

macro_rules! page_meta_content {
    ($($text:ty),+) => {$(
        impl<'a> From<&'a $text> for PageMetaContent<'a> {
            fn from(text: &'a $text) -> Self {
                Self {
                    title: &text.title,
                    description: text.description.as_deref(),
                    seo_title: text.seo_title.as_deref(),
                    seo_description: text.seo_description.as_deref(),
                    seo_no_index: text.seo_no_index,
                }
            }
        }
    )+};
}

page_meta_content!(ArticleTranslation, NewsTranslation);

/// The metadata of the page of this content: its SEO fields, or else its title and description.
pub(crate) fn content_page_meta(request: &Request, content: PageMetaContent, title_suffix: Option<&str>) -> Head {
    let mut title = plain_text(drop_blank(content.seo_title).unwrap_or(content.title));
    if let Some(suffix) = title_suffix {
        title = format!("{title} - {suffix}");
    }
    let description = drop_blank(content.seo_description)
        .or(content.description)
        .map(|description| limit(plain_text(description)))
        .filter(|description| !description.is_empty());

    let mut head = title_page_meta(&title);
    // Only the `page` query string changes the content of a page.
    head = if request
        .full_url()
        .split_once('?')
        .is_some_and(|(_, query)| has_page(query))
    {
        head.canonical_url(request.full_url())
    } else {
        head.canonical()
    };
    if let Some(description) = description {
        head = head.description(description);
    }
    if content.seo_no_index {
        head = head.robots([Robots::NoIndex]);
    }

    head
}

/// The title and social image of a page, for one that has no content to describe it.
pub(crate) fn title_page_meta(title: &str) -> Head {
    Head::new()
        .title(title)
        .og_image(OgImage::new(DEFAULT_SOCIAL_IMAGE).size(1200, 630))
        .twitter_card(TwitterCard::SummaryLargeImage)
}

fn has_page(query: &str) -> bool {
    query
        .split('&')
        .any(|pair| pair.split_once('=').map_or(pair, |(name, _)| name) == "page")
}

/// As Laravel's `Str::limit`, which eraCms PHP uses.
fn limit(text: String) -> String {
    match text.char_indices().nth(DESCRIPTION_LENGTH) {
        Some((end, _)) => format!("{}...", text[..end].trim_end()),
        None => text,
    }
}
