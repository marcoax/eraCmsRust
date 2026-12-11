//! The central list configuration of every Admin Section, ported from eraCms PHP `config/eraCms/admin/list.php`
//! (`section.*`) and `config/eraCms/admin/option.php`. A new Admin Section adds an entry here, not a list page.
//!
//! Columns and filters whose Column Kind or filter type is not ported yet are left out (#107, #108).

use crate::admin_list::{Actions, Column, ColumnKind, Direction, FilterKind, ListSection, MobileRole, SearchField};

/// PHP `item_per_pages`.
const DEFAULT_PAGE_SIZE: u64 = 25;
const PAGE_SIZES: &[u64] = &[5, 25, 50, 100, 250, 500];
/// `option.php` `sort.list-class`.
const SORT_CLASS: &str = "w-20";
const ACTIVE_OPTIONS: &[(&str, &str)] = &[("0", "list.no"), ("1", "list.yes")];

/// The manual order input stays in the mobile card, where PHP hides it: the Rust list has kept it there since #43.
const SORT: Column = Column::new("sort", "column.sort", ColumnKind::Editable)
    .orderable()
    .class(SORT_CLASS)
    .mobile(MobileRole::Control);

pub const ARTICLES: ListSection = ListSection {
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(),
        Column::new("parent", "column.parent", ColumnKind::Relation),
        Column::new("title", "column.title", ColumnKind::Text)
            .orderable()
            .class("w-2/12"),
        Column::new("slug", "column.slug", ColumnKind::Text).orderable(),
        Column::new("is_active", "column.isActive", ColumnKind::Boolean)
            .orderable()
            .editable(),
        SORT,
        Column::new("created_at", "column.createdAt", ColumnKind::Date).orderable(),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date).orderable(),
    ],
    search: &[
        SearchField {
            key: "parent_id",
            label: "column.parent",
            kind: FilterKind::Relation,
        },
        SearchField {
            key: "is_active",
            label: "column.isActive",
            kind: FilterKind::Select(ACTIVE_OPTIONS),
        },
        SearchField {
            key: "title",
            label: "column.title",
            kind: FilterKind::Text,
        },
        SearchField {
            key: "slug",
            label: "column.slug",
            kind: FilterKind::Text,
        },
        SearchField {
            key: "sort",
            label: "column.sort",
            kind: FilterKind::Number,
        },
    ],
    actions: Actions {
        edit: true,
        create: true,
        delete: true,
        selectable: true,
        export: true,
        copy: true,
        view: false,
    },
    default_order: &[("sort", Direction::Asc), ("title", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

/// PHP orders Examples by `article_translations.title`, a copy of the `articles` entry: here the title and the slug are
/// the Example's own.
pub const EXAMPLES: ListSection = ListSection {
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(),
        Column::new("title", "column.title", ColumnKind::Text).orderable(),
        Column::new("slug", "column.slug", ColumnKind::Text).orderable(),
        Column::new("is_active", "column.isActive", ColumnKind::Boolean).orderable(),
        SORT,
    ],
    search: &[
        SearchField {
            key: "title",
            label: "column.title",
            kind: FilterKind::Text,
        },
        SearchField {
            key: "slug",
            label: "column.slug",
            kind: FilterKind::Text,
        },
    ],
    actions: Actions {
        edit: true,
        create: true,
        delete: true,
        selectable: true,
        export: true,
        copy: true,
        view: true,
    },
    default_order: &[("title", Direction::Asc), ("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};
