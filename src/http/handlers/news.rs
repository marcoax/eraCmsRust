//! The News pages of the website.

use laravel::head;
use laravel::inertia::{self, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::config::media::{CARD, LARGE, MEDIUM, SMALL};
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::{NEWS_LIST, NEWS_TAG};
use crate::http::middleware::language_links;
use crate::http::page_meta::{content_page_meta, title_page_meta};
use crate::http::website_news::{self, TagLink};
use crate::models::{Article, ArticleTranslation, Media, News, NewsTranslation, Tag, drop_blank};

/// The name of the list without an Article at its address.
const LIST_LABEL: &str = "News";
const PER_PAGE: u64 = 4;
const LATEST: u64 = 6;
/// The excerpt lengths of the News cards.
const FEATURED_EXCERPT: usize = 200;
const GRID_EXCERPT: usize = 120;

pub async fn index(request: Request) -> laravel::Result<Response> {
    list(request, None).await
}

/// The list, of the News with exactly this tag slug when one is given.
pub(super) async fn list(request: Request, tag: Option<String>) -> laravel::Result<Response> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, _) = locales.for_path(request.path());
    let list_url = website_news::list_url(locale);

    let mut query = News::visible(locale)?.with((News::translations, News::tags.with(Tag::translations)));
    if let Some(tag) = &tag {
        // PostgreSQL refuses a NUL in text, and no slug has one.
        let slug = tag.replace('\0', " ");
        query = query.has_where(News::tags, Tag::slug.eq(slug));
    }
    let page: Paginator<News> = query.paginate(PER_PAGE).await?;
    if page.current_page() > page.last_page() {
        let path = request.path().to_owned();
        return Ok(Redirect::to(path).into_response());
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
        Some(text) => content_page_meta(&request, text.into(), tag.as_deref()),
        None => title_page_meta(&match &tag {
            Some(tag) => format!("{title} - {tag}"),
            None => title.clone(),
        }),
    });

    let website_locales = locales.is_multilingual().then(|| {
        let query = request
            .uri()
            .query()
            .map_or_else(String::new, |query| format!("?{query}"));
        let pages = locales.locales.iter().filter_map(|code| {
            let path = match tag {
                Some(_) => {
                    // The tag stays as the address carries it, encoded.
                    let path = NEWS_TAG.resolve(code, &[("tag", "tag")])?;
                    let segment = request
                        .path()
                        .trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .unwrap_or_default();
                    format!("{}{segment}", path.strip_suffix("tag")?)
                }
                None => NEWS_LIST.resolve(code, &[])?,
            };
            Some((code.as_str(), format!("{}{query}", locales.address(code, &path))))
        });
        language_links(&request, locale, pages)
    });

    Ok(inertia::render(
        "News/Index",
        props! {
            if let Some(links) = website_locales {
                "websiteLocales" => inertia::always(links),
            }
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
    )
    .into_response())
}

pub async fn show(request: Request) -> laravel::Result<inertia::Page> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, _) = locales.for_path(request.path());
    let slug = request.route("slug").or_abort(404)?;
    laravel::abort_if(slug.contains('\0'), 404)?;

    let news = News::visible(locale)?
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

    let website_locales = if locales.is_multilingual() {
        let mut pages = Vec::new();
        for code in &locales.locales {
            let visible = News::visible(code)?.filter(News::id.eq(news.id)).exists().await?;
            if let Some(page) = website_news::text_in(&news, code).and_then(NewsTranslation::page_path)
                && visible
            {
                pages.push((code.as_str(), page));
            }
        }
        Some(language_links(&request, locale, pages))
    } else {
        None
    };

    let image = match media(news.image_media_id).await? {
        Some(media) => media.variant_url(LARGE).await,
        None => None,
    };
    let document = match media(news.doc_media_id).await? {
        Some(media) => Some(media.url().await?),
        None => None,
    };
    let latest = News::visible(locale)?
        .with((News::translations, News::tags.with(Tag::translations)))
        .limit(LATEST)
        .get()
        .await?;
    let latest = website_news::cards(&latest, locale, |_| (SMALL, 0)).await?;
    let article = list_article(locale).await?;
    let title = list_title(article.as_ref());

    head::merge(content_page_meta(&request, text.into(), None));

    Ok(inertia::render(
        "News/Show",
        props! {
            if let Some(links) = website_locales {
                "websiteLocales" => inertia::always(links),
            }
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
    Article::page(locale, &slug)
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
