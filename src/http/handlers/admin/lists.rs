//! The one list page of every Admin Section: the server filters, orders and pages from the section's configuration
//! entry, and `Admin/List` draws the result.

use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use super::{
    admin_label, list_changes, list_exports, list_selections, list_suggestions, placeholder_content, sections,
};
use crate::admin_list::export::EXPORT_FORMATS;
use crate::admin_list::{
    AdminList, Column, ColumnKind, Direction, FilterKind, FilterOption, FormView, ListPage, ListSection, ListSort,
    MobileRole, SearchField, Sections,
};
use crate::http::guards::AdminSession;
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ColumnProps {
    key: &'static str,
    label: &'static str,
    #[serde(rename = "type")]
    kind: ColumnKind,
    class: &'static str,
    control_class: &'static str,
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
    #[serde(rename = "suggestUrl", skip_serializing_if = "Option::is_none")]
    suggest_url: Option<String>,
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
    /// The entries of the menu the action opens; its own `url` stays empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    options: Vec<ActionOption>,
}

#[derive(Serialize)]
struct ActionOption {
    key: &'static str,
    label: &'static str,
    url: String,
}

impl Action {
    /// A form, opened as the section's entry says: the address is the same, as a direct visit always gets the page.
    fn form(key: &'static str, label: &'static str, icon: &'static str, view: FormView, url: String) -> Self {
        Self {
            mode: match view {
                FormView::Page => "link",
                FormView::Modal => "modal",
            },
            ..Self::link(key, label, icon, "GET", Some(url))
        }
    }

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
            options: Vec::new(),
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
    registry: Inject<Sections>,
    Authenticated(admin_user): Authenticated<AdminUser>,
    Query(list): Query<ListQuery>,
    Query(filters): Query<S::Filters>,
    request: Request,
) -> laravel::Result<Response> {
    let config = registry.find(S::SECTION).or_abort(404)?;
    let columns = config.columns_for(&admin_user);
    let search = config.search_for(&admin_user);
    let sorts = config.sorts_for(&list.order_by, &list.order_type, &admin_user);
    let per_page = list
        .per_page
        .filter(|size| config.page_sizes.contains(size))
        .unwrap_or(config.default_page_size);

    let records = matching_records::<S>(config, &admin_user, &list, &filters)?
        .paginate(per_page)
        .await?;
    if records.items().is_empty() && records.total() > 0 {
        let last_page = records.last_page().to_string();
        return Ok(Redirect::to(request.full_url_with_query([("page", last_page.as_str())])).into_response());
    }

    let page = S::Page::load(records.items()).await?;
    let impersonating = AdminSession::is_impersonating(&request)?;
    let rows = records
        .items()
        .iter()
        .map(|record| row(record, &page, &columns, &admin_user, config, impersonating))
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

    let title = admin_label(admin_user.admin_locale(), "section", S::SECTION, S::PAGE_TITLE);
    head::merge(Head::new().exact_title(format!("{title} · eraCmsRust")));

    Ok(inertia::render(
        "Admin/List",
        props! {
            section => props! { key => S::SECTION, label => format!("section.{}", S::SECTION) },
            columns => column_props(&columns, &sorts),
            search => search_fields::<S>(&search, &filters, &page).await?,
            selectable => config.is_selectable_by(&admin_user),
            actions => page_actions::<S>(config, &admin_user)?,
            rows,
            "customTitles" => S::custom_titles(&page),
            pagination,
            "listUrl" => route!(index::<S>)?,
            "selectionUrl" => route!(list_selections::destroy::<S>)?,
        },
    )
    .into_response())
}

/// The records of the list the query string asks for, in its order. Filters and sorts the Admin User's roles do not
/// allow are ignored.
pub(super) fn matching_records<S: AdminList>(
    config: &ListSection,
    admin_user: &AdminUser,
    list: &ListQuery,
    filters: &S::Filters,
) -> laravel::Result<Builder<S>> {
    let filtered = config
        .search_for(admin_user)
        .iter()
        .try_fold(S::list_query(admin_user), |query, field| {
            field.apply::<S>(query, filters)
        })?;
    let sorts = config.sorts_for(&list.order_by, &list.order_type, admin_user);

    Ok(ordered::<S>(filtered, &sorts, config))
}

