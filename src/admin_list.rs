//! The one list every Admin Section is drawn with, as eraCms PHP `AdminList` and `AdminListData`: the section's entry
//! in the central list configuration (`config::admin_list`) decides its columns, filters and actions, and the section
//! supplies its typed query and filter mappings through `AdminList`.
//!
//! Requested sort and filter keys select only mappings declared by the section configuration.

use std::collections::HashMap;
use std::pin::Pin;

use laravel::db::{Builder, Decode, Order};
use laravel::http::QueryInput;
use laravel::model::Column as ModelColumn;
use laravel::prelude::{Router, route};
use laravel::time::{Dates, Timestamp, civil::Date};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::admin_fields::Field;
use crate::admin_form::{AdminForm, AdminSection};
use crate::config::media as presets;
use crate::http::handlers::admin::{lists, sections};
use crate::models::{AdminUser, IMAGES, Media};
use crate::routes::admin::sections::{register_form_routes, register_list_routes};

const DATE_FORMAT: &str = "%d/%m/%Y";
/// The timezone of the eraCms PHP admin, whose dates the list shows.
const TIME_ZONE: &str = "Europe/Rome";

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
    pub group: &'static str,
    pub home: bool,
    pub top_bar: TopBar,
    /// The section's place in the Tool Menu, as PHP `menu.tool.order`; `None` keeps it out.
    pub tool: Option<u32>,
}

#[derive(Clone, Copy)]
pub struct Sections(pub &'static [&'static ListSection]);

impl Sections {
    pub fn find(self, key: &str) -> Option<&'static ListSection> {
        self.0.iter().copied().find(|s| s.routes.key == key)
    }
}

pub type Suggestions = Pin<Box<dyn Future<Output = laravel::Result<Vec<Suggestion>>> + Send>>;
pub type CellSave = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;

pub struct SectionRoutes {
    pub key: &'static str,
    pub model: &'static str,
    pub table: &'static str,
    pub list_url: fn() -> laravel::Result<String>,
    pub form: Option<FormUrls>,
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
            register: register_list_routes::<S>,
        }
    }

    pub const fn with_form<S: AdminList + AdminForm>() -> Self {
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
}

impl SectionMenu {
    pub const fn new(title: &'static str, icon: &'static str, group: &'static str) -> Self {
        Self {
            visible: true,
            title,
            icon,
            group,
            home: false,
            top_bar: TopBar {
                show: false,
                group: false,
            },
            tool: None,
        }
    }
}

/// A list column, as an entry of PHP `field`.
pub struct Column {
    pub key: &'static str,
    /// The Label key of its header, translated by the page.
    pub label: &'static str,
    pub kind: ColumnKind,
    /// The record field an extension Column Kind shows, as PHP `field`.
    pub field: Option<&'static str>,
    pub class: Option<&'static str>,
    pub order_field: Option<fn(Direction) -> Order>,
    pub editable: bool,
    pub mobile: MobileRole,
    /// The roles that may see the column, as PHP `roles`; empty for all.
    pub roles: &'static [&'static str],
}

pub struct CellWriter<S, F: Field> {
    pub field: F,
    pub save: fn(S, F::Output) -> CellSave,
}

// Columns share a record type, but each writer keeps its own field's output type.
trait SaveCell<S>: Sync {
    fn save(&'static self, record: S, key: &'static str, value: Value) -> CellSave;
}

impl<S: Send + 'static, F: Field + Sync> SaveCell<S> for CellWriter<S, F> {
    fn save(&'static self, record: S, key: &'static str, value: Value) -> CellSave {
        Box::pin(async move {
            let parsed = self.field.parse(key, value).await?;
            (self.save)(record, parsed).await
        })
    }
}

pub struct ColumnBinding<S: 'static> {
    column: Column,
    writer: Option<&'static dyn SaveCell<S>>,
}

