//! The central list configuration of every Admin Section, ported from eraCms PHP `config/eraCms/admin/list.php`
//! (`section.*`) and `config/eraCms/admin/option.php`. A new Admin Section adds an entry here, not a list page.

use crate::admin_list::{
    ActionAvailability, Actions, DashboardGroup, Direction, ListColumns, ListSection, MediaTab, SectionMenu,
    SectionRoutes, TopBar,
};
use crate::models::{
    AdminUser, Article, Category, Contact, Country, Domain, Example, Faq, HpSlider, Metric, News, Newsletter, Product,
    Project, Role, Setting, Social, State, Tag, Widget,
};

/// PHP `item_per_pages`.
const DEFAULT_PAGE_SIZE: u64 = 25;
const PAGE_SIZES: &[u64] = &[5, 25, 50, 100, 250, 500];

pub const ADMIN_CMS_GROUP: DashboardGroup = DashboardGroup::new("group.admincms");
pub const CMS_GROUP: DashboardGroup = DashboardGroup::new("group.cms");
pub const SHOP_GROUP: DashboardGroup = DashboardGroup::new("group.shop");
pub const EXAMPLE_GROUP: DashboardGroup = DashboardGroup::new("group.example");
pub const COMMUNICATIONS_GROUP: DashboardGroup = DashboardGroup::new("group.communications").start_closed();

pub const SECTIONS: &[&ListSection] = &[
    &ARTICLES,
    &CONTACTS,
    &NEWSLETTERS,
    &DOMAINS,
    &SETTINGS,
    &ROLES,
    &ADMIN_USERS,
    &COUNTRIES,
    &STATES,
    &SOCIALS,
    &METRICS,
    &TAGS,
    &NEWS,
    &FAQS,
    &WIDGETS,
    &HP_SLIDERS,
    &PROJECTS,
    &CATEGORIES,
    &PRODUCTS,
    &EXAMPLES,
];

/// The order above is the order of the sidebar and of the dashboard, where Example closes both.
const _: () = assert!(
    same(SECTIONS[SECTIONS.len() - 1].routes.model, EXAMPLES.routes.model),
    "Example must stay the last section"
);

/// A section cannot select the filters of another model.
const _: () = {
    let mut section = 0;
    while section < SECTIONS.len() {
        let ListSection { routes, search, .. } = SECTIONS[section];
        let mut field = 0;
        while field < search.len() {
            assert!(same(search[field].model(), routes.model), "A filter of another model");
            field += 1;
        }
        section += 1;
    }
};

