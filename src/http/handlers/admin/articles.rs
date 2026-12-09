use laravel::db::Builder;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::admin_form;
use crate::config::website_locales::WebsiteLocales;
use crate::http::handlers::admin::{Notice, article_list_changes, article_selections};
use crate::models::{Article, ArticleHasChildren, ArticleInput, ArticleTranslation, HOME_SLUG};

/// The page sizes of the eraCms PHP list: any other asks for the default.
const PAGE_SIZES: [u64; 6] = [5, 25, 50, 100, 250, 500];
const DEFAULT_PAGE_SIZE: u64 = 25;
const DATE_FORMAT: &str = "%d/%m/%Y";
/// The timezone of the eraCms PHP admin, whose dates the list shows.
const TIME_ZONE: &str = "Europe/Rome";

/// The list's filters, order, and page size, as the query string carries them.
#[laravel::query]
#[derive(Serialize)]
pub struct ArticleListQuery {
    parent_id: Option<u64>,
    #[validate(max_value(1))]
    is_active: Option<u8>,
    #[validate(max_length(255))]
    title: Option<String>,
    #[validate(max_length(255))]
    slug: Option<String>,
    sort: Option<i32>,
    per_page: Option<u64>,
    #[default]
    order_by: Vec<String>,
    #[default]
    order_type: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum SortColumn {
    Id,
    Title,
    Slug,
    IsActive,
    Sort,
    CreatedAt,
    UpdatedAt,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    Asc,
    Desc,
}

#[derive(Serialize)]
struct ListSort {
    key: SortColumn,
    direction: Direction,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ArticleRow {
    id: u64,
    parent: Option<String>,
    title: String,
    slug: Option<String>,
    is_active: bool,
    sort: i32,
    created_at: String,
    updated_at: String,
    url: String,
    edit_url: String,
}

#[derive(Serialize)]
struct ParentOption {
    value: u64,
    label: String,
}

pub async fn index(Query(query): Query<ArticleListQuery>, request: Request) -> laravel::Result<Response> {
    let sorts = query.sorts();
    let per_page = query
        .per_page
        .filter(|size| PAGE_SIZES.contains(size))
        .unwrap_or(DEFAULT_PAGE_SIZE);

    let articles = ordered(filtered(&query), &sorts).paginate(per_page).await?;
    if articles.items().is_empty() && articles.total() > 0 {
        let last_page = articles.last_page().to_string();
        return Ok(Redirect::to(request.full_url_with_query([("page", last_page.as_str())])).into_response());
    }
    let rows = articles
        .items()
        .iter()
        .map(ArticleRow::new)
        .collect::<laravel::Result<Vec<_>>>()?;
    let articles = Paginator::new(rows, articles.total(), per_page, articles.current_page());

    head::merge(Head::new().exact_title("Pages · eraCms"));

    Ok(inertia::render(
        "Admin/Articles/Index",
        props! {
            articles,
            filters => &query,
            sorts,
            "perPage" => per_page,
            "pageSizes" => PAGE_SIZES,
            parents => parent_options().await?,
            "listUrl" => route!(index)?,
            "createUrl" => route!(create)?,
            "selectionUrl" => route!(article_selections::destroy)?,
        },
    )
    .into_response())
}

pub async fn create(request: Request) -> laravel::Result<Response> {
    head::merge(Head::new().exact_title("New · Pages · eraCms"));

    form_page(None, &request).await
}

/// The template is not part of the form yet: whatever template id is posted is ignored.
pub async fn store(input: ValidRequest<ArticleInput>) -> laravel::Result<Redirect> {
    let (mut input, request) = input.into_parts();
    let title = input.title.clone();
    input.template_id = None;

    let article = Article::compose(input).await?;

    Notice::success("message.itemCreated").with("record", title).flash()?;
    let edit_url = route!(edit, article.id)?;
    Ok(Redirect::to(format!("{edit_url}{}", list_query(&request))))
}

pub async fn edit(article: Article, request: Request) -> laravel::Result<Response> {
    let article = Article::with_translation().find_or_fail(article.id).await?;
    head::merge(Head::new().exact_title(format!("{} · Pages · eraCms", article.translation.title)));

    form_page(Some(&article), &request).await
}

/// Saves and stays on the edit page, keeping the list's query string it carries.
///
/// The template is not part of the form yet: the Article keeps its own whatever is posted.
pub async fn update(mut article: Article, input: ValidRequest<ArticleInput>) -> laravel::Result<Redirect> {
    let (mut input, request) = input.into_parts();
    input.template_id = article.template_id;

    article.revise(input).await?;

    Notice::success("message.dataUpdated").flash()?;
    Ok(Redirect::to(request.full_url()))
}

pub async fn destroy(article: Article) -> laravel::Result<Redirect> {
    let id = article.id;

    match article.delete().await {
        Ok(_) => Notice::success("dialog.deletedItems").with("count", 1).flash()?,
        Err(error) if error.is::<ArticleHasChildren>() => {
            let title = Article::with_translation()
                .find_or_fail(id)
                .await?
                .translation
                .title
                .clone();
            Notice::error("list.hasChildren").with("record", title).flash()?
        }
        Err(error) => return Err(error),
    }

    Ok(Redirect::back())
}

/// The generic admin form page drawing the Article's form declaration, as eraCms PHP `admin/edit.blade.php`.
///
/// The page's own query string is the list's, carried along to come back to the same filters, order and page.
async fn form_page(article: Option<&Article>, request: &Request) -> laravel::Result<Response> {
    let query = list_query(request);

    Ok(inertia::render(
        "Admin/Edit",
        props! {
            section => "articles",
            title => article.map(|article| article.translation.title.clone()),
            fields => admin_form::shown(Article::form_fields(article).await?, article.is_some()),
            values => Article::form_values(article).await?,
            locales => website_locales(),
            method => if article.is_some() { "put" } else { "post" },
            action => request.full_url(),
            "listUrl" => format!("{}{query}", route!(index)?),
            "createUrl" => format!("{}{query}", route!(create)?),
            "pageUrl" => article.and_then(website_page_url),
        },
    )
    .into_response())
}

/// The Website Locales, the Primary Locale first: the form has a panel for each when there is more than one.
fn website_locales() -> Vec<String> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();

