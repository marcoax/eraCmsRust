//! The central list configuration of every Admin Section, ported from eraCms PHP `config/eraCms/admin/list.php`
//! (`section.*`) and `config/eraCms/admin/option.php`. A new Admin Section adds an entry here, not a list page.

use crate::admin_fields::{BooleanField, SortField, UpperCase};
use crate::admin_list::{
    ActionAvailability, Actions, CellWriter, Column, ColumnBinding, ColumnKind, Direction, FilterKind, ListColumns,
    ListSection, MobileRole, SearchField, SectionMenu, SectionRoutes, TopBar,
};
use crate::models::{
    AdminUser, Article, ArticleTranslation, Country, Domain, DomainTranslation, Example, ExampleTranslation, Metric,
    MetricTranslation, Newsletter, Role, Setting, Social, State, Tag, TagTranslation, Widget, WidgetTranslation,
};
use crate::models::{admin_user, country, domain, metric, role, setting, social, state};
use laravel::model::update;

// The registry sees column metadata; the PATCH handler keeps the model-specific writers.
macro_rules! list_columns {
    ($model:ty, $($binding:expr),+ $(,)?) => {
        impl ListColumns for $model {
            const BINDINGS: &'static [ColumnBinding<Self>] = &[$($binding),+];
            const COLUMNS: &'static [Column] = &[$(ColumnBinding::<Self>::metadata($binding)),+];
        }
    };
}

macro_rules! cell_writer {
    ($model:ty, $column:ident, $field:expr) => {
        CellWriter {
            target: stringify!($column),
            field: $field,
            save: |mut record: $model, value, _| {
                Box::pin(async move {
                    update!(record { $column: value }).await?;
                    Ok(())
                })
            },
        }
    };
}

/// PHP `item_per_pages`.
const DEFAULT_PAGE_SIZE: u64 = 25;
const PAGE_SIZES: &[u64] = &[5, 25, 50, 100, 250, 500];
/// `option.php` `sort.list-class`.
const SORT_CLASS: &str = "w-20";
const ACTIVE_OPTIONS: &[(&str, &str)] = &[("0", "list.no"), ("1", "list.yes")];

const SORT: Column = Column::new("sort", "column.sort", ColumnKind::Editable).class(SORT_CLASS);

pub const SECTIONS: &[&ListSection] = &[
    &ARTICLES,
    &NEWSLETTERS,
    &EXAMPLES,
    &DOMAINS,
    &SETTINGS,
    &ROLES,
    &ADMIN_USERS,
    &COUNTRIES,
    &STATES,
    &SOCIALS,
    &METRICS,
    &TAGS,
    &WIDGETS,
];

list_columns!(
    Article,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Article::id))
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("parent", "column.parent", ColumnKind::Relation).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ArticleTranslation::title))
        .class("w-2/12")
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(ArticleTranslation::slug))
        .read_only(),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Article::is_active))
        .writable(&cell_writer!(Article, is_active, BooleanField)),
    Column::new("top_menu", "column.topMenu", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Article::top_menu))
        .writable(&cell_writer!(Article, top_menu, BooleanField)),
    SORT.orderable(|direction| direction.of(Article::sort))
        .writable(&cell_writer!(Article, sort, SortField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Article::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Article::updated_at))
        .read_only(),
);

pub const ARTICLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Article>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: true,
            submodels: &["tags", "socials", "metrics"],
        },
        ..SectionMenu::new("section.articles", "fas fa-newspaper", "group.cms")
    },
    columns: Article::COLUMNS,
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

