//! The News pages of the website.

use laravel::head;
use laravel::inertia::props;
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::config::media::{CARD, LARGE, MEDIUM, SMALL};
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::NEWS_LIST;
use crate::http::page_meta::{content_page_meta, title_page_meta};
use crate::http::website_news::{self, TagLink};
use crate::http::website_page::{Destinations, WebsitePage};
use crate::models::{
    ArticleTranslation, ArticleTranslationBuilder, Media, News, NewsBuilder, NewsTranslation, SlugBuilder, Tag,
    TranslationBuilder, TranslationQuery, drop_blank,
};

/// The name of the list without an Article at its address.
const LIST_LABEL: &str = "News";
const PER_PAGE: u64 = 4;
const LATEST: u64 = 6;
/// The excerpt lengths of the News cards.
const FEATURED_EXCERPT: usize = 200;
const GRID_EXCERPT: usize = 120;

pub(crate) async fn index(request: Request) -> laravel::Result<WebsitePage> {
    list(request, None).await
}

/// The list, of the News with exactly this tag slug when one is given.
pub(super) async fn list(request: Request, tag: Option<String>) -> laravel::Result<WebsitePage> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, _) = locales.for_path(request.path());
    let list_url = website_news::list_url(locale);

    let mut query = News::query()
        .published(locale)?
        .newest_first()
        .with_locale(locale)
        .with(News::tags.with(Tag::translations));
    if let Some(tag) = &tag {
        // PostgreSQL refuses a NUL in text, and no slug has one.
        let slug = tag.replace('\0', " ");
        query = query.has_where(News::tags, Tag::slug.eq(slug));
    }
    let page: Paginator<News> = query.paginate(PER_PAGE).await?;
    if page.current_page() > page.last_page() {
        return Ok(WebsitePage::redirect(request.path()));
    }

    let first_page = page.current_page() == 1;
    // One page needs no links.
    let has_pages = page.last_page() > 1;
    let page = page.with_path(request.path());
    let links = if has_pages {
        Some(serde_json::to_value(&page)?["links"].clone())
    } else {
        None
    };
    let items = page.into_items();
    let mut cards = website_news::cards(&items, locale, |position| {
        if first_page && position == 0 {
            (MEDIUM, FEATURED_EXCERPT)
        } else {
            (CARD, GRID_EXCERPT)
        }
    })
    .await?
    .into_iter();
    let featured = first_page.then(|| cards.next()).flatten();
    let posts: Vec<_> = cards.collect();

    let filter_tags = Tag::with_visible_news(locale)?.with(Tag::translations).get().await?;
    let mut tags: Vec<TagLink> = filter_tags.iter().filter_map(|tag| TagLink::of(tag, locale)).collect();
    tags.sort_by_key(|tag| tag.title.to_lowercase());

    let article = list_article(locale).await?;
    let title = list_title(article.as_ref());
    head::merge(match &article {
        Some(text) => content_page_meta(text.into(), tag.as_deref()),
        None => title_page_meta(&match &tag {
            Some(tag) => format!("{title} - {tag}"),
            None => title.clone(),
        }),
    });

    // Keep the tag exactly as encoded in the request, including any encoded slash.
    let suffix = if tag.is_some() {
        request
            .path()
            .strip_prefix(&list_url)
            .or_abort(404)?
            .trim_end_matches('/')
    } else {
        ""
    };

    Ok(WebsitePage::render(
        &request,
        Destinations::Route(NEWS_LIST, suffix),
        &["page"],
        "News/Index",
        props! {
            if let Some(text) = &article {
                "currentArticle.id" => text.article_id,
                if let Some(parent_id) = text.article.parent_id {
                    "currentArticle.parentId" => parent_id,
                }
            }
            title => title,
            "listUrl" => list_url,
            if let Some(tag) = tag {
                tag => tag,
            }
            tags => tags,
            if let Some(featured) = featured {
                featured => featured,
            }
            posts => posts,
            if let Some(links) = links {
                pagination => links,
            }
        },
    ))
}

pub(crate) async fn show(request: Request) -> laravel::Result<WebsitePage> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, _) = locales.for_path(request.path());
    let slug = request.route("slug").or_abort(404)?;
    laravel::abort_if(slug.contains('\0'), 404)?;

    let news = News::query()
        .published(locale)?
        .has_where(
            News::translations,
            NewsTranslation::locale.eq(locale) & NewsTranslation::slug.eq(slug),
        )
        .with((News::translations, News::tags.with(Tag::translations)))
        .first()
        .await?
        .or_abort(404)?;
    let text = website_news::text_in(&news, locale).or_abort(404)?;
    let path = text.page_path().or_abort(404)?;

    let image = match media(news.image_media_id).await? {
        Some(media) => media.variant_url(LARGE).await,
        None => None,
    };
    let document = match media(news.doc_media_id).await? {
        Some(media) => Some(media.url().await?),
        None => None,
    };
    let latest = News::query()
        .published(locale)?
        .newest_first()
        .with_locale(locale)
        .with(News::tags.with(Tag::translations))
        .limit(LATEST)
        .get()
        .await?;
    let latest = website_news::cards(&latest, locale, |_| (SMALL, 0)).await?;
    let article = list_article(locale).await?;
    let title = list_title(article.as_ref());

    head::merge(content_page_meta(text.into(), None));

    Ok(WebsitePage::render(
        &request,
        Destinations::Record(&|code| website_news::text_in(&news, code)?.page_path()),
        &[],
        "News/Show",
        props! {
            if let Some(text) = &article {
                "currentArticle.id" => text.article_id,
                if let Some(parent_id) = text.article.parent_id {
                    "currentArticle.parentId" => parent_id,
                }
            }
            "listTitle" => title,
            "listUrl" => website_news::list_url(locale),
            "news.title" => &text.title,
            "news.url" => format!("{}{path}", request.origin()),
            "news.tags" => website_news::tag_links(&news, locale),
            if let Some(date) = website_news::date(news.published_at) {
                "news.date" => date,
            }
            if let Some(subtitle) = drop_blank(text.subtitle.as_deref()) {
                "news.subtitle" => subtitle,
            }
            if let Some(description) = drop_blank(text.description.as_deref()) {
                "news.description" => description,
            }
            if let Some(video) = drop_blank(news.video.as_deref()) {
                "news.video" => video,
            }
            if let Some(image) = image {
                "news.image" => image,
            }
            if let Some(document) = document {
                "news.document" => document,
            }
            latest => latest,
        },
    ))
}

/// The Published Article that names the list and is its entry in the menu; the list works without it.
async fn list_article(locale: &str) -> laravel::Result<Option<ArticleTranslation>> {
    let Some(slug) = NEWS_LIST.resolve(locale, &[]) else {
        return Ok(None);
    };
    ArticleTranslation::query()
        .for_locale(locale)
        .published()
        .by_slug(&slug)
        .with(ArticleTranslation::article)
        .first()
        .await
}

fn list_title(article: Option<&ArticleTranslation>) -> String {
    article.map_or_else(|| LIST_LABEL.to_owned(), |text| text.title.clone())
}

async fn media(id: Option<u64>) -> laravel::Result<Option<Media>> {
    match id {
        Some(id) => Ok(Media::find(id).await?),
        None => Ok(None),
    }
}
