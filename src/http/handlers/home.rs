use laravel::head::{self, Head, Robots};
use laravel::inertia::props;
use laravel::prelude::Request;

use crate::config::website_locales::WebsiteLocales;
use crate::http::page_meta::content_page_meta;
use crate::http::website_home;
use crate::http::website_page::{Destinations, WebsitePage};
use crate::models::{
    ArticleTranslation, ArticleTranslationBuilder, HOME_SLUG, SlugBuilder, TranslationQuery, drop_blank,
};

pub(crate) async fn show(request: Request) -> laravel::Result<WebsitePage> {
    let config = laravel::config();
    let (locale, _) = config.section::<WebsiteLocales>().for_path(request.path());
    let Some(text) = ArticleTranslation::query()
        .for_locale(locale)
        .published()
        .by_slug(HOME_SLUG)
        .filter(ArticleTranslation::parent_id.is_null())
        .first()
        .await?
    else {
        return Ok(coming_soon(&request));
    };

    let subtitle = drop_blank(text.subtitle.as_deref());
    let description = drop_blank(text.description.as_deref());

    let slider = website_home::slider(locale, text.article_id).await?;
    let metrics = website_home::metrics(locale).await?;
    let about = website_home::about(locale).await?;
    let news = website_home::latest_news(locale).await?;
    let banner = website_home::banner(locale).await?;

    head::merge(content_page_meta((&text).into(), None));

    Ok(WebsitePage::render(
        &request,
        Destinations::Unchanged,
        &[],
        "Home",
        props! {
            "currentArticle.id" => text.article_id,
            "article.title" => &text.title,
            if let Some(subtitle) = subtitle {
                "article.subtitle" => subtitle,
            }
            if let Some(description) = description {
                "article.description" => description,
            }
            if let Some(slider) = slider {
                slider => slider,
            }
            if !metrics.is_empty() {
                metrics => metrics,
            }
            if let Some(about) = about {
                about => about,
            }
            if !news.is_empty() {
                news => news,
            }
            if let Some(banner) = banner {
                banner => banner,
            }
        },
    ))
}

fn coming_soon(request: &Request) -> WebsitePage {
    head::merge(Head::new().exact_title("").robots([Robots::NoIndex]));

    WebsitePage::render(
        request,
        Destinations::Unchanged,
        &[],
        "ComingSoon",
        props! { year => laravel::now().year() },
    )
}
