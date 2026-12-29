//! The entries of the main menu and of the footer columns, as eraCms PHP `ArticleBuilder::menuItems()` and
//! `footerMenu()` with the `nav_*` attributes of `ArticlePresenter`.

use laravel::model::Column;
use serde::Serialize;

use crate::models::{Article, ArticleTranslation, HOME_SLUG, Setting, drop_blank, is_full_url};

/// A flat list: the menu puts each entry under its parent, the footer shows them all alike.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MenuEntry {
    id: u64,
    parent_id: Option<u64>,
    /// May hold a `<br>`, as every Article title.
    label: String,
    /// The tooltip of the link.
    title: String,
    href: String,
}

pub(crate) async fn menu_type() -> laravel::Result<&'static str> {
    Ok(match Setting::filled("MENU_TYPE").await?.as_deref() {
        Some("slide") => "slide",
        Some("fullscreen") => "fullscreen",
        _ => "default",
    })
}

pub(crate) async fn main_menu(locale: &str) -> laravel::Result<Vec<MenuEntry>> {
    entries(locale, Article::top_menu).await
}

pub(crate) async fn support_links(locale: &str) -> laravel::Result<Vec<MenuEntry>> {
    entries(locale, Article::footer_menu).await
}

async fn entries(locale: &str, flag: Column<Article, bool>) -> laravel::Result<Vec<MenuEntry>> {
    let mut texts = Article::published_texts(locale)
        .has_where(ArticleTranslation::article, flag.eq(true))
        .with(ArticleTranslation::article)
        .get()
        .await?;
    texts.sort_by_key(|text| (text.article.sort, text.article_id));

    Ok(texts.into_iter().filter_map(entry).collect())
}

/// `None` for a text that has no address.
fn entry(text: ArticleTranslation) -> Option<MenuEntry> {
    let href = href(&text)?;
    let parent_id = text.article.parent_id;
    let label = drop_blank(text.menu_title).unwrap_or(text.title);

    Some(MenuEntry {
        id: text.article_id,
        parent_id,
        title: drop_blank(text.seo_title).unwrap_or_else(|| label.clone()),
        label,
        href,
    })
}

/// A full URL in the Article's `link` takes the place of its page, except for Home. An Article id there does not, as
/// in PHP.
fn href(text: &ArticleTranslation) -> Option<String> {
    let link = text.article.link.as_deref().filter(|link| is_full_url(link));
    match link {
        Some(link) if text.slug.as_deref() != Some(HOME_SLUG) => Some(link.to_owned()),
        _ => text.page_path(),
    }
}