pub const ARTICLES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Article>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: true,
            submodels: &["hpsliders", "news", "tags", "socials", "metrics", "faqs"],
        },
        ..SectionMenu::new("section.articles", "fas fa-newspaper", CMS_GROUP)
    },
    columns: Article::COLUMNS,
    search: Article::FILTERS,
    actions: Actions {
        placeholder_content: ActionAvailability::WithRoles(&["su", "admin"]),
        export: ActionAvailability::Enabled,
        copy: ActionAvailability::Enabled,
        media_tab: MediaTab {
            images: true,
            documents: true,
            categories: true,
        },
        ..Actions::DEFAULT
    },
    default_order: &[("sort", Direction::Asc), ("title", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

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
        ..SectionMenu::new("section.examples", "fas fa-graduation-cap", EXAMPLE_GROUP)
    },
    columns: Example::COLUMNS,
    search: Example::FILTERS,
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
        ..SectionMenu::new("section.domains", "fas fa-folder", ADMIN_CMS_GROUP)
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

pub const SETTINGS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Setting>(),
    menu: SectionMenu {
        tool: Some(2),
        ..SectionMenu::new("section.settings", "fas fa-wrench", ADMIN_CMS_GROUP)
    },
    columns: Setting::COLUMNS,
    search: Setting::FILTERS,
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
        ..SectionMenu::new("section.roles", "fas fa-graduation-cap", ADMIN_CMS_GROUP)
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

pub const ADMIN_USERS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<AdminUser>(),
    menu: SectionMenu {
        tool: Some(1),
        ..SectionMenu::new("section.adminusers", "fas fa-users", ADMIN_CMS_GROUP)
    },
    columns: AdminUser::COLUMNS,
    search: &[],
    actions: Actions {
        impersonate: ActionAvailability::WithRoles(&["su"]),
        ..Actions::DEFAULT
    },
    default_order: &[("first_name", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin"],
};

pub const COUNTRIES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Country>(),
    menu: SectionMenu {
        tool: Some(4),
        ..SectionMenu::new("section.countries", "fas fa-folder", ADMIN_CMS_GROUP)
    },
    columns: Country::COLUMNS,
    search: Country::FILTERS,
    actions: Actions {
        delete: ActionAvailability::Disabled,
        ..Actions::DEFAULT
    },
    default_order: &[("name", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

/// Out of the Tool Menu for now, as in PHP: the section stays reachable by its address.
pub const STATES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<State>(),
    menu: SectionMenu::new("section.states", "fas fa-flag", ADMIN_CMS_GROUP),
    columns: State::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("title", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su"],
};

pub const SOCIALS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Social>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.socials", "fas fa-share-alt", CMS_GROUP)
    },
    columns: Social::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

/// PHP shows Metrics only nested under Pages in the sidebar (#227): until then the section has no menu entry.
pub const METRICS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Metric>(),
    menu: SectionMenu::new("section.metrics", "fas fa-sort-numeric-up", CMS_GROUP),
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

/// The website creates the requests: the admin only marks them as read, as PHP. `edit` opens that inline switch alone,
/// as the section has no form.
pub const CONTACTS: ListSection = ListSection {
    routes: SectionRoutes::list::<Contact>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: true,
            submodels: &[],
        },
        ..SectionMenu::new("section.contacts", "fas fa-envelope", COMMUNICATIONS_GROUP)
    },
    columns: Contact::COLUMNS,
    search: &[],
    actions: Actions {
        create: ActionAvailability::Disabled,
        delete: ActionAvailability::Disabled,
        ..Actions::DEFAULT
    },
    default_order: &[("id", Direction::Desc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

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
        ..SectionMenu::new("section.newsletters", "fas fa-envelope-open-text", COMMUNICATIONS_GROUP)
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

pub const TAGS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Tag>(),
    menu: SectionMenu::new("section.tags", "fas fa-tag", CMS_GROUP),
    columns: Tag::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("id", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

pub const NEWS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<News>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.news", "fas fa-bullhorn", CMS_GROUP)
    },
    columns: News::COLUMNS,
    search: News::FILTERS,
    actions: Actions {
        export: ActionAvailability::Enabled,
        copy: ActionAvailability::Enabled,
        media_tab: MediaTab {
            images: true,
            documents: false,
            categories: false,
        },
        ..Actions::DEFAULT
    },
    default_order: &[("published_at", Direction::Desc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

/// PHP gives this section no roles: every Admin User opens it.
pub const FAQS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Faq>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.faqs", "fas fa-question", CMS_GROUP)
    },
    columns: Faq::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &[],
};

/// PHP shows Widgets in the Cms group on the dashboard; create, copy and delete are `su` only.
pub const WIDGETS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Widget>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.widgets", "fas fa-gift", CMS_GROUP)
    },
    columns: Widget::COLUMNS,
    search: Widget::FILTERS,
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

pub(crate) const fn same(first: &str, second: &str) -> bool {
    let (first, second) = (first.as_bytes(), second.as_bytes());
    if first.len() != second.len() {
        return false;
    }
    let mut index = 0;
    while index < first.len() {
        if first[index] != second[index] {
            return false;
        }
        index += 1;
    }
    true
}
pub const HP_SLIDERS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<HpSlider>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.hpsliders", "fas fa-image", CMS_GROUP)
    },
    columns: HpSlider::COLUMNS,
    search: HpSlider::FILTERS,
    actions: Actions {
        copy: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

pub const PROJECTS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Project>(),
    menu: SectionMenu {
        home: true,
        top_bar: TopBar {
            show: true,
            group: false,
            submodels: &["categories"],
        },
        ..SectionMenu::new("section.projects", "fas fa-project-diagram", CMS_GROUP)
    },
    columns: Project::COLUMNS,
    search: &[],
    actions: Actions {
        media_tab: MediaTab {
            images: true,
            documents: true,
            categories: false,
        },
        ..Actions::DEFAULT
    },
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

/// Reached from the Projects and Products menu entries, as in PHP.
pub const CATEGORIES: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Category>(),
    menu: SectionMenu::new("section.categories", "fas fa-folder", SHOP_GROUP),
    columns: Category::COLUMNS,
    search: &[],
    actions: Actions::DEFAULT,
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};

/// eraCms PHP also lists Attributes (#209), Attribute Groups (#210) and Product Types (#211) under this entry.
/// Hidden from the menu and the dashboard until the store sections are complete (#381); its routes still answer.
pub const PRODUCTS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Product>(),
    menu: SectionMenu {
        visible: false,
        home: true,
        top_bar: TopBar {
            show: true,
            group: false,
            submodels: &["categories"],
        },
        ..SectionMenu::new("section.products", "fas fa-cube", SHOP_GROUP)
    },
    columns: Product::COLUMNS,
    search: &[],
    actions: Actions {
        export: ActionAvailability::Enabled,
        ..Actions::DEFAULT
    },
    default_order: &[("sort", Direction::Asc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin", "user"],
};
