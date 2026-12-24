use std::borrow::Cow;

use laravel::head;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use percent_encoding::percent_decode_str;

use crate::admin_form::AdminSection;
use crate::config::media::MEDIUM;
use crate::config::website_locales::WebsiteLocales;
use crate::http::middleware::language_links;
use crate::http::page_meta::content_page_meta;
use crate::http::website_media::{Gallery, SideMedia};
use crate::models::{Article, ArticleTranslation, HOME_SLUG, Media, drop_blank, is_reserved_slug};

/// An Article's page on the website, as eraCms PHP `ArticleViewModel::show` with the `website.normal` template.
///
/// Home has its own address, the root of the Website Locale, so its slug is not a page of its own.
/// With a single Website Locale this is the web fallback, which has no `{slug}` parameter, so the slug is the whole
/// path, percent-decoded as route parameters are. A reserved slug belongs to another route there, even encoded.
/// A decoded NUL is no slug: PostgreSQL refuses it in text, so it never reaches the lookup.
pub async fn show(request: Request) -> laravel::Result<Page> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, path) = locales.for_path(request.path());
    let slug = match request.route("slug") {
        Some(slug) => Cow::Borrowed(slug),
        None => fallback_slug(path)?,
    };
    laravel::abort_if(slug == HOME_SLUG || slug.contains('\0'), 404)?;
    let text = Article::page(locale, &slug)
        .with(ArticleTranslation::article)
        .first()
        .await?
        .or_abort(404)?;
    let parent = parent_crumb(text.article.parent_id, locale).await?;
    let website_locales = if locales.is_multilingual() {
        let texts = text.article.translations().get().await?;
        let pages = locales.locales.iter().filter_map(|code| {
            let page = texts.iter().find(|text| &text.locale == code)?.page_path()?;
            Some((code.as_str(), page))
        });
        Some(language_links(&request, locale, pages))
    } else {
        None
    };

    let article = &text.article;
    let gallery = Gallery::of(Article::SECTION, text.article_id, locale).await?;
    let side = side_media(article, &gallery).await?;
    let grid = gallery.grid().await?;
    let documents = gallery.documents().await?;
    let document = match article.doc_media_id {
        Some(id) => match Media::find(id).await? {
            Some(media) => Some(media.url().await?),
            None => None,
        },
        None => None,
    };
    let url = text.page_path().map(|path| format!("{}{path}", request.origin()));

    head::merge(content_page_meta(&request, (&text).into(), None));

    Ok(inertia::render(
        "Article",
        props! {
            if let Some(links) = website_locales {
                "websiteLocales" => inertia::always(links),
            }
            if let Some((title, url)) = parent {
                "parent.title" => title,
                "parent.url" => url,
            }
            "currentArticle.id" => text.article_id,
            if let Some(parent_id) = text.article.parent_id {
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

/// The parent's title and address for the breadcrumb, when the parent has a page in this Website Locale.
///
/// Home already opens the breadcrumb, so it is not repeated as a parent.
async fn parent_crumb(parent_id: Option<u64>, locale: &str) -> laravel::Result<Option<(String, String)>> {
    let Some(parent_id) = parent_id else {
        return Ok(None);
    };
    let Some(parent) = Article::published_texts(locale)
        .filter(ArticleTranslation::article_id.eq(parent_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    if parent.slug.as_deref() == Some(HOME_SLUG) {
        return Ok(None);
    }

    Ok(parent.page_path().map(|url| (parent.title, url)))
}

/// A path of exactly one segment, as the route parameter `{slug}` matches one, with no `/` once decoded either; a
/// path that is no UTF-8 is no page, as for route parameters.
fn fallback_slug(path: &str) -> laravel::Result<Cow<'_, str>> {
    let segment = path.strip_prefix('/').unwrap_or(path);
    let slug = percent_decode_str(segment).decode_utf8().ok().or_abort(404)?;
    laravel::abort_if(slug.contains('/') || is_reserved_slug(&slug), 404)?;

    Ok(slug)
}