impl<S> ColumnBinding<S> {
    pub fn is_editable(&self) -> bool {
        self.writer.is_some()
    }

    pub async fn save(&self, record: S, value: Value) -> laravel::Result<()> {
        let Some(writer) = self.writer else {
            laravel::abort!(403);
        };
        writer.save(record, self.column.key, value).await
    }
}

/// A Column Kind: how a column draws its cell, each drawn by its component in the cell registry of the `Admin/List`
/// page.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Text,
    /// The title of a related record, `null` without one.
    Relation,
    Boolean,
    /// A text input saving the value from the list.
    Editable,
    /// A date in the admin's format.
    Date,
    /// The thumbnail of the record's image, linking to the file.
    Image,
    /// A swatch of the stored colour, with its value.
    Color,
    /// A read-only input with a copy button.
    Readonly,
    /// The section's own cell, the demo view of eraCms PHP.
    Custom,
}

impl ColumnKind {
    /// PHP draws these through a Blade view: here their cell carries the raw value with its field and model, and the
    /// page's registry draws it.
    pub fn is_extension(self) -> bool {
        matches!(self, Self::Readonly | Self::Custom)
    }
}

/// Where a column appears in the card a row becomes below 768px, as PHP `ListMobileRole`.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MobileRole {
    /// The thumbnail at the start of the card.
    Media,
    Title,
    Meta,
    Control,
    Hidden,
}

/// A filter of the search bar, as an entry of PHP `field_searchable`.
pub struct SearchField {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: FilterKind,
    /// The roles that may filter by it, as PHP `roles`; empty for all.
    pub roles: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub enum FilterKind {
    /// Rows whose value contains the text.
    Text,
    /// Rows whose value equals the number.
    Number,
    /// One of fixed options, whose labels are Label keys.
    Select(&'static [(&'static str, &'static str)]),
    /// One of the records the section offers through `AdminList::filter_options`.
    Relation,
    Suggest(fn(String) -> Suggestions),
    DateRange,
    Distinct,
}

/// PHP `actions`. `export` (#54), `copy` (#60) and `view` are drawn as configured but stay disabled until they exist.
pub struct Actions {
    /// PHP store checks edit access, except where creation requires a section role even for su.
    pub store_requires_section_role: bool,
    pub edit: ActionAvailability,
    pub create: ActionAvailability,
    pub placeholder_content: ActionAvailability,
    pub delete: ActionAvailability,
    pub selectable: ActionAvailability,
    pub export: ActionAvailability,
    pub copy: ActionAvailability,
    pub view: ActionAvailability,
}

impl Actions {
    pub const DEFAULT: Self = Self {
        store_requires_section_role: false,
        edit: ActionAvailability::Enabled,
        create: ActionAvailability::Enabled,
        delete: ActionAvailability::Enabled,
        selectable: ActionAvailability::Enabled,
        placeholder_content: ActionAvailability::Disabled,
        export: ActionAvailability::Disabled,
        copy: ActionAvailability::Disabled,
        view: ActionAvailability::Disabled,
    };
}

pub enum ActionAvailability {
    Disabled,
    Enabled,
    WithRoles(&'static [&'static str]),
}

impl ActionAvailability {
    /// As PHP `AdminAcl::action`: `su` may do any configured action.
    pub fn allows(&self, admin_user: &AdminUser) -> bool {
        match self {
            Self::Disabled => false,
            Self::Enabled => true,
            Self::WithRoles(roles) => admin_user.is_su() || admin_user.has_role(roles),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Asc,
    Desc,
}

#[derive(Serialize)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
}

#[derive(Serialize)]
pub struct Suggestion {
    pub value: u64,
    pub caption: String,
}

/// A value the list saves on a row, from an editable column.
pub enum ListChange {
    IsActive(bool),
    TopMenu(bool),
    Sort(i32),
    Value(Option<String>),
    Domain(Option<String>),
    Description(Option<String>),
    Name(Option<String>),
    DisplayName(Option<String>),
    Level(Option<i32>),
}

pub trait CellInput: laravel::validation::ValidatesRequest + DeserializeOwned + Send {
    type Change: Send;