list_columns!(
    Example,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Example::id))
        .read_only(),
    Column::new("date", "column.date", ColumnKind::Date)
        .orderable(|direction| direction.of(Example::date))
        .read_only(),
    Column::new("article", "column.article", ColumnKind::Relation).read_only(),
    Column::new("article_2", "column.article2", ColumnKind::Relation)
        .roles(&["su", "admin"])
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ExampleTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(ExampleTranslation::slug))
        .read_only(),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Example::is_active))
        .read_only(),
    SORT.orderable(|direction| direction.of(Example::sort))
        .writable(&cell_writer!(Example, sort, SortField)),
    Column::new("readonly", "column.readonly", ColumnKind::Readonly)
        .field("title")
        .orderable(|direction| direction.of(ExampleTranslation::title))
        .read_only(),
    Column::new("custom", "column.custom", ColumnKind::Custom)
        .field("title")
        .orderable(|direction| direction.of(ExampleTranslation::title))
        .class("w-3/12")
        .read_only(),
    Column::new("color", "column.color", ColumnKind::Color)
        .orderable(|direction| direction.of(Example::color))
        .read_only(),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Example::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Example::updated_at))
        .read_only(),
);

/// Unlike PHP, Example sorts by its own translations and displays a formatted date.
pub const EXAMPLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Example>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: false,
            submodels: &[],
        },
        ..SectionMenu::new("section.examples", "fas fa-graduation-cap", "group.example")
    },
    columns: Example::COLUMNS,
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

list_columns!(
    Domain,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Domain::id))
        .read_only(),
    Column::new("domain", "column.domain", ColumnKind::Text)
        .orderable(|direction| direction.of(Domain::domain))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(DomainTranslation::title))
        .read_only(),
    Column::new("value", "column.value", ColumnKind::Editable).writable(&cell_writer!(Domain, value, domain::VALUE)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Domain::is_active))
        .writable(&cell_writer!(Domain, is_active, BooleanField)),
    SORT.orderable(|direction| direction.of(Domain::sort))
        .writable(&cell_writer!(Domain, sort, SortField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Domain::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Domain::updated_at))
        .read_only(),
);

pub const DOMAINS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Domain>(),
    menu: SectionMenu {
        tool: Some(3),
        ..SectionMenu::new("section.domains", "fas fa-folder", "group.admincms")
    },
    columns: Domain::COLUMNS,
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

list_columns!(
    Setting,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Setting::id))
        .read_only(),
    Column::new("domain", "column.domain", ColumnKind::Editable)
        .orderable(|direction| direction.of(Setting::domain))
        .writable(&cell_writer!(Setting, domain, setting::DOMAIN)),
    Column::new("key", "column.key", ColumnKind::Text)
        .mobile(MobileRole::Title)
        .orderable(|direction| direction.of(Setting::key))
        .read_only(),
    Column::new("value", "column.value", ColumnKind::Editable)
        .mobile(MobileRole::Control)
        .orderable(|direction| direction.of(Setting::value))
        .writable(&cell_writer!(Setting, value, setting::VALUE)),
    Column::new("description", "column.description", ColumnKind::Editable)
        .orderable(|direction| direction.of(Setting::description))
        .writable(&cell_writer!(Setting, description, setting::DESCRIPTION)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Setting::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Setting::updated_at))
        .read_only(),
);

pub const SETTINGS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Setting>(),
    menu: SectionMenu {
        tool: Some(2),
        ..SectionMenu::new("section.settings", "fas fa-wrench", "group.admincms")
    },
    columns: Setting::COLUMNS,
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

list_columns!(
    Role,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Role::id))
        .read_only(),
    Column::new("name", "column.name", ColumnKind::Editable)
        .orderable(|direction| direction.of(Role::name))
        .writable(&cell_writer!(Role, name, role::NAME)),
    Column::new("display_name", "column.displayName", ColumnKind::Editable)
        .orderable(|direction| direction.of(Role::display_name))
        .writable(&cell_writer!(Role, display_name, role::DISPLAY_NAME)),
    Column::new("description", "column.description", ColumnKind::Text)
        .orderable(|direction| direction.of(Role::description))
        .read_only(),
    Column::new("level", "column.level", ColumnKind::Editable)
        .orderable(|direction| direction.of(Role::level))
        .writable(&cell_writer!(Role, level, role::LEVEL)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Role::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Role::updated_at))
        .read_only(),
);

pub const ROLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Role>(),
    menu: SectionMenu {
        tool: Some(5),
        ..SectionMenu::new("section.roles", "fas fa-graduation-cap", "group.admincms")
    },
    columns: Role::COLUMNS,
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

