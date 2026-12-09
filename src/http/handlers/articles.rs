use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::website_locales::WebsiteLocales;
use crate::models::{Article, ArticleTranslation, HOME_SLUG, drop_blank};

/// An Article's page on the website, as eraCms PHP `ArticleViewModel::show` with the `website.normal` template.
///
/// Home has its own address, the root of the Website Locale, so its slug is not a page of its own.
pub async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Page> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, _) = locales.for_path(request.path());
    laravel::abort_if(slug == HOME_SLUG, 404)?;
    let text = Article::page(locale, &slug)
        .with(ArticleTranslation::article)
        .first()
        .await?
        .or_abort(404)?;
    let parent = parent_crumb(text.article.parent_id, locale).await?;

    head::merge(Head::new().title(&text.title));

    Ok(inertia::render(
        "Article",
        props! {
            "homeUrl" => locales.address(locale, ""),
            if let Some((title, url)) = parent {
                "parent.title" => title,
                "parent.url" => url,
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