    fn resolve(self) -> laravel::Result<(&'static str, Self::Change)>;
}

/// What an Admin Section supplies to the one list of `handlers::admin::lists`: its configuration entry and the typed
/// queries and values behind its keys.
pub trait AdminList: AdminSection {
    type CellInput: CellInput;

    /// The section's filters, as the query string carries them.
    type Filters: QueryInput + DeserializeOwned + Serialize + Send + Sync;

    /// What the cells of a page read beyond their own record, loaded once per page whatever its number of rows.
    type Page: Send + Sync;

    /// Every record the list may show, with what its cells read loaded.
    fn list_query(user: &AdminUser) -> Builder<Self>;

    /// Loads what the cells of `records`, one page of the list, share.
    fn list_page(records: &[Self]) -> impl Future<Output = laravel::Result<Self::Page>> + Send;

    fn custom_titles(_page: &Self::Page) -> &[String] {
        &[]
    }

    /// Narrows by the filter `key` of the configuration entry.
    fn filter(query: Builder<Self>, key: &str, filters: &Self::Filters) -> Builder<Self>;

    /// The relation options or the selected suggestion of filter `key`.
    fn filter_options(
        _key: &str,
        _page: &Self::Page,
        _filters: &Self::Filters,
    ) -> impl Future<Output = laravel::Result<Vec<FilterOption>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// The value of the column `key` in the record's row.
    fn cell(&self, key: &str, page: &Self::Page) -> laravel::Result<Value>;

    fn change(self, change: <Self::CellInput as CellInput>::Change)
    -> impl Future<Output = laravel::Result<()>> + Send;

    /// The selected records still there, in the order they can be deleted.
    fn selected(ids: &[u64]) -> impl Future<Output = laravel::Result<Vec<Self>>> + Send;
}

impl ListSection {
    /// Whether the Admin User holds one of the section's roles, as PHP `AdminAcl::canViewSection`: the menu, the list,
    /// the new record form and deletion ask this.
    pub fn is_open_to(&self, admin_user: &AdminUser) -> bool {
        allows(self.roles, admin_user)
    }

    /// As PHP `AdminEditRole`: saving and editing a record are also open to `su`.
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

    pub fn edit_url(&self, user: &AdminUser, id: u64) -> laravel::Result<Option<String>> {
        self.routes
            .form
            .as_ref()
            .filter(|_| self.can_edit(user))
            .map(|form| (form.edit)(id))
            .transpose()
    }

    pub fn can_edit(&self, user: &AdminUser) -> bool {
        self.is_editable_by(user) && self.actions.edit.allows(user)
    }

    pub fn can_delete(&self, user: &AdminUser) -> bool {
        self.is_open_to(user) && self.actions.delete.allows(user)
    }

    pub(crate) fn can_generate_placeholder_content(&self, user: &AdminUser) -> bool {
        laravel::config()
            .section::<crate::config::placeholder_content::PlaceholderContent>()
            .enabled
            && self.can_create(user)
            && self.actions.placeholder_content.allows(user)
    }

    pub fn column(&self, key: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.key == key)
    }

    /// The columns the Admin User may see, as PHP `AdminSectionConfig::columns`.
    pub fn columns_for(&self, admin_user: &AdminUser) -> Vec<&Column> {
        self.columns
            .iter()
            .filter(|column| allows(column.roles, admin_user))
            .collect()
    }

    /// The filters the Admin User may use, as PHP `AdminSectionConfig::searchableFields`.
    pub fn search_for(&self, admin_user: &AdminUser) -> Vec<&SearchField> {
        self.search
            .iter()
            .filter(|field| allows(field.roles, admin_user))
            .collect()
    }

