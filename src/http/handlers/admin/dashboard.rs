use std::collections::BTreeMap;

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::config::admin_list::SECTIONS;

pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Dashboard · eraCms"));

    let mut section_counts = BTreeMap::new();
    for menu in SECTIONS.iter().map(|section| &section.menu).filter(|menu| menu.home) {
        section_counts.insert(menu.key, db::table(menu.table).count().await?);
    }

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { sectionCounts => section_counts },
    ))
}
