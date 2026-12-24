use std::borrow::Cow;

use laravel::head;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use percent_encoding::percent_decode_str;

use crate::config::website_locales::WebsiteLocales;
use crate::http::middleware::language_links;
use crate::http::page_meta::article_page_meta;
use crate::models::{Article, ArticleTranslation, HOME_SLUG, drop_blank, is_reserved_slug};

/// An Article's page on the website, the content of eraCms PHP `ArticleViewModel::show` with the `website.normal`
/// template, not yet its theme.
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

    head::merge(article_page_meta(&text.title));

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
            if let Some(r#abstract) = drop_blank(text.r#abstract.as_deref()) {
                "article.abstract" => r#abstract,
            }
            if let Some(description) = drop_blank(text.description.as_deref()) {
                "article.description" => description,
            }
        },
    ))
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
