//! The central list configuration of every Admin Section, ported from eraCms PHP `config/eraCms/admin/list.php`
//! (`section.*`) and `config/eraCms/admin/option.php`. A new Admin Section adds an entry here, not a list page.

use crate::admin_list::{
    ActionAvailability, Actions, Column, ColumnKind, Direction, FilterKind, ListSection, MobileRole, SearchField,
    SectionMenu, SectionRoutes, TopBar,
};
use crate::models::{
    AdminUser, Article, ArticleTranslation, Domain, DomainTranslation, Example, ExampleTranslation, Role, Setting,
};

/// PHP `item_per_pages`.
const DEFAULT_PAGE_SIZE: u64 = 25;
const PAGE_SIZES: &[u64] = &[5, 25, 50, 100, 250, 500];
/// `option.php` `sort.list-class`.
const SORT_CLASS: &str = "w-20";
const ACTIVE_OPTIONS: &[(&str, &str)] = &[("0", "list.no"), ("1", "list.yes")];

const SORT: Column = Column::new("sort", "column.sort", ColumnKind::Editable).class(SORT_CLASS);

pub const SECTIONS: &[&ListSection] = &[&ARTICLES, &EXAMPLES, &DOMAINS, &SETTINGS, &ROLES, &ADMIN_USERS];

