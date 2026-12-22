use laravel::db::Builder;
use serde_json::{Value, json};

use super::Newsletter;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, NoFilters, list_columns};
use crate::models::AdminUser;

impl AdminSection for Newsletter {
    const SECTION: &'static str = "newsletters";
    const PAGE_TITLE: &'static str = "Newsletter";

    fn id(&self) -> u64 {
        self.id
    }

    /// The email, as a subscription has no title: PHP names the record by its number.
    fn title(&self) -> &str {
        &self.email
    }
}

impl AdminList for Newsletter {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "locale" => json!(self.locale),
            "email" => json!(self.email),
            "coupon" => json!(self.coupon_code),
            "created_at" => admin_list::date(&self.created_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    Newsletter,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Newsletter::id))
        .read_only(),
    Column::new("locale", "column.locale", ColumnKind::Text)
        .orderable(|direction| direction.of(Newsletter::locale))
        .read_only(),
    Column::new("email", "column.email", ColumnKind::Text)
        .orderable(|direction| direction.of(Newsletter::email))
        .read_only(),
    Column::new("coupon", "column.coupon", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Newsletter::coupon_code))
        .read_only(),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Newsletter::created_at))
        .read_only(),
);