list_columns!(
    AdminUser,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|d| d.of(AdminUser::id))
        .read_only(),
    Column::new("roles", "column.roles", ColumnKind::Relation).read_only(),
    Column::new("email", "column.email", ColumnKind::Editable)
        .orderable(|d| d.of(AdminUser::email))
        .writable(&CellWriter {
            target: "email",
            field: admin_user::Email,
            save: AdminUser::save_email
        }),
    Column::new("first_name", "column.firstName", ColumnKind::Editable)
        .orderable(|d| d.of(AdminUser::first_name))
        .writable(&cell_writer!(AdminUser, first_name, admin_user::FIRST_NAME)),
    Column::new("last_name", "column.lastName", ColumnKind::Editable)
        .orderable(|d| d.of(AdminUser::last_name))
        .writable(&cell_writer!(AdminUser, last_name, admin_user::LAST_NAME)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|d| d.of(AdminUser::is_active))
        .writable(&CellWriter {
            target: "is_active",
            field: BooleanField,
            save: AdminUser::save_active
        }),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|d| d.of(AdminUser::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|d| d.of(AdminUser::updated_at))
        .read_only(),
);

pub const ADMIN_USERS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<AdminUser>(),
    menu: SectionMenu {
        tool: Some(1),
        ..SectionMenu::new("section.adminusers", "fas fa-users", "group.admincms")
    },
    columns: AdminUser::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("first_name", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin"],
};

list_columns!(
    Country,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Country::id))
        .read_only(),
    Column::new("name", "column.name", ColumnKind::Editable)
        .orderable(|direction| direction.of(Country::name))
        .writable(&cell_writer!(Country, name, country::NAME)),
    Column::new("iso_code", "column.isoCode", ColumnKind::Editable)
        .orderable(|direction| direction.of(Country::iso_code))
        .writable(&cell_writer!(Country, iso_code, UpperCase(country::ISO_CODE))),
    Column::new("vat", "column.vat", ColumnKind::Editable)
        .orderable(|direction| direction.of(Country::vat))
        .writable(&cell_writer!(Country, vat, country::VAT)),
    Column::new("eu", "column.eu", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Country::eu))
        .writable(&cell_writer!(Country, eu, BooleanField)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Country::is_active))
        .writable(&cell_writer!(Country, is_active, BooleanField)),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Country::updated_at))
        .read_only(),
);

pub const COUNTRIES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Country>(),
    menu: SectionMenu {
        tool: Some(4),
        ..SectionMenu::new("section.countries", "fas fa-folder", "group.admincms")
    },
    columns: Country::COLUMNS,
    search: &[
        SearchField {
            key: "name",
            label: "column.name",
            kind: FilterKind::Text,
            roles: &[],
        },
        SearchField {
            key: "iso_code",
            label: "column.code",
            kind: FilterKind::Text,
            roles: &[],
        },
    ],
    actions: Actions {
        delete: ActionAvailability::Disabled,
        ..Actions::DEFAULT
    },
    default_order: &[("name", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

list_columns!(
    State,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(State::id))
        .read_only(),
    Column::new("country", "column.country", ColumnKind::Relation).read_only(),
    Column::new("title", "column.title", ColumnKind::Editable)
        .orderable(|direction| direction.of(State::title))
        .writable(&cell_writer!(State, title, state::TITLE)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(State::is_active))
        .writable(&cell_writer!(State, is_active, BooleanField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(State::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(State::updated_at))
        .read_only(),
);

pub const STATES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<State>(),
    menu: SectionMenu {
        tool: Some(6),
        ..SectionMenu::new("section.states", "fas fa-flag", "group.admincms")
    },
    columns: State::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("title", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

list_columns!(
    Social,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Social::id))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Editable)
        .orderable(|direction| direction.of(Social::title))
        .writable(&cell_writer!(Social, title, social::TITLE)),
    Column::new("icon", "column.icon", ColumnKind::Editable)
        .orderable(|direction| direction.of(Social::icon))
        .writable(&cell_writer!(Social, icon, social::ICON)),
    Column::new("link", "column.link", ColumnKind::Editable)
        .orderable(|direction| direction.of(Social::link))
        .writable(&cell_writer!(Social, link, social::LINK)),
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

pub const SOCIALS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Social>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.socials", "fas fa-share-alt", "group.cms")
    },
    columns: Social::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

list_columns!(
    Metric,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Metric::id))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Editable)
        .class("w-2/12")
        .orderable(|direction| direction.of(MetricTranslation::title))
        .writable(&CellWriter {
            target: "title",
            field: metric::TITLE,
            save: Metric::save_primary_title
        }),
    Column::new("value", "column.value", ColumnKind::Editable)
        .class("w-1/12")
        .orderable(|direction| direction.of(Metric::value))
        .writable(&cell_writer!(Metric, value, metric::ValueField)),
    Column::new("unit", "column.unit", ColumnKind::Editable)
        .class("w-1/12")
        .orderable(|direction| direction.of(Metric::unit))
        .writable(&cell_writer!(Metric, unit, metric::UNIT)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Metric::sort))
        .writable(&cell_writer!(Metric, sort, SortField)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Metric::is_active))
        .writable(&cell_writer!(Metric, is_active, BooleanField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Metric::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Metric::updated_at))
        .read_only(),
);

