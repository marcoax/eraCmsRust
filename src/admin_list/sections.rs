//! The section registry: each section's entry in the central list configuration, its menu and the URLs its routes
//! answer.

use laravel::prelude::{Router, route};

use super::{Actions, AdminList, Column, Direction, SearchField};
use crate::admin_form::AdminFormProcessor;
use crate::field_spec::FieldSpec;
use crate::http::handlers::admin::{lists, sections};
use crate::models::AdminUser;
use crate::models::media::AttachedMediaColumns;
use crate::routes::admin::sections::{register_form_routes, register_list_routes};

/// A section's entry in the central list configuration, as one `section.*` of eraCms PHP `config/eraCms/admin/list.php`.
pub struct ListSection {
    pub routes: SectionRoutes,
    pub menu: SectionMenu,
    pub columns: &'static [Column],
    /// PHP `field_searchable`, in the order the search bar shows them.
    pub search: &'static [SearchField],
    pub actions: Actions,
    /// The order when the Admin User chose none, as PHP `orderBy`; `id` always follows as the tie breaker.
    pub default_order: &'static [(&'static str, Direction)],
    /// The page sizes the list offers: any other asks for the default.
    pub page_sizes: &'static [u64],
    pub default_page_size: u64,
    /// The roles that may open the section, as PHP `roles`.
    pub roles: &'static [&'static str],
}

pub struct SectionMenu {
    pub visible: bool,
    pub title: &'static str,
    pub icon: &'static str,
    pub group: DashboardGroup,
    pub home: bool,
    pub top_bar: TopBar,
    /// The section's place in the Tool Menu, as PHP `menu.tool.order`; `None` keeps it out.
    pub tool: Option<u32>,
}

/// A Dashboard Group, declared once for all its sections, as an entry of `groups` in eraCms PHP
/// `config/eraCms/admin/list.php`.
#[derive(Clone, Copy)]
pub struct DashboardGroup {
    /// The translation key of the label.
    pub label: &'static str,
    /// Keeps the Sidebar Group closed until toggled, even on the page of one of its sections.
    pub start_closed: bool,
}

impl DashboardGroup {
    pub const fn new(label: &'static str) -> Self {
        Self {
            label,
            start_closed: false,
        }
    }

    pub const fn start_closed(self) -> Self {
        Self {
            start_closed: true,
            ..self
        }
    }
}

#[derive(Clone, Copy)]
pub struct Sections(pub &'static [&'static ListSection]);

impl Sections {
    pub fn find(self, key: &str) -> Option<&'static ListSection> {
        self.0.iter().copied().find(|s| s.routes.key == key)
    }
}

pub struct SectionRoutes {
    pub key: &'static str,
    pub model: &'static str,
    pub table: &'static str,
    pub list_url: fn() -> laravel::Result<String>,
    pub field_spec: fn() -> FieldSpec,
    pub form: Option<FormUrls>,
    /// The route parameter that names a record.
    pub(crate) parameter: &'static str,
    pub(crate) is_own_record: fn(&AdminUser, u64) -> bool,
    pub(crate) attached_media: AttachedMediaColumns,
    pub(crate) register: fn(&mut Router, &'static ListSection),
}

impl SectionRoutes {
    pub const fn list<S: AdminList>() -> Self {
        Self {
            key: S::SECTION,
            model: S::META.name,
            table: S::META.table,
            list_url: || route!(lists::index::<S>),
            form: None,
            parameter: S::PARAMETER,
            is_own_record: S::is_own_record,
            attached_media: AttachedMediaColumns::of::<S>(),
            register: register_list_routes::<S>,
            field_spec: S::field_spec,
        }
    }

    pub const fn with_form<S: AdminList + AdminFormProcessor>() -> Self {
        Self {
            form: Some(FormUrls {
                create: || route!(sections::create::<S>),
                edit: |id| route!(sections::edit::<S>, id),
            }),
            register: register_form_routes::<S>,
            ..Self::list::<S>()
        }
    }
}

pub struct FormUrls {
    pub create: fn() -> laravel::Result<String>,
    pub edit: fn(u64) -> laravel::Result<String>,
}

#[derive(Default)]
pub struct TopBar {
    pub show: bool,
    pub group: bool,
    pub submodels: &'static [&'static str],
}

impl SectionMenu {
    pub const fn new(title: &'static str, icon: &'static str, group: DashboardGroup) -> Self {
        Self {
            visible: true,
            title,
            icon,
            group,
            home: false,
            top_bar: TopBar {
                show: false,
                group: false,
                submodels: &[],
            },
            tool: None,
        }
    }
}
