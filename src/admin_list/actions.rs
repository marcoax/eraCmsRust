//! Section actions: which ones a section offers and which Admin Users may take them.

use laravel::errors::Status;

use super::ListSection;
use crate::models::AdminUser;

/// The query parameter that names the record a Copy starts from.
pub const COPY_SOURCE: &str = "copy_from";

/// The row and list actions of a section. `view` is drawn as configured but stays disabled until it exists, and so does
/// `copy` in a section whose `forms` open no Copy.
pub struct Actions {
    /// Storing asks for edit access, unless creation requires a section role even for `su`.
    pub store_requires_section_role: bool,
    pub edit: ActionAvailability,
    pub create: ActionAvailability,
    pub placeholder_content: ActionAvailability,
    pub impersonate: ActionAvailability,
    pub delete: ActionAvailability,
    pub selectable: ActionAvailability,
    pub export: ActionAvailability,
    pub copy: ActionAvailability,
    pub view: ActionAvailability,
    /// How the list opens the section's form.
    pub forms: FormViews,
    /// The galleries of the edit form's Media tab.
    pub media_tab: MediaTab,
}

/// How the list opens a form on an ordinary click. Its address always answers the page to a direct visit.
#[derive(Clone, Copy, PartialEq)]
pub enum FormView {
    Page,
    Modal,
}

/// The view of each action that opens the form.
#[derive(Clone, Copy)]
pub struct FormViews {
    pub create: FormView,
    pub edit: FormView,
    /// `None` while the section cannot be copied: its `copy` button stays disabled and a direct request is refused.
    pub copy: Option<FormView>,
}

impl FormViews {
    pub const PAGES: Self = Self {
        create: FormView::Page,
        edit: FormView::Page,
        copy: None,
    };

    pub const MODALS: Self = Self {
        create: FormView::Modal,
        edit: FormView::Modal,
        copy: Some(FormView::Modal),
    };
}

/// What a section's Media tab holds; without images or documents the section has no tab.
#[derive(Clone, Copy)]
pub struct MediaTab {
    pub images: bool,
    pub documents: bool,
    /// Whether an upload takes a category and the lists can be filtered by it.
    pub categories: bool,
}

impl MediaTab {
    pub const NONE: Self = Self {
        images: false,
        documents: false,
        categories: false,
    };

    pub fn is_shown(&self) -> bool {
        self.images || self.documents
    }
}

impl Actions {
    pub const DEFAULT: Self = Self {
        store_requires_section_role: false,
        edit: ActionAvailability::Enabled,
        create: ActionAvailability::Enabled,
        delete: ActionAvailability::Enabled,
        selectable: ActionAvailability::Enabled,
        placeholder_content: ActionAvailability::Disabled,
        impersonate: ActionAvailability::Disabled,
        export: ActionAvailability::Disabled,
        copy: ActionAvailability::Disabled,
        view: ActionAvailability::Disabled,
        forms: FormViews::PAGES,
        media_tab: MediaTab::NONE,
    };
}

pub enum ActionAvailability {
    Disabled,
    Enabled,
    WithRoles(&'static [&'static str]),
}

impl ActionAvailability {
    /// `su` may do any configured action.
    pub fn allows(&self, admin_user: &AdminUser) -> bool {
        match self {
            Self::Disabled => false,
            Self::Enabled => true,
            Self::WithRoles(roles) => admin_user.is_su() || admin_user.has_role(roles),
        }
    }
}

/// The access a route of an Admin Section asks for.
#[derive(Clone, Copy)]
pub enum SectionAccess {
    List,
    /// Open the new record form.
    Create,
    /// Open the new record form with the values of another record.
    Copy,
    /// Save a new record.
    Store,
    /// Open the edit form or save changes to an existing record.
    Edit,
    /// Save an inline edit from the list.
    ListEdit,
    Delete,
    DeleteSelection,
    /// Download the list.
    Export,
}

/// A request the roles of an Admin User do not allow.
#[derive(Debug, thiserror::Error, Status)]
pub enum AccessRefused {
    #[error("Forbidden")]
    #[status(403)]
    Forbidden,
    /// A page or a form of a section closed to them. `src/app.rs` sends them to the dashboard.
    #[error("The section is closed to this Admin User.")]
    #[status(403)]
    SectionClosed,
}

