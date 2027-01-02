use laravel::head;
use laravel::inertia::props;
use laravel::prelude::*;

use crate::admin_form::AdminSection;
use crate::config::media::MEDIUM;
use crate::config::website_locales::WebsiteLocales;
use crate::http::page_meta::content_page_meta;
use crate::http::website_media::{Gallery, SideMedia};
use crate::http::website_page::{Destinations, WebsitePage};
use crate::models::{Article, ArticleTranslation, HOME_SLUG, Media, drop_blank, path_from_chain};

/// An Article's page on the website.
///
/// Home has its own address, the root of the Website Locale. Every other Article is resolved from the root, one path
/// segment and translation lookup at a time, in the locale of the request. With several Website Locales the fallback
/// only answers paths under one of them.
pub(crate) async fn show(request: Request) -> laravel::Result<WebsitePage> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, path) = locales.for_path(request.path());
    if locales.is_multilingual() {
        let first = request
            .path()
            .strip_prefix('/')
            .and_then(|path| path.split('/').next())
            .unwrap_or_default();
        laravel::abort_if(!locales.locales.iter().any(|code| code == first), 404)?;
    }
    let Some(chain) = ArticleTranslation::resolve_path(locale, path).await? else {
        return Err(laravel::abort(404));
    };
    let Some(text) = chain.last().cloned() else {
        return Err(laravel::abort(404));
    };
    let ids: Vec<u64> = chain.iter().map(|text| text.article_id).collect();
    let articles = Article::query().filter(Article::id.is_in(ids.as_slice())).get().await?;
    let Some(article) = articles.iter().find(|article| article.id == text.article_id).cloned() else {
        return Err(laravel::abort(404));
    };
    let parent = parent_crumb(&chain, &articles, locale);
    let gallery = Gallery::of(Article::SECTION, text.article_id, locale).await?;
    let side = side_media(&article, &gallery).await?;
    let grid = gallery.grid().await?;
    let documents = gallery.documents().await?;
    let document = match article.doc_media_id {
        Some(id) => match Media::find(id).await? {
            Some(media) => Some(media.url().await?),
            None => None,
        },
        None => None,
    };
    let paths = article.localized_paths().await?;
    let url = paths
        .get(locale)
        .cloned()
        .flatten()
        .map(|path| format!("{}{path}", request.origin()));
    let destinations = |code: &str| paths.get(code).cloned().flatten();

    head::merge(content_page_meta((&text).into(), None));

    Ok(WebsitePage::render(
        &request,
        Destinations::Record(&destinations),
        &[],
        "Article",
        props! {
            if let Some((title, url)) = parent {
                "parent.title" => title,
                "parent.url" => url,
            }
            "currentArticle.id" => text.article_id,
            if let Some(parent_id) = article.parent_id {
                "currentArticle.parentId" => parent_id,
            }
            "article.title" => &text.title,
            if let Some(menu_title) = drop_blank(text.menu_title.as_deref()) {
                "article.menuTitle" => menu_title,
            }
            if let Some(subtitle) = drop_blank(text.subtitle.as_deref()) {
                "article.subtitle" => subtitle,
            }
            if let Some(description) = drop_blank(text.description.as_deref()) {
                "article.description" => description,
            }
            if let Some(url) = url {
                "article.url" => url,
            }
            if let Some(video) = side.video {
                "article.video" => video,
            }
            if !side.carousel.is_empty() {
                "article.carousel" => side.carousel,
            }
            if let Some(image) = side.image {
                "article.image" => image,
            }
            if let Some(document) = document {
                "article.document" => document,
            }
            if !documents.is_empty() {
                "article.documents" => documents,
            }
            if !grid.is_empty() {
                "article.gallery" => grid,
            }
        },
    ))
}

/// The video when there is one, otherwise the image gallery, otherwise the Article's image.
async fn side_media(article: &Article, gallery: &Gallery) -> laravel::Result<SideMedia> {
    let mut side = SideMedia::default();
    if let Some(video) = drop_blank(article.video.as_deref()) {
        side.video = Some(video.to_owned());
        return Ok(side);
    }
    side.carousel = gallery.slides().await?;
    if side.carousel.is_empty()
        && let Some(id) = article.image_media_id
        && let Some(media) = Media::find(id).await?
    {
        side.image = media.variant_url(MEDIUM).await;
    }

    Ok(side)
}

/// The parent's title and address for the breadcrumb, when the parent is Published and has a page in this Website
/// Locale. Home already opens the breadcrumb, so it is not repeated as a parent.
fn parent_crumb(chain: &[ArticleTranslation], articles: &[Article], locale: &str) -> Option<(String, String)> {
    if chain.len() < 2 {
        return None;
    }
    let parent = &chain[chain.len() - 2];
    let parent_article = articles.iter().find(|article| article.id == parent.article_id)?;
    if !parent_article.is_active {
        return None;
    }
    if parent_article.parent_id.is_none() && parent.slug.as_deref() == Some(HOME_SLUG) {
        return None;
    }
    let refs: Vec<&ArticleTranslation> = chain[..chain.len() - 1].iter().collect();
    let url = path_from_chain(&refs, locale)?;

    Some((parent.title.clone(), url))
}
