//! The entries of the main menu and of the footer columns.

use serde::Serialize;

use crate::languages::website_label;
use crate::models::{
    Article, ArticleBuilder, ArticleTranslation, HOME_SLUG, Setting, Translation, TranslationBuilder, Traversal,
    TreeNode, drop_blank, is_full_url, paths_for_locale, traverse,
};

/// A flat list: the menu puts each entry under its parent, the footer shows them all alike.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuEntry {
    id: u64,
    parent_id: Option<u64>,
    /// May hold a `<br>`, as every Article title.
    label: String,
    /// The tooltip of the link.
    title: String,
    /// `None` for a grouping label, which leads nowhere.
    href: Option<String>,
}

/// What the main menu does with an Article selected for it that it cannot link. An Article off the menu always takes
/// its branch with it, and where two rules apply, leaving the branch out wins.
#[derive(Debug, Clone, Copy, Default)]
pub struct MainMenuPolicy {
    /// Lifts the children of an inactive Article to its nearest ancestor in the menu, instead of leaving them out.
    pub promote_inactive: bool,
    pub untranslated: Untranslated,
}

/// For an Article without a title in the Website Locale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Untranslated {
    #[default]
    SkipBranch,
    PromoteChildren,
    /// A label with the Article's id and no link, its children under it.
    GroupingLabel,
}

/// The levels of the stored hierarchy that reach the main menu.
const MAIN_MENU_LEVELS: usize = 2;

pub(crate) async fn menu_type() -> laravel::Result<&'static str> {
    Ok(match Setting::filled("MENU_TYPE").await?.as_deref() {
        Some("slide") => "slide",
        Some("fullscreen") => "fullscreen",
        _ => "default",
    })
}

pub async fn main_menu(locale: &str) -> laravel::Result<Vec<MenuEntry>> {
    main_menu_with(locale, MainMenuPolicy::default()).await
}

/// Each entry before its children, siblings by `sort` then id. Corrupt branches are left out.
pub async fn main_menu_with(locale: &str, policy: MainMenuPolicy) -> laravel::Result<Vec<MenuEntry>> {
    let articles = Article::query().in_reading_order().with_locale(locale).get().await?;
    let paths = paths_for_locale(&articles, locale);
    let nodes: Vec<TreeNode<Article>> = articles
        .into_iter()
        .map(|article| TreeNode {
            id: article.id,
            parent_id: article.parent_id,
            data: article,
        })
        .collect();

    let placed = traverse(&nodes, Some(MAIN_MENU_LEVELS), |node| {
        decision(&node.data, policy, &paths)
    });

    Ok(placed
        .into_iter()
        .filter(|placed| !placed.corrupt)
        .filter_map(|placed| {
            let article = &placed.node.data;
            let path = paths.get(&article.id).cloned().flatten();
            match translated(article) {
                Some(text) => entry(article, text, placed.parent_id, path),
                None => Some(grouping_label(article.id, placed.parent_id, locale)),
            }
        })
        .collect())
}

fn translated(article: &Article) -> Option<&ArticleTranslation> {
    article
        .localized_translation
        .as_ref()
        .filter(|text| text.is_available())
}

fn decision(
    article: &Article,
    policy: MainMenuPolicy,
    paths: &std::collections::HashMap<u64, Option<String>>,
) -> Traversal {
    let inactive = (!article.is_active).then_some(if policy.promote_inactive {
        Traversal::PromoteChildren
    } else {
        Traversal::SkipBranch
    });
    let untranslated = match translated(article) {
        // A translated Article without an address has no entry to hang its children on.
        Some(text) => href(article, text, paths.get(&article.id).cloned().flatten())
            .is_none()
            .then_some(Traversal::SkipBranch),
        None => Some(match policy.untranslated {
            Untranslated::SkipBranch => Traversal::SkipBranch,
            Untranslated::PromoteChildren => Traversal::PromoteChildren,
            Untranslated::GroupingLabel => Traversal::Include,
        }),
    };
    let rules = [
        (!article.top_menu).then_some(Traversal::SkipBranch),
        inactive,
        untranslated,
    ];

    [Traversal::SkipBranch, Traversal::PromoteChildren]
        .into_iter()
        .find(|traversal| rules.contains(&Some(*traversal)))
        .unwrap_or(Traversal::Include)
}

/// The footer links are flat: an Article's ancestors play no part.
pub(crate) async fn support_links(locale: &str) -> laravel::Result<Vec<MenuEntry>> {
    let articles = Article::query().in_reading_order().with_locale(locale).get().await?;
    let paths = paths_for_locale(&articles, locale);

    Ok(articles
        .iter()
        .filter(|article| article.is_active && article.footer_menu)
        .filter_map(|article| {
            let text = translated(article)?;
            entry(
                article,
                text,
                article.parent_id,
                paths.get(&article.id).cloned().flatten(),
            )
        })
        .collect())
}

/// `None` for a text that has no address.
fn entry(
    article: &Article,
    text: &ArticleTranslation,
    parent_id: Option<u64>,
    path: Option<String>,
) -> Option<MenuEntry> {
    let href = href(article, text, path)?;
    let label = drop_blank(text.menu_title.clone()).unwrap_or_else(|| text.title.clone());

    Some(MenuEntry {
        id: article.id,
        parent_id,
        title: drop_blank(text.seo_title.clone()).unwrap_or_else(|| label.clone()),
        label,
        href: Some(href),
    })
}

fn grouping_label(id: u64, parent_id: Option<u64>, locale: &str) -> MenuEntry {
    let label = website_label(locale, "menu", "untitled")
        .unwrap_or_else(|| "#{{id}}".to_owned())
        .replace("{{id}}", &id.to_string());

    MenuEntry {
        id,
        parent_id,
        title: label.clone(),
        label,
        href: None,
    }
}

/// A full URL in the Article's `link` takes the place of its page, except for Home. An Article id there does not.
fn href(article: &Article, text: &ArticleTranslation, path: Option<String>) -> Option<String> {
    let link = article.link.as_deref().filter(|link| is_full_url(link));
    match link {
        Some(link) if !(article.parent_id.is_none() && text.slug.as_deref() == Some(HOME_SLUG)) => {
            Some(link.to_owned())
        }
        _ => path,
    }
}