    std::iter::once(locales.primary.as_str())
        .chain(locales.secondary())
        .map(str::to_owned)
        .collect()
}

fn list_query(request: &Request) -> String {
    request
        .uri()
        .query()
        .map_or_else(String::new, |query| format!("?{query}"))
}

/// The Article's page on the website in the Primary Locale, as eraCms PHP `ma_get_admin_preview_url`.
fn website_page_url(article: &Article) -> Option<String> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let slug = article.translation.slug.as_deref()?;
    let path = if slug == HOME_SLUG { "" } else { slug };
    let prefix = if locales.is_multilingual() {
        format!("/{}", locales.primary)
    } else {
        String::new()
    };

    Some(format!("{}{prefix}/{path}", config.app.url))
}

impl ArticleListQuery {
    /// The order the Admin User asked for, keeping only known columns and the first mention of each.
    fn sorts(&self) -> Vec<ListSort> {
        let mut sorts: Vec<ListSort> = Vec::new();

        for (index, key) in self.order_by.iter().enumerate() {
            let Some(key) = SortColumn::named(key) else {
                continue;
            };
            if sorts.iter().any(|sort| sort.key == key) {
                continue;
            }
            let direction = match self.order_type.get(index).map(String::as_str) {
                Some("desc") => Direction::Desc,
                _ => Direction::Asc,
            };
            sorts.push(ListSort { key, direction });
        }

        sorts
    }
}

impl SortColumn {
    fn named(key: &str) -> Option<Self> {
        Some(match key {
            "id" => Self::Id,
            "title" => Self::Title,
            "slug" => Self::Slug,
            "is_active" => Self::IsActive,
            "sort" => Self::Sort,
            "created_at" => Self::CreatedAt,
            "updated_at" => Self::UpdatedAt,
            _ => return None,
        })
    }
}

fn filtered(query: &ArticleListQuery) -> Builder<Article> {
    let config = laravel::config();
    let primary = config.section::<WebsiteLocales>().primary.clone();

    Article::query()
        .join(
            "article_translations",
            ArticleTranslation::article_id.eq(Article::id) & ArticleTranslation::locale.eq(primary),
        )
        .with((Article::translation, Article::parent.with(Article::translation)))
        .filter(query.parent_id.map(|parent_id| Article::parent_id.eq(parent_id)))
        .filter(query.is_active.map(|is_active| Article::is_active.eq(is_active == 1)))
        .filter(
            query
                .title
                .as_deref()
                .map(|title| ArticleTranslation::title.contains(title)),
        )
        .filter(
            query
                .slug
                .as_deref()
                .map(|slug| ArticleTranslation::slug.contains(slug)),
        )
        .filter(query.sort.map(|sort| Article::sort.eq(sort)))
}

/// Without a choice the list reads by sort and then by title, as the PHP section's default order.
fn ordered(query: Builder<Article>, sorts: &[ListSort]) -> Builder<Article> {
    if sorts.is_empty() {
        return query
            .order_by(Article::sort)
            .order_by(ArticleTranslation::title)
            .order_by(Article::id);
    }

    macro_rules! by {
        ($query:expr, $column:expr, $direction:expr) => {
            match $direction {
                Direction::Asc => $query.order_by($column.asc()),
                Direction::Desc => $query.order_by($column.desc()),
            }
        };
    }

    sorts
        .iter()
        .fold(query, |query, sort| match sort.key {
            SortColumn::Id => by!(query, Article::id, sort.direction),
            SortColumn::Title => by!(query, ArticleTranslation::title, sort.direction),
            SortColumn::Slug => by!(query, ArticleTranslation::slug, sort.direction),
            SortColumn::IsActive => by!(query, Article::is_active, sort.direction),
            SortColumn::Sort => by!(query, Article::sort, sort.direction),
            SortColumn::CreatedAt => by!(query, Article::created_at, sort.direction),
            SortColumn::UpdatedAt => by!(query, Article::updated_at, sort.direction),
        })
        .order_by(Article::id)
}

/// Only the Articles that have children can be chosen as the parent filter.
async fn parent_options() -> laravel::Result<Vec<ParentOption>> {
    let parents = Article::with_translation().has(Article::children).get().await?;
    let mut options: Vec<ParentOption> = parents
        .into_iter()
        .map(|parent| ParentOption {
            value: parent.id,
            label: parent.translation.title.clone(),
        })
        .collect();
    options.sort_by(|first, second| first.label.cmp(&second.label));

    Ok(options)
}

impl ArticleRow {
    fn new(article: &Article) -> laravel::Result<Self> {
        Ok(Self {
            id: article.id,
            parent: article.parent.as_ref().map(|parent| parent.translation.title.clone()),
            title: article.translation.title.clone(),
            slug: article.translation.slug.clone(),
            is_active: article.is_active,
            sort: article.sort,
            created_at: article.created_at.in_tz(TIME_ZONE)?.format(DATE_FORMAT).to_string(),
            updated_at: article.updated_at.in_tz(TIME_ZONE)?.format(DATE_FORMAT).to_string(),
            url: route!(article_list_changes::update, article.id)?,
            edit_url: route!(edit, article.id)?,
        })
    }
}
