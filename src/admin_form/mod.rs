//! The fields an Admin Section's form shows, declared next to its model and drawn by the generic `Admin/Edit` page.
//!
//! A field declares how it is shown, never how it is validated (the typed input of the model does that).

mod copy;
mod fields;
mod gallery;
mod media;
mod parent_tree;
mod processor;

use crate::field_spec::FieldSpec;
use laravel::db::Builder;
use laravel::model::{Column, Model};
use laravel::routing::RouteModel;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

pub use copy::copy_values;
pub use fields::{
    FieldKind, FormField, FormTab, FormWarning, RelationOption, SORT_CLASS, WHOLE_ROW, coordinates, load_maps_key,
    shown,
};
pub use gallery::{Galleries, GalleryTab, PUBLISHERS, delete_with_gallery, galleries, gallery_tab, upload_limits};
pub use media::{Cropper, ImageCrop, MediaUpload, SQUARE_CROPPER, StoredFile, image_crop, media_upload, media_uploads};
pub(crate) use parent_tree::parent_tree_with;
pub use parent_tree::{TreeOption, flat_options, parent_tree};
pub use processor::{AdminFormProcessor, FormTexts, PreparedSave, TranslatedRecord, submitted_media_claims};

use crate::models::{AdminUser, Translated, translated};

/// `S::query()` for any section. `#[model]` generates `query` and `delete` on each struct, not on the `Model` trait, so
/// the defaults of `AdminSection` and `AdminList` call the framework's hidden `__query` and `__delete`, as they do.
pub(crate) fn model_query<S: AdminSection>() -> Builder<S> {
    laravel::model::__query()
}

/// What every Admin Section supplies, with or without a form: its name, its list, the title of a record and how a
/// record is deleted, with its own domain rules.
pub trait AdminSection: Model<Key = u64> + RouteModel {
    /// Names its upload routes and its media folder, and its Label `section.<SECTION>`.
    const SECTION: &'static str;
    /// The section's name in the page title if its Label is missing from both catalogs.
    const PAGE_TITLE: &'static str;
    /// Every column that refers to an Attached Media, whether the form shows it or not: no record of any section can
    /// attach a media one of them refers to. Each has the name of its field.
    const ATTACHED_MEDIA: &'static [Column<Self, Option<u64>>] = &[];

    /// `Some(Translated::RECORD)` when the title is translated.
    const TRANSLATION: Option<Translated<Self>> = None;

    fn id(&self) -> u64;

    /// The record with what `title` reads loaded.
    fn find_with_title(id: u64) -> impl Future<Output = laravel::Result<Self>> + Send {
        let query = model_query::<Self>();
        match Self::TRANSLATION {
            Some(translation) => (translation.load)(query),
            None => query,
        }
        .find_or_fail(id)
    }

    /// The record's name, in the Primary Locale when translated: `find_with_title` loads it. A section without
    /// `TRANSLATION` writes it.
    fn title(&self) -> &str {
        (const { translated(Self::TRANSLATION) }.title)(self)
    }

    /// Deletes the record for `actor`, who may already do it: a section whose deletion waits for a lock checks again.
    fn delete_record(self, _actor: &AdminUser) -> impl Future<Output = laravel::Result<()>> + Send {
        laravel::model::__delete(self)
    }

    /// The Label of the notice for a deletion the section's rules refuse, given the refusal.
    fn refused_deletion(_error: &laravel::Error) -> Option<&'static str> {
        None
    }

    fn authorize_targets(_user: &AdminUser, _ids: &[u64]) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Whether the record `id` is the Admin User's own, which they may open and save in the form without the section's
    /// roles.
    fn is_own_record(_user: &AdminUser, _id: u64) -> bool {
        false
    }

    fn field_spec() -> FieldSpec {
        FieldSpec::new(Self::SECTION)
    }
}

/// What an Admin Section with a form supplies to the one Create and Edit flow of `handlers::admin::sections`: its form
/// declaration and its typed input; how it saves one is its `AdminFormProcessor`.
///
/// The same input shows a new record (`Default`) and a saved one (`From<&Self>`).
pub trait AdminForm: AdminSection {
    type Input: ValidatesRequest + DeserializeOwned + Send + Sync + Serialize + Default + for<'a> From<&'a Self>;

    /// The fields a Copy leaves as on a new record, such as a unique key.
    const NOT_COPIED: &'static [&'static str] = &[];
    /// The relations of several records a Copy takes along: the others start empty.
    const COPIED_RELATIONS: &'static [&'static str] = &[];

    /// The fields of a new record, or of the saved `record`.
    fn fields(record: Option<&Self>, actor: &AdminUser)
    -> impl Future<Output = laravel::Result<Vec<FormField>>> + Send;

    /// The values the input alone does not give, such as translated text, relations and what a new record starts from
    /// when it is not the input's `Default`. They win over the input's.
    fn extra_values(_record: Option<&Self>) -> impl Future<Output = laravel::Result<Map<String, Value>>> + Send {
        async { Ok(Map::new()) }
    }

    /// The record's page on the website, for the form's preview.
    fn page_url(&self) -> impl Future<Output = laravel::Result<Option<String>>> + Send {
        async { Ok(None) }
    }

    /// Warnings the form shows above its fields for a saved record.
    fn warnings(&self) -> impl Future<Output = laravel::Result<Vec<FormWarning>>> + Send {
        async { Ok(Vec::new()) }
    }
}

/// What the page's modal draws to create, edit or copy a record in place, in the same field declarations as the `Admin/Edit` page.
#[derive(Serialize)]
pub struct ModalForm {
    pub fields: Vec<FormField>,
    pub values: Value,
    /// The Website Locales, the Primary Locale first.
    pub locales: Vec<String>,
}

/// The values the form of a new record, or of the saved `record`, starts from.
pub async fn form_values<S: AdminForm>(record: Option<&S>) -> laravel::Result<Value> {
    let input = record.map(S::Input::from).unwrap_or_default();
    let mut values = serde_json::to_value(input)?;
    for (key, value) in S::extra_values(record).await? {
        values[key] = value;
    }

    Ok(values)
}