pub const ARTICLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Article>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: true,
        },
        ..SectionMenu::new("section.articles", "fas fa-newspaper", "group.cms")
    },
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(|direction| direction.of(Article::id)),
        Column::new("image", "column.image", ColumnKind::Image),
        Column::new("parent", "column.parent", ColumnKind::Relation),
        Column::new("title", "column.title", ColumnKind::Text)
            .orderable(|direction| direction.of(ArticleTranslation::title))
            .class("w-2/12"),
        Column::new("slug", "column.slug", ColumnKind::Text)
            .orderable(|direction| direction.of(ArticleTranslation::slug)),
        Column::new("is_active", "column.isActive", ColumnKind::Boolean)
            .orderable(|direction| direction.of(Article::is_active))
            .editable(),
        Column::new("top_menu", "column.topMenu", ColumnKind::Boolean)
            .orderable(|direction| direction.of(Article::top_menu))
            .editable(),
        SORT.orderable(|direction| direction.of(Article::sort)),
        Column::new("created_at", "column.createdAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Article::created_at)),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Article::updated_at)),
    ],
    search: &[
        SearchField {
            key: "parent_id",
            label: "column.parent",
            kind: FilterKind::Relation,
            roles: &[],
        },
        SearchField {
            key: "is_active",
            label: "column.isActive",
            kind: FilterKind::Select(ACTIVE_OPTIONS),
            roles: &[],
        },
        SearchField {
            key: "title",
            label: "column.title",
            kind: FilterKind::Text,
            roles: &[],
        },
        SearchField {
            key: "slug",
            label: "column.slug",
            kind: FilterKind::Text,
            roles: &[],
        },
        SearchField {
            key: "sort",
            label: "column.sort",
            kind: FilterKind::Number,
            roles: &[],
        },
    ],
    actions: Actions {
        placeholder_content: ActionAvailability::WithRoles(&["su", "admin"]),
        export: ActionAvailability::Enabled,
        copy: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("sort", Direction::Asc), ("title", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

/// PHP orders Examples by `article_translations.title`, a copy of the `articles` entry: here the title and the slug are
/// the Example's own.
///
/// PHP declares `date` as a text column; here it is a date, in the admin's format.
pub const EXAMPLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Example>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: false,
        },
        ..SectionMenu::new("section.examples", "fas fa-graduation-cap", "group.example")
    },
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(|direction| direction.of(Example::id)),
        Column::new("date", "column.date", ColumnKind::Date).orderable(|direction| direction.of(Example::date)),
        Column::new("article", "column.article", ColumnKind::Relation),
        Column::new("article_2", "column.article2", ColumnKind::Relation).roles(&["su", "admin"]),
        Column::new("image", "column.image", ColumnKind::Image),
        Column::new("title", "column.title", ColumnKind::Text)
            .orderable(|direction| direction.of(ExampleTranslation::title)),
        Column::new("slug", "column.slug", ColumnKind::Text)
            .orderable(|direction| direction.of(ExampleTranslation::slug)),
        Column::new("is_active", "column.isActive", ColumnKind::Boolean)
            .orderable(|direction| direction.of(Example::is_active)),
        SORT.orderable(|direction| direction.of(Example::sort)),
        Column::new("readonly", "column.readonly", ColumnKind::Readonly)
            .field("title")
            .orderable(|direction| direction.of(ExampleTranslation::title)),
        Column::new("custom", "column.custom", ColumnKind::Custom)
            .field("title")
            .orderable(|direction| direction.of(ExampleTranslation::title))
            .class("w-3/12"),
        Column::new("color", "column.color", ColumnKind::Color).orderable(|direction| direction.of(Example::color)),
        Column::new("created_at", "column.createdAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Example::created_at)),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Example::updated_at)),
    ],
    search: &[
        SearchField {
            key: "article_id",
            label: "column.article",
            kind: FilterKind::Relation,
            roles: &[],
        },
        SearchField {
            key: "article_2_id",
            label: "column.article2",
            kind: FilterKind::Suggest(|term| Box::pin(Example::article_suggestions(term))),
            roles: &["su", "admin"],
        },
        SearchField {
            key: "from_date",
            label: "list.dateFrom",
            kind: FilterKind::DateRange,
            roles: &[],
        },
        SearchField {
            key: "to_date",
            label: "list.dateTo",
            kind: FilterKind::DateRange,
            roles: &[],
        },
        SearchField {
            key: "title",
            label: "column.title",
            kind: FilterKind::Text,
            roles: &[],
        },
        SearchField {
            key: "slug",
            label: "column.slug",
            kind: FilterKind::Text,
            roles: &[],
        },
        SearchField {
            key: "sort",
            label: "column.sort",
            kind: FilterKind::Number,
            roles: &[],
        },
    ],
    actions: Actions {
        delete: ActionAvailability::WithRoles(&["su", "admin"]),
        export: ActionAvailability::Enabled,
        copy: ActionAvailability::Enabled,
        view: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("title", Direction::Asc), ("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

pub const DOMAINS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Domain>(),
    menu: SectionMenu {
        tool: Some(3),
        ..SectionMenu::new("section.domains", "fas fa-folder", "group.admincms")
    },
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(|direction| direction.of(Domain::id)),
        Column::new("domain", "column.domain", ColumnKind::Text).orderable(|direction| direction.of(Domain::domain)),
        Column::new("title", "column.title", ColumnKind::Text)
            .orderable(|direction| direction.of(DomainTranslation::title)),
        Column::new("value", "column.value", ColumnKind::Editable),
        Column::new("is_active", "column.isActive", ColumnKind::Boolean)
            .orderable(|direction| direction.of(Domain::is_active))
            .editable(),
        SORT.orderable(|direction| direction.of(Domain::sort)),
        Column::new("created_at", "column.createdAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Domain::created_at)),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Domain::updated_at)),
    ],
    search: &[],
    actions: Actions {
        delete: ActionAvailability::Disabled,
        copy: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("domain", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

pub const SETTINGS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Setting>(),
    menu: SectionMenu {
        tool: Some(2),
        ..SectionMenu::new("section.settings", "fas fa-wrench", "group.admincms")
    },
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(|direction| direction.of(Setting::id)),
        Column::new("domain", "column.domain", ColumnKind::Editable)
            .orderable(|direction| direction.of(Setting::domain)),
        Column::new("key", "column.key", ColumnKind::Text)
            .mobile(MobileRole::Title)
            .orderable(|direction| direction.of(Setting::key)),
        Column::new("value", "column.value", ColumnKind::Editable)
            .mobile(MobileRole::Control)
            .orderable(|direction| direction.of(Setting::value)),
        Column::new("description", "column.description", ColumnKind::Editable)
            .orderable(|direction| direction.of(Setting::description)),
        Column::new("created_at", "column.createdAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Setting::created_at)),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Setting::updated_at)),
    ],
    search: &[SearchField {
        key: "domain",
        label: "column.domain",
        kind: FilterKind::Distinct,
        roles: &[],
    }],
    actions: Actions {
        copy: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("key", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin"],
};

pub const ROLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Role>(),
    menu: SectionMenu {
        tool: Some(5),
        ..SectionMenu::new("section.roles", "fas fa-graduation-cap", "group.admincms")
    },
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(|direction| direction.of(Role::id)),
        Column::new("name", "column.name", ColumnKind::Editable).orderable(|direction| direction.of(Role::name)),
        Column::new("display_name", "column.displayName", ColumnKind::Editable)
            .orderable(|direction| direction.of(Role::display_name)),
        Column::new("description", "column.description", ColumnKind::Text)
            .orderable(|direction| direction.of(Role::description)),
        Column::new("level", "column.level", ColumnKind::Editable).orderable(|direction| direction.of(Role::level)),
        Column::new("created_at", "column.createdAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Role::created_at)),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
            .orderable(|direction| direction.of(Role::updated_at)),
    ],
    search: &[],
    actions: Actions {
        store_requires_section_role: true,
        ..Actions::DEFAULT
    },
    default_order: &[("id", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

pub const ADMIN_USERS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<AdminUser>(),
    menu: SectionMenu {
        tool: Some(1),
        ..SectionMenu::new("section.adminusers", "fas fa-users", "group.admincms")
    },
    columns: &[
        Column::new("id", "column.id", ColumnKind::Text).orderable(|d| d.of(AdminUser::id)),
        Column::new("roles", "column.roles", ColumnKind::Relation),
        Column::new("email", "column.email", ColumnKind::Editable).orderable(|d| d.of(AdminUser::email)),
        Column::new("first_name", "column.firstName", ColumnKind::Editable).orderable(|d| d.of(AdminUser::first_name)),
        Column::new("last_name", "column.lastName", ColumnKind::Editable).orderable(|d| d.of(AdminUser::last_name)),
        Column::new("is_active", "column.isActive", ColumnKind::Boolean)
            .orderable(|d| d.of(AdminUser::is_active))
            .editable(),
        Column::new("created_at", "column.createdAt", ColumnKind::Date).orderable(|d| d.of(AdminUser::created_at)),
        Column::new("updated_at", "column.updatedAt", ColumnKind::Date).orderable(|d| d.of(AdminUser::updated_at)),
    ],
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("first_name", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin"],
};
