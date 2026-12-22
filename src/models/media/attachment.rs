//! Attached Media across the Admin Sections: whether a record may refer to a media, asked once for every section that
//! declares its columns in `AdminSection::ATTACHED_MEDIA`.

use std::pin::Pin;

use laravel::db;
use laravel::validation::{Field, InvalidInput, RuleError, ValidationRule};

use super::Media;
use crate::admin_form::{AdminSection, model_query};
use crate::admin_list::Sections;

type Answer<T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send>>;
/// Each media column of a record with the media it refers to.
type AttachedIds = Vec<(&'static str, Option<u64>)>;

/// The `ATTACHED_MEDIA` of a section as the registry carries them, without the model's type.
pub(crate) struct AttachedMediaColumns {
    /// The columns of the record, or empty ones when there is none yet.
    attached_to: fn(Option<u64>) -> Answer<AttachedIds>,
    /// Whether a record of the section, other than `except`, refers to the media.
    refers_to: fn(u64, Option<u64>) -> Answer<bool>,
}

impl AttachedMediaColumns {
    pub(crate) const fn of<S: AdminSection>() -> Self {
        Self {
            attached_to: |record| Box::pin(attached_to::<S>(record)),
            refers_to: |media, except| Box::pin(refers_to::<S>(media, except)),
        }
    }
}

async fn attached_to<S: AdminSection>(record: Option<u64>) -> laravel::Result<AttachedIds> {
    let record = match record {
        Some(id) if !S::ATTACHED_MEDIA.is_empty() => model_query::<S>().find(id).await?,
        _ => None,
    };

    Ok(S::ATTACHED_MEDIA
        .iter()
        .map(|column| (column.name(), record.as_ref().and_then(|record| *column.get(record))))
        .collect())
}

async fn refers_to<S: AdminSection>(media: u64, except: Option<u64>) -> laravel::Result<bool> {
    for column in S::ATTACHED_MEDIA {
        let owners = model_query::<S>().filter(column.eq(media)).get().await?;
        if owners.iter().any(|owner| Some(owner.id()) != except) {
            return Ok(true);
        }
    }

    Ok(false)
}

fn attached_in(attached: &AttachedIds, section: &str, key: &str) -> Option<u64> {
    attached
        .iter()
        .find(|(column, _)| *column == key)
        .unwrap_or_else(|| panic!("{key} is missing from ATTACHED_MEDIA of {section}"))
        .1
}

/// PostgreSQL refuses to compare an id above the range of its column.
fn storable(id: u64) -> bool {
    i64::try_from(id).is_ok()
}

/// Why the field `key` cannot newly refer to the media, or `None` when it can. A field without an upload of its own,
/// such as a crop, takes no media from a request.
async fn refusal(
    registry: &Sections,
    section: &str,
    record: Option<u64>,
    key: &str,
    id: u64,
) -> laravel::Result<Option<&'static str>> {
    let own = registry
        .find(section)
        .unwrap_or_else(|| panic!("{section} is not a registered section"));
    let Some(upload) = (own.routes.field_spec)().get(key) else {
        return Ok(Some("media.taken"));
    };
    let media = match storable(id) {
        true => Media::find(id).await?,
        false => None,
    };
    let Some(media) = media.filter(|media| media.collection_name == upload.collection) else {
        return Ok(Some("media.missing"));
    };
    for other in registry.0 {
        // Records of two sections can have the same id.
        let except = record.filter(|_| other.routes.key == section);
        if (other.routes.attached_media.refers_to)(id, except).await? {
            return Ok(Some("media.taken"));
        }
    }

    Ok((!upload.accepts(&media)).then_some("media.incompatible"))
}

/// The media a form submits for an upload field: the one the record already has, or a free one the field accepts.
/// `claim_media` asks again when the record is saved.
pub(crate) struct AttachableMedia {
    pub section: &'static str,
    pub record: Option<u64>,
}

impl ValidationRule for AttachableMedia {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let submitted = field.value.and_then(|value| {
            value
                .as_number()
                .and_then(|number| number.as_u64())
                .or_else(|| value.as_str()?.parse().ok())
        });
        let Some(id) = submitted else {
            return Ok(());
        };
        let registry = laravel::resolve::<Sections>().await?;
        let own = registry
            .find(self.section)
            .unwrap_or_else(|| panic!("{} is not a registered section", self.section));
        let attached = (own.routes.attached_media.attached_to)(self.record).await?;
        if attached_in(&attached, self.section, field.name) == Some(id) {
            return Ok(());
        }

        match refusal(&registry, self.section, self.record, field.name, id).await? {
            Some(message) => Err(field.reject(message)),
            None => Ok(()),
        }
    }
}

/// Checks the media a record of `S` is about to refer to, with the saves that want the same ones locked out until the
/// transaction ends: call it in the transaction that saves the record, before any read of it.
///
/// `claims` gives every column of `ATTACHED_MEDIA`. The media a column already has is always kept, even if today's limits
/// refuse it or another record refers to it too.
pub async fn claim_media<S: AdminSection>(
    record: Option<u64>,
    claims: &[(&'static str, Option<u64>)],
) -> laravel::Result<()> {
    let mut wanted: Vec<u64> = claims
        .iter()
        .filter_map(|(_, id)| *id)
        .filter(|id| storable(*id))
        .collect();
    wanted.sort_unstable();
    wanted.dedup();
    for id in &wanted {
        // Locks the row on PostgreSQL and takes the write lock on SQLite, which has no `FOR UPDATE`. In order of id, so
        // two saves never wait for each other.
        db::query!("UPDATE media SET size = size WHERE id = {id}")
            .update()
            .await?;
    }

    let registry = laravel::resolve::<Sections>().await?;
    let attached = attached_to::<S>(record).await?;
    for (column, _) in &attached {
        assert!(
            claims.iter().any(|(key, _)| key == column),
            "{column} of {} is saved without a claim",
            S::SECTION
        );
    }

    let mut errors = InvalidInput::new();
    for (position, (key, id)) in claims.iter().enumerate() {
        let Some(id) = *id else { continue };
        if attached_in(&attached, S::SECTION, key) == Some(id) {
            continue;
        }
        let claimed_twice = claims
            .iter()
            .enumerate()
            .any(|(other, (_, claimed))| other != position && *claimed == Some(id));
        let refused = if claimed_twice {
            Some("media.taken")
        } else {
            refusal(&registry, S::SECTION, record, key, id).await?
        };
        if let Some(message) = refused {
            errors.add(*key, message);
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}