    /// The order the Admin User asked for, keeping only the orderable columns its roles show and the first mention of
    /// each; a direction other than `desc` is ascending.
    pub fn sorts_for(&self, order_by: &[String], order_type: &[String], admin_user: &AdminUser) -> Vec<ListSort> {
        let columns = self.columns_for(admin_user);
        let mut sorts: Vec<ListSort> = Vec::new();

        for (index, key) in order_by.iter().enumerate() {
            let Some(column) = columns.iter().find(|column| column.key == key.as_str()) else {
                continue;
            };
            let Some(order_field) = column.order_field else {
                continue;
            };
            if sorts.iter().any(|sort| sort.key == column.key) {
                continue;
            }
            let direction = match order_type.get(index).map(String::as_str) {
                Some("desc") => Direction::Desc,
                _ => Direction::Asc,
            };
            sorts.push(ListSort {
                key: column.key,
                order_field,
                direction,
            });
        }

        sorts
    }

    /// Whether the Admin User may save the column `key` from the list.
    pub fn is_editable(&self, key: &str, admin_user: &AdminUser) -> bool {
        self.can_edit(admin_user)
            && self
                .column(key)
                .is_some_and(|column| column.editable && allows(column.roles, admin_user))
    }

    /// As PHP `AdminList::isSelectable`: selection only feeds the bulk delete.
    pub fn is_selectable_by(&self, admin_user: &AdminUser) -> bool {
        self.can_delete(admin_user) && self.actions.selectable.allows(admin_user)
    }
}

/// A column the list is ordered by, as the query string asks.
pub struct ListSort {
    pub key: &'static str,
    pub order_field: fn(Direction) -> Order,
    pub direction: Direction,
}

/// PHP `cmsUserValidateRoles`: no roles is open to every Admin User, and `su` gets no exception.
fn allows(roles: &[&str], admin_user: &AdminUser) -> bool {
    roles.is_empty() || admin_user.has_role(roles)
}

impl Column {
    pub const fn new(key: &'static str, label: &'static str, kind: ColumnKind) -> Self {
        Self {
            key,
            label,
            kind,
            field: None,
            class: None,
            order_field: None,
            editable: matches!(kind, ColumnKind::Editable),
            mobile: MobileRole::default_for(key, kind),
            roles: &[],
        }
    }

    pub const fn orderable(self, order_field: fn(Direction) -> Order) -> Self {
        Self {
            order_field: Some(order_field),
            ..self
        }
    }

    pub const fn read_only<S>(self) -> ColumnBinding<S> {
        ColumnBinding {
            column: self,
            writer: None,
        }
    }

    pub const fn writable<S: Send + 'static, F: Field + Sync>(
        self,
        writer: &'static CellWriter<S, F>,
    ) -> ColumnBinding<S> {
        ColumnBinding {
            column: self,
            writer: Some(writer),
        }
    }

    /// PHP `editable` on a boolean: a switch saving from the list. A text cell saving from the list is
    /// `ColumnKind::Editable`.
    pub const fn editable(self) -> Self {
        assert!(
            matches!(self.kind, ColumnKind::Boolean),
            "Column::editable() draws a switch: use ColumnKind::Editable for a text input"
        );
        Self { editable: true, ..self }
    }

    /// The record field an extension Column Kind shows.
    pub const fn field(self, field: &'static str) -> Self {
        Self {
            field: Some(field),
            ..self
        }
    }

    pub const fn mobile(self, mobile: MobileRole) -> Self {
        Self { mobile, ..self }
    }

    pub const fn class(self, class: &'static str) -> Self {
        Self {
            class: Some(class),
            ..self
        }
    }

    pub const fn roles(self, roles: &'static [&'static str]) -> Self {
        Self { roles, ..self }
    }
}

