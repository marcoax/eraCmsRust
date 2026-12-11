//! The one list page of every Admin Section, as eraCms PHP `AdminList` with the props of `AdminListData::toArray`:
//! the server filters, orders and pages from the section's configuration entry, and `Admin/List` draws the result.

use laravel::db::Builder;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use super::{list_changes, list_selections, sections};
use crate::admin_list::{AdminList, Column, ColumnKind, Direction, FilterKind, MobileRole};

/// The list's order and page size, as the query string carries them; the filters are the section's own.
#[laravel::query]
pub struct ListQuery {
    per_page: Option<u64>,
    #[default]
    order_by: Vec<String>,
    #[default]
    order_type: Vec<String>,
}

#[derive(Serialize)]
struct ListSort {
    key: &'static str,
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
    options: Vec<OptionProps>,
}

#[derive(Serialize)]
struct OptionProps {
    value: String,
    label: String,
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
    url: Option<String>,
    method: &'static str,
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

pub async fn index<S: AdminList>(
    Query(list): Query<ListQuery>,
    Query(filters): Query<S::Filters>,
    request: Request,
) -> laravel::Result<Response> {
    let config = S::LIST;
    let sorts = list.sorts::<S>();
    let per_page = list
        .per_page
        .filter(|size| config.page_sizes.contains(size))
        .unwrap_or(config.default_page_size);

    let filtered = config
        .search
        .iter()
        .fold(S::list_query(), |query, field| S::filter(query, field.key, &filters));
    let records = ordered::<S>(filtered, &sorts).paginate(per_page).await?;
    if records.items().is_empty() && records.total() > 0 {
        let last_page = records.last_page().to_string();
        return Ok(Redirect::to(request.full_url_with_query([("page", last_page.as_str())])).into_response());
    }

    let rows = records
        .items()
        .iter()
        .map(row::<S>)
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
            columns => columns(config.columns, &sorts),
            search => search_fields::<S>(&filters).await?,
            selectable => config.actions.selectable && config.actions.delete,
            actions => page_actions::<S>()?,
            rows,
            pagination,
            "listUrl" => route!(index::<S>)?,
            "selectionUrl" => route!(list_selections::destroy::<S>)?,
        },
    )
    .into_response())
}

impl ListQuery {
    /// The order the Admin User asked for, keeping only the orderable columns of the section and the first mention of
    /// each.
    fn sorts<S: AdminList>(&self) -> Vec<ListSort> {
        let mut sorts: Vec<ListSort> = Vec::new();

        for (index, key) in self.order_by.iter().enumerate() {
            let Some(column) = S::LIST.column(key).filter(|column| column.orderable) else {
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
                direction,
            });
        }

        sorts
    }
}

/// The chosen order, or the section's default, always ending on `id` so that equal values keep one order.
fn ordered<S: AdminList>(query: Builder<S>, sorts: &[ListSort]) -> Builder<S> {
    let chosen: Vec<(&str, Direction)> = if sorts.is_empty() {
        S::LIST.default_order.to_vec()
    } else {
        sorts.iter().map(|sort| (sort.key, sort.direction)).collect()
    };

    chosen
        .into_iter()
        .chain([("id", Direction::Asc)])
        .filter_map(|(key, direction)| S::order(key, direction))
        .fold(query, Builder::order_by)
}

fn columns(columns: &'static [Column], sorts: &[ListSort]) -> Vec<ColumnProps> {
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
                orderable: column.orderable,
                sort_direction: rank.map(|rank| sorts[rank].direction),
                sort_rank: rank.map(|rank| rank + 1),
            }
        })
        .collect()
}

async fn search_fields<S: AdminList>(filters: &S::Filters) -> laravel::Result<Value> {
    let values = serde_json::to_value(filters)?;
    let mut fields = Vec::new();

    for field in S::LIST.search {
        let (kind, options) = match field.kind {
            FilterKind::Text => ("text", Vec::new()),
            FilterKind::Number => ("number", Vec::new()),
            FilterKind::Select(options) => (
                "select",
                options
                    .iter()
                    .map(|(value, label)| OptionProps {
                        value: (*value).to_owned(),
                        label: (*label).to_owned(),
                    })
                    .collect(),
            ),
            FilterKind::Relation => (
                "relation",
                S::filter_options(field.key)
                    .await?
                    .into_iter()
                    .map(|option| OptionProps {
                        value: option.value,
                        label: option.label,
                    })
                    .collect(),
            ),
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
        page.push(Action {
            key: "export",
            url: None,
            method: "GET",
        });
    }
    if actions.create {
        page.push(Action {
            key: "create",
            url: Some(route!(sections::create::<S>)?),
            method: "GET",
        });
    }

    Ok(page)
}

/// The row's cells and actions, the actions in the button order of PHP `ListRowAction`.
fn row<S: AdminList>(record: &S) -> laravel::Result<Row> {
    let config = S::LIST;
    let id = record.id();
    let change_url = route!(list_changes::update::<S>, id)?;

    let cells = config
        .columns
        .iter()
        .map(|column| {
            Ok(Cell {
                column: column.key,
                value: record.cell(column.key)?,
                edit: column.editable.then(|| CellEdit {
                    url: change_url.clone(),
                    field: column.key,
                }),
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let mut actions = Vec::new();
    if config.actions.edit {
        actions.push(Action {
            key: "edit",
            url: Some(route!(sections::edit::<S>, id)?),
            method: "GET",
        });
    }
    for (enabled, key) in [(config.actions.view, "view"), (config.actions.copy, "copy")] {
        if enabled {
            actions.push(Action {
                key,
                url: None,
                method: "GET",
            });
        }
    }
    if config.actions.delete {
        actions.push(Action {
            key: "delete",
            url: Some(route!(sections::destroy::<S>, id)?),
            method: "DELETE",
        });
    }

    Ok(Row {
        id,
        label: record.title().to_owned(),
        cells,
        actions,
    })
}
