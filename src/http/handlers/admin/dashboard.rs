use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::config::admin_list::SECTIONS;
use crate::models::AdminUser;

pub async fn show(Authenticated(admin_user): Authenticated<AdminUser>) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Dashboard · eraCms"));

    let mut section_counts = BTreeMap::new();
    let shown = SECTIONS
        .iter()
        .filter(|section| section.menu.home && section.is_open_to(&admin_user));
    for menu in shown.map(|section| &section.menu) {
        section_counts.insert(menu.key, db::table(menu.table).count().await?);
    }

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { sectionCounts => section_counts },
    ))
}
