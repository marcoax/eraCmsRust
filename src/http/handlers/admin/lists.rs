//! The one list page of every Admin Section, as eraCms PHP `AdminList` with the props of `AdminListData::toArray`:
//! the server filters, orders and pages from the section's configuration entry, and `Admin/List` draws the result.

use laravel::auth::Authenticated;
use laravel::db::{Builder, Order};
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use super::{list_changes, list_selections, sections};
use crate::admin_list::{AdminList, Column, ColumnKind, Direction, FilterKind, FilterOption, MobileRole, SearchField};
use crate::models::AdminUser;

/// The list's order and page size, as the query string carries them; the filters are the section's own.
#[laravel::query]
pub struct ListQuery {
    per_page: Option<u64>,
    #[default]
    order_by: Vec<String>,
    #[default]
    order_type: Vec<String>,
}

struct ListSort {
    key: &'static str,
    order_field: fn(Direction) -> Order,
    direction: Direction,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ColumnProps {
    key: &'static str,
    label: &'static str,
    #[serde(rename = "type")]
    kind: ColumnKind,
    class: &'static str,
    mobile: MobileRole,
    orderable: bool,
    sort_direction: Option<Direction>,
    sort_rank: Option<usize>,
}

#[derive(Serialize)]
struct SearchFieldProps {
    key: &'static str,
    #[serde(rename = "type")]
    kind: &'static str,
    label: &'static str,
    value: Value,
    options: Vec<FilterOption>,
}

#[derive(Serialize)]
struct Row {
    id: u64,
    label: String,
    cells: Vec<Cell>,
    actions: Vec<Action>,
}

#[derive(Serialize)]
struct Cell {
    column: &'static str,
    value: Value,
    edit: Option<CellEdit>,
    /// The field and the model an extension Column Kind receives with the raw value.
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'static str>,
}

#[derive(Serialize)]
struct CellEdit {
    url: String,
    field: &'static str,
}

/// A page or row action; `url: None` draws it disabled.
#[derive(Serialize)]
struct Action {
    key: &'static str,
    label: &'static str,
    icon: &'static str,
    mode: &'static str,
    url: Option<String>,
    method: &'static str,
}

impl Action {
    fn link(
        key: &'static str,
        label: &'static str,
        icon: &'static str,
        method: &'static str,
        url: Option<String>,
    ) -> Self {
        Self {
            key,
            label,
            icon,
            mode: "link",
            method,
            url,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Pagination {
    total: u64,
    per_page: u64,
    current_page: u64,
    last_page: u64,
    from: Option<u64>,
    to: Option<u64>,
    page_sizes: &'static [u64],
}

/// The columns and filters are those the Admin User's roles allow: any other sort or filter key is ignored.
pub async fn index<S: AdminList>(
    Authenticated(admin_user): Authenticated<AdminUser>,
    Query(list): Query<ListQuery>,
    Query(filters): Query<S::Filters>,
    request: Request,
) -> laravel::Result<Response> {
    let config = S::LIST;
    let columns = config.columns_for(&admin_user);
    let search = config.search_for(&admin_user);
    let sorts = list.sorts(&columns);
    let per_page = list
        .per_page
        .filter(|size| config.page_sizes.contains(size))
        .unwrap_or(config.default_page_size);

    let filtered = search
        .iter()
        .fold(S::list_query(), |query, field| S::filter(query, field.key, &filters));
    let records = ordered::<S>(filtered, &sorts).paginate(per_page).await?;
    if records.items().is_empty() && records.total() > 0 {
        let last_page = records.last_page().to_string();
        return Ok(Redirect::to(request.full_url_with_query([("page", last_page.as_str())])).into_response());
    }

    let page = S::list_page(records.items()).await?;
    let rows = records
        .items()
        .iter()
        .map(|record| row(record, &page, &columns, &admin_user))
        .collect::<laravel::Result<Vec<_>>>()?;
    let from = (!rows.is_empty()).then(|| (records.current_page() - 1) * per_page + 1);
    let pagination = Pagination {
        total: records.total(),
        per_page,
        current_page: records.current_page(),
        last_page: records.last_page(),
        from,
        to: from.map(|from| from + rows.len() as u64 - 1),
        page_sizes: config.page_sizes,
    };

    head::merge(Head::new().exact_title(format!("{} · eraCms", S::PAGE_TITLE)));

    Ok(inertia::render(
        "Admin/List",
        props! {
            section => props! { key => S::SECTION, label => format!("section.{}", S::SECTION) },
            columns => column_props(&columns, &sorts),
            search => search_fields::<S>(&search, &filters).await?,
            selectable => config.is_selectable_by(&admin_user),
            actions => page_actions::<S>()?,
            rows,
            "customTitles" => S::custom_titles(&page),
            pagination,
            "listUrl" => route!(index::<S>)?,
            "selectionUrl" => route!(list_selections::destroy::<S>)?,
        },
    )
    .into_response())
}

impl ListQuery {
    /// The order the Admin User asked for, keeping only the orderable `columns` and the first mention of each.
    fn sorts(&self, columns: &[&Column]) -> Vec<ListSort> {
        let mut sorts: Vec<ListSort> = Vec::new();

        for (index, key) in self.order_by.iter().enumerate() {
            let Some(column) = columns.iter().find(|column| column.key == key.as_str()) else {
                continue;
            };
            let Some(order_field) = column.order_field else {
                continue;
            };
            if sorts.iter().any(|sort| sort.key == column.key) {
                continue;
            }
            let direction = match self.order_type.get(index).map(String::as_str) {
                Some("desc") => Direction::Desc,
                _ => Direction::Asc,
            };
            sorts.push(ListSort {
                key: column.key,
                order_field,
                direction,
            });
        }

        sorts
    }
}

fn ordered<S: AdminList>(query: Builder<S>, sorts: &[ListSort]) -> Builder<S> {
    let query = if sorts.is_empty() {
        S::LIST
            .default_order
            .iter()
            .filter_map(|(key, direction)| {
                let order_field = S::LIST.column(key)?.order_field?;
                Some(order_field(*direction))
            })
            .fold(query, Builder::order_by)
    } else {
        sorts
            .iter()
            .map(|sort| (sort.order_field)(sort.direction))
            .fold(query, Builder::order_by)
    };

    query.order_by(S::META.key.asc())
}

fn column_props(columns: &[&Column], sorts: &[ListSort]) -> Vec<ColumnProps> {
    columns
        .iter()
        .map(|column| {
            let rank = sorts.iter().position(|sort| sort.key == column.key);
            ColumnProps {
                key: column.key,
                label: column.label,
                kind: column.kind,
                class: column.class.unwrap_or_default(),
                mobile: column.mobile,
                orderable: column.order_field.is_some(),
                sort_direction: rank.map(|rank| sorts[rank].direction),
                sort_rank: rank.map(|rank| rank + 1),
            }
        })
        .collect()
}

async fn search_fields<S: AdminList>(search: &[&SearchField], filters: &S::Filters) -> laravel::Result<Value> {
    let values = serde_json::to_value(filters)?;
    let mut fields = Vec::new();

    for field in search {
        let (kind, options) = match field.kind {
            FilterKind::Text => ("text", Vec::new()),
            FilterKind::Number => ("number", Vec::new()),
            FilterKind::Select(options) => (
                "select",
                options
                    .iter()
                    .map(|(value, label)| FilterOption {
                        value: (*value).to_owned(),
                        label: (*label).to_owned(),
                    })
                    .collect(),
            ),
            FilterKind::Relation => ("relation", S::filter_options(field.key).await?),
        };
        fields.push(SearchFieldProps {
            key: field.key,
            kind,
            label: field.label,
            value: values.get(field.key).cloned().unwrap_or(Value::Null),
            options,
        });
    }
    let active_count = fields.iter().filter(|field| !field.value.is_null()).count();

    Ok(serde_json::json!({ "fields": fields, "activeCount": active_count }))
}

fn page_actions<S: AdminList>() -> laravel::Result<Vec<Action>> {
    let actions = &S::LIST.actions;
    let mut page = Vec::new();

    if actions.export {
        page.push(Action::link("export", "list.export", "fa-file-excel", "GET", None));
    }
    if actions.create {
        page.push(Action::link(
            "create",
            "list.new",
            "fa-plus",
            "GET",
            Some(route!(sections::create::<S>)?),
        ));
    }

    Ok(page)
}

/// The row's cells and actions, the actions in the button order of PHP `ListRowAction`.
fn row<S: AdminList>(record: &S, page: &S::Page, columns: &[&Column], admin_user: &AdminUser) -> laravel::Result<Row> {
    let config = S::LIST;
    let id = record.id();
    let change_url = route!(list_changes::update::<S>, id)?;

    let cells = columns
        .iter()
        .map(|column| {
            let is_extension = column.kind.is_extension();
            Ok(Cell {
                column: column.key,
                value: record.cell(column.key, page)?,
                edit: column.editable.then(|| CellEdit {
                    url: change_url.clone(),
                    field: column.key,
                }),
                field: column.field.filter(|_| is_extension),
                model: is_extension.then_some(config.model),
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let mut actions = Vec::new();
    if config.actions.edit {
        actions.push(Action::link(
            "edit",
            "list.edit",
            "fa-edit",
            "GET",
            Some(route!(sections::edit::<S>, id)?),
        ));
    }
    if config.actions.view {
        actions.push(Action::link("view", "list.view", "fa-eye", "GET", None));
    }
    if config.actions.copy {
        actions.push(Action::link("copy", "list.copy", "fa-copy", "POST", None));
    }
    if config.actions.delete.allows(admin_user) {
        actions.push(Action::link(
            "delete",
            "list.delete",
            "fa-trash",
            "DELETE",
            Some(route!(sections::destroy::<S>, id)?),
        ));
    }

    Ok(Row {
        id,
        label: record.title().to_owned(),
        cells,
        actions,
    })
}
