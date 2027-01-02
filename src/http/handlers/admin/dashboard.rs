use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::Inject;

use super::admin_label;
use crate::admin_list::Sections;
use crate::models::AdminUser;

pub async fn show(
    registry: Inject<Sections>,
    Authenticated(admin_user): Authenticated<AdminUser>,
) -> laravel::Result<Page> {
    let title = admin_label(admin_user.admin_locale(), "label", "dashboard", "Dashboard");
    head::merge(Head::new().exact_title(format!("{title} · eraCmsRust")));

    let mut section_counts = BTreeMap::new();
    let shown = registry
        .0
        .iter()
        .filter(|section| section.menu.visible && section.menu.home && section.is_open_to(&admin_user));
    for routes in shown.map(|section| &section.routes) {
        section_counts.insert(routes.key, db::table(routes.table).count().await?);
    }

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { sectionCounts => section_counts },
    ))
}
