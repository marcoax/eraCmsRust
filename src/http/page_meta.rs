//! The head metadata of the website pages, as eraCms PHP `app/eraCms/SeoTools/PageMeta.php`.

use laravel::head::{Head, OgImage, TwitterCard};

const DEFAULT_SOCIAL_IMAGE: &str = "/website/images/logo-share.jpg";

/// The title and social image of a page that shows an Article, Home included, or News.
pub(crate) fn article_page_meta(title: &str) -> Head {
    Head::new()
        .title(title)
        .og_image(OgImage::new(DEFAULT_SOCIAL_IMAGE).size(1200, 630))
        .twitter_card(TwitterCard::SummaryLargeImage)
}