impl ListSection {
    /// Refuses an Admin User whose roles do not allow `access`, to the record `id` when the request names one. A
    /// refused page goes back to the dashboard and a refused list write answers 403.
    pub fn authorize(&self, user: &AdminUser, access: SectionAccess, id: Option<u64>) -> Result<(), AccessRefused> {
        let allowed = match access {
            SectionAccess::List => self.is_open_to(user),
            SectionAccess::Create => self.can_create(user),
            SectionAccess::Copy => self.can_copy(user),
            SectionAccess::Store => {
                self.actions.create.allows(user)
                    && if self.actions.store_requires_section_role {
                        self.is_open_to(user)
                    } else {
                        self.is_editable_by(user)
                    }
            }
            SectionAccess::Edit => id.map_or_else(|| self.can_edit(user), |id| self.can_edit_record(user, id)),
            SectionAccess::ListEdit => self.can_edit(user),
            SectionAccess::Delete => self.can_delete(user),
            SectionAccess::DeleteSelection => self.is_selectable_by(user),
            SectionAccess::Export => self.can_export(user),
        };
        if allowed {
            return Ok(());
        }
        let is_list_write = matches!(
            access,
            SectionAccess::ListEdit | SectionAccess::Delete | SectionAccess::DeleteSelection
        );
        Err(if is_list_write || self.is_open_to(user) {
            AccessRefused::Forbidden
        } else {
            AccessRefused::SectionClosed
        })
    }

    /// Whether the Admin User holds one of the section's roles: the menu, the list, the new record form and deletion
    /// ask this.
    pub fn is_open_to(&self, admin_user: &AdminUser) -> bool {
        allows(self.roles, admin_user)
    }
    pub fn is_visible_to(&self, user: &AdminUser) -> bool {
        self.menu.visible && self.is_open_to(user)
    }
    /// `su` passes the section role check for editing. The action must still be allowed.
    pub fn is_editable_by(&self, admin_user: &AdminUser) -> bool {
        admin_user.is_su() || self.is_open_to(admin_user)
    }

    pub fn can_create(&self, user: &AdminUser) -> bool {
        self.routes.form.is_some() && self.is_open_to(user) && self.actions.create.allows(user)
    }

    pub fn create_url(&self, user: &AdminUser) -> laravel::Result<Option<String>> {
        self.routes
            .form
            .as_ref()
            .filter(|_| self.can_create(user))
            .map(|form| (form.create)())
            .transpose()
    }

    /// Whether the Admin User may start a new record from another one, from the list or with a direct request.
    pub fn can_copy(&self, user: &AdminUser) -> bool {
        self.actions.forms.copy.is_some() && self.can_create(user) && self.actions.copy.allows(user)
    }

    /// The new record form with the values of the record `id`.
    pub fn copy_url(&self, user: &AdminUser, id: u64) -> laravel::Result<Option<String>> {
        Ok(self
            .create_url(user)?
            .filter(|_| self.can_copy(user))
            .map(|url| format!("{url}?{COPY_SOURCE}={id}")))
    }

    pub fn edit_url(&self, user: &AdminUser, id: u64) -> laravel::Result<Option<String>> {
        self.routes
            .form
            .as_ref()
            .filter(|_| self.can_edit_record(user, id))
            .map(|form| (form.edit)(id))
            .transpose()
    }

    pub fn can_edit(&self, user: &AdminUser) -> bool {
        self.is_editable_by(user) && self.actions.edit.allows(user)
    }

    /// Whether the Admin User may open and save the record `id` in the form: their own needs no section role. Inline
    /// edits ask `can_edit` instead.
    pub fn can_edit_record(&self, user: &AdminUser, id: u64) -> bool {
        self.can_edit(user) || ((self.routes.is_own_record)(user, id) && self.actions.edit.allows(user))
    }

    pub fn can_delete(&self, user: &AdminUser) -> bool {
        self.is_open_to(user) && self.actions.delete.allows(user)
    }

    /// Whether the Admin User may impersonate from this section; `AdminList::impersonation_url` then decides each row.
    pub fn can_impersonate(&self, user: &AdminUser) -> bool {
        self.is_open_to(user) && self.actions.impersonate.allows(user)
    }

    /// Whether the Admin User may download the list, which needs the columns of `AdminList::EXPORT_COLUMNS`.
    pub fn can_export(&self, user: &AdminUser) -> bool {
        self.routes.has_export_columns && self.is_open_to(user) && self.actions.export.allows(user)
    }

    pub(crate) fn can_generate_placeholder_content(&self, user: &AdminUser) -> bool {
        laravel::config()
            .section::<crate::config::placeholder_content::PlaceholderContent>()
            .enabled
            && self.can_create(user)
            && self.actions.placeholder_content.allows(user)
    }

    /// Selection only feeds the bulk delete.
    pub fn is_selectable_by(&self, admin_user: &AdminUser) -> bool {
        self.can_delete(admin_user) && self.actions.selectable.allows(admin_user)
    }
}

/// No roles is open to every Admin User, and `su` gets no exception.
pub(super) fn allows(roles: &[&str], admin_user: &AdminUser) -> bool {
    roles.is_empty() || admin_user.has_role(roles)
}