fn ordered<S: AdminList>(query: Builder<S>, sorts: &[ListSort], config: &ListSection) -> Builder<S> {
    let query = if sorts.is_empty() {
        config
            .default_order
            .iter()
            .filter_map(|(key, direction)| {
                let order_field = config.column(key)?.order_field?;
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
                control_class: column.control_class.unwrap_or_default(),
                mobile: column.mobile,
                orderable: column.order_field.is_some(),
                sort_direction: rank.map(|rank| sorts[rank].direction),
                sort_rank: rank.map(|rank| rank + 1),
            }
        })
        .collect()
}

async fn search_fields<S: AdminList>(
    search: &[&SearchField],
    filters: &S::Filters,
    page: &S::Page,
) -> laravel::Result<Value> {
    let values = serde_json::to_value(filters)?;
    let mut fields = Vec::new();

    for field in search {
        let value = values.get(field.key()).cloned().unwrap_or(Value::Null);
        let mut suggest_url = None;
        let (kind, options) = match field.kind {
            FilterKind::DateRange => ("date_range", Vec::new()),
            FilterKind::Suggest(_) => {
                suggest_url = Some(route!(list_suggestions::index, S::SECTION, field.key())?);
                ("suggest", field.options::<S>(page, filters).await?)
            }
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
            FilterKind::Relation | FilterKind::Distinct => ("relation", field.options::<S>(page, filters).await?),
        };
        fields.push(SearchFieldProps {
            key: field.key(),
            kind,
            label: field.label,
            value,
            suggest_url,
            options,
        });
    }
    let active_count = fields.iter().filter(|field| !field.value.is_null()).count();

    Ok(serde_json::json!({ "fields": fields, "activeCount": active_count }))
}

fn page_actions<S: AdminList>(config: &ListSection, admin_user: &AdminUser) -> laravel::Result<Vec<Action>> {
    let mut page = Vec::new();

    if config.can_generate_placeholder_content(admin_user) {
        page.push(Action {
            key: "placeholderContent",
            label: "placeholderContent.open",
            icon: "fa-paragraph",
            mode: "dialog",
            method: "POST",
            url: Some(route!(placeholder_content::store)?),
            options: Vec::new(),
        });
    }
    if config.can_export(admin_user) {
        let options = EXPORT_FORMATS
            .iter()
            .map(|format| {
                Ok(ActionOption {
                    key: format.key(),
                    label: format.label(),
                    url: route!(list_exports::show::<S>, format.key())?,
                })
            })
            .collect::<laravel::Result<_>>()?;
        page.push(Action {
            mode: "menu",
            options,
            ..Action::link("export", "list.export", "fa-file-excel", "GET", None)
        });
    }
    if let Some(url) = config.create_url(admin_user)? {
        page.push(Action::form(
            "create",
            "list.new",
            "fa-plus",
            config.actions.forms.create,
            url,
        ));
    }

    Ok(page)
}

/// The row's cells and actions, the actions in button order.
fn row<S: AdminList>(
    record: &S,
    page: &S::Page,
    columns: &[&Column],
    admin_user: &AdminUser,
    config: &ListSection,
    impersonating: bool,
) -> laravel::Result<Row> {
    let id = record.id();
    let change_url = route!(list_changes::update::<S>, id)?;

    let cells = columns
        .iter()
        .map(|column| {
            let is_extension = column.kind.is_extension();
            Ok(Cell {
                column: column.key,
                value: record.cell(column.key, page)?,
                edit: config.is_editable(column.key, admin_user).then(|| CellEdit {
                    url: change_url.clone(),
                    field: column.key,
                }),
                field: column.field.filter(|_| is_extension),
                model: is_extension.then_some(config.routes.model),
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let mut actions = Vec::new();
    if let Some(url) = config.edit_url(admin_user, id)? {
        actions.push(Action::form(
            "edit",
            "list.edit",
            "fa-edit",
            config.actions.forms.edit,
            url,
        ));
    }
    if config.actions.view.allows(admin_user) {
        actions.push(Action::link("view", "list.view", "fa-eye", "GET", None));
    }
    if config.actions.copy.allows(admin_user) && config.can_create(admin_user) {
        actions.push(match (config.copy_url(admin_user, id)?, config.actions.forms.copy) {
            (Some(url), Some(view)) => Action::form("copy", "list.copy", "fa-copy", view, url),
            _ => Action::link("copy", "list.copy", "fa-copy", "POST", None),
        });
    }
    if config.can_impersonate(admin_user)
        && let Some(url) = record.impersonation_url(admin_user, impersonating)?
    {
        actions.push(Action::link(
            "impersonate",
            "list.impersonate",
            "fa-users",
            "POST",
            Some(url),
        ));
    }
    if config.can_delete(admin_user) {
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