impl MobileRole {
    /// PHP `ListMobileRole::forColumn` for a column without its own `mobile`.
    const fn default_for(key: &str, kind: ColumnKind) -> Self {
        match kind {
            ColumnKind::Image => Self::Media,
            ColumnKind::Boolean => Self::Control,
            _ if is(key, "title") || is(key, "name") => Self::Title,
            ColumnKind::Relation => Self::Meta,
            _ if is(key, "id") => Self::Meta,
            _ => Self::Hidden,
        }
    }
}

impl Direction {
    pub fn of<M, T: Decode>(self, column: ModelColumn<M, T>) -> Order {
        match self {
            Self::Asc => column.asc(),
            Self::Desc => column.desc(),
        }
    }
}

impl ListChange {
    pub fn column(&self) -> &'static str {
        match self {
            Self::IsActive(_) => "is_active",
            Self::TopMenu(_) => "top_menu",
            Self::Sort(_) => "sort",
            Self::Value(_) => "value",
            Self::Domain(_) => "domain",
            Self::Description(_) => "description",
            Self::Name(_) => "name",
            Self::DisplayName(_) => "display_name",
            Self::Level(_) => "level",
        }
    }
}

/// A date cell, in the admin's timezone.
pub fn date(timestamp: &Timestamp) -> laravel::Result<Value> {
    Ok(Value::from(timestamp.in_tz(TIME_ZONE)?.format(DATE_FORMAT).to_string()))
}

/// A date cell of a calendar date, empty without one.
pub fn calendar_date(date: Option<Date>) -> Value {
    date.map_or(Value::Null, |date| Value::from(date.strftime(DATE_FORMAT).to_string()))
}

/// The image cells of a page: the `admin` thumbnail the form shows and the file it links to, keyed by media id.
#[derive(Default)]
pub struct Thumbnails(HashMap<u64, Value>);

impl Thumbnails {
    /// Reads the images in one query, whatever the number of rows; an image whose thumbnail cannot be made has none.
    pub async fn of(media_ids: impl IntoIterator<Item = Option<u64>>) -> laravel::Result<Self> {
        let ids: Vec<u64> = media_ids.into_iter().flatten().collect();
        if ids.is_empty() {
            return Ok(Self::default());
        }
        let images = Media::query()
            .filter(Media::id.is_in(&ids) & Media::collection_name.eq(IMAGES))
            .get()
            .await?;

        let mut thumbnails = HashMap::new();
        for image in images {
            if let Some(thumbnail) = image.variant_url(presets::ADMIN).await {
                thumbnails.insert(image.id, json!({ "thumbnail": thumbnail, "url": image.url().await? }));
            }
        }

        Ok(Self(thumbnails))
    }

    /// The image cell of `media_id`, empty without an image.
    pub fn cell(&self, media_id: Option<u64>) -> Value {
        media_id.and_then(|id| self.0.get(&id)).cloned().unwrap_or(Value::Null)
    }
}

const fn is(key: &str, name: &str) -> bool {
    let (key, name) = (key.as_bytes(), name.as_bytes());
    if key.len() != name.len() {
        return false;
    }
    let mut index = 0;
    while index < key.len() {
        if key[index] != name[index] {
            return false;
        }
        index += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin_fields::BooleanField;
    use std::sync::{Arc, Mutex};

    #[tokio::test]
    async fn only_valid_cell_values_reach_the_writer() {
        type Record = Arc<Mutex<Vec<bool>>>;
        const ACTIVE: ColumnBinding<Record> =
            Column::new("is_active", "active", ColumnKind::Boolean).writable(&CellWriter {
                field: BooleanField,
                save: |record: Record, active| {
                    Box::pin(async move {
                        record.lock().unwrap().push(active);
                        Ok(())
                    })
                },
            });

        let record = Record::default();
        assert!(ACTIVE.save(record.clone(), json!("invalid")).await.is_err());
        ACTIVE.save(record.clone(), json!("false")).await.unwrap();
        assert_eq!(*record.lock().unwrap(), [false]);
    }
}