/// PHP shows Metrics only nested under Pages in the sidebar (#227): until then the section has no menu entry.
pub const METRICS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Metric>(),
    menu: SectionMenu::new("section.metrics", "fas fa-sort-numeric-up", "group.cms"),
    columns: Metric::COLUMNS,
    search: &[],
    actions: Actions {
        copy: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("id", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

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

/// The website creates the subscriptions: the admin only lists and deletes them, as PHP.
pub const NEWSLETTERS: ListSection = ListSection {
    routes: SectionRoutes::list::<Newsletter>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: true,
            submodels: &[],
        },
        ..SectionMenu::new(
            "section.newsletters",
            "fas fa-envelope-open-text",
            "group.communications",
        )
    },
    columns: Newsletter::COLUMNS,
    search: &[],
    actions: Actions {
        create: ActionAvailability::Disabled,
        edit: ActionAvailability::Disabled,
        ..Actions::DEFAULT
    },
    default_order: &[("created_at", Direction::Desc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin"],
};

list_columns!(
    Tag,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Tag::id))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(TagTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(Tag::slug))
        .read_only(),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Tag::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Tag::updated_at))
        .read_only(),
);

pub const TAGS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Tag>(),
    menu: SectionMenu::new("section.tags", "fas fa-tag", "group.cms"),
    columns: Tag::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("id", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

list_columns!(
    Widget,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Widget::id))
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("code", "column.code", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Widget::code))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(WidgetTranslation::title))
        .read_only(),
    Column::new("date_start", "column.dateStart", ColumnKind::Date)
        .orderable(|direction| direction.nulls_lowest_date(Widget::date_start))
        .read_only(),
    Column::new("date_end", "column.dateEnd", ColumnKind::Date)
        .orderable(|direction| direction.nulls_lowest_date(Widget::date_end))
        .read_only(),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Widget::is_active))
        .writable(&cell_writer!(Widget, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Widget::sort))
        .writable(&cell_writer!(Widget, sort, SortField)),
);

/// PHP shows Widgets in the Cms group on the dashboard; create, copy and delete are `su` only.
pub const WIDGETS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Widget>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.widgets", "fas fa-gift", "group.cms")
    },
    columns: Widget::COLUMNS,
    search: &[
        SearchField {
            key: "code",
            label: "column.code",
            kind: FilterKind::Text,
            roles: &[],
        },
        SearchField {
            key: "title",
            label: "column.title",
            kind: FilterKind::Text,
            roles: &[],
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
            key: "is_active",
            label: "column.isActive",
            kind: FilterKind::Select(ACTIVE_OPTIONS),
            roles: &[],
        },
    ],
    actions: Actions {
        create: ActionAvailability::WithRoles(&["su"]),
        delete: ActionAvailability::WithRoles(&["su"]),
        copy: ActionAvailability::WithRoles(&["su"]),
        selectable: ActionAvailability::Disabled,
        ..Actions::DEFAULT
    },
    default_order: &[("id", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};
