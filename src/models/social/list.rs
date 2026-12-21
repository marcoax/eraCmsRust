use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::{ICON, LINK, Social, TITLE};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, SORT, cell_writer, list_columns};
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for Social {
    const SECTION: &'static str = "socials";
    const PAGE_TITLE: &'static str = "Social";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.title
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct SocialFilters {}

impl AdminList for Social {
    type Filters = SocialFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Self>, _: &str, _: &Self::Filters) -> Builder<Self> {
        query
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "title" => json!(self.title),
            "icon" => json!(self.icon),
            "link" => json!(self.link),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}

list_columns!(
    Social,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Social::id))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Editable)
        .orderable(|direction| direction.of(Social::title))
        .writable(&cell_writer!(Social, title, TITLE)),
    Column::new("icon", "column.icon", ColumnKind::Editable)
        .orderable(|direction| direction.of(Social::icon))
        .writable(&cell_writer!(Social, icon, ICON)),
    Column::new("link", "column.link", ColumnKind::Editable)
        .orderable(|direction| direction.of(Social::link))
        .writable(&cell_writer!(Social, link, LINK)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Social::is_active))
        .writable(&cell_writer!(Social, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Social::sort))
        .writable(&cell_writer!(Social, sort, SortField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Social::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Social::updated_at))
        .read_only(),
);
