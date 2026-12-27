use laravel::db;
use laravel::http::Request;

use super::AdminForm;
use crate::models::{AdminUser, claim_media};

/// The save shared by Create and Edit, as eraCms PHP `AdminFormFieldsProcessor`: prepare the values once, then claim
/// the Attached Media and write the record and what depends on it in one transaction. The section supplies the typed
/// steps.
///
/// An operation with its own transaction, such as one that takes a lock and retries, calls `prepare` before opening it
/// and `write_new` or `write_changes` inside. Each attempt has to load the record it changes.
pub trait AdminFormProcessor: AdminForm {
    /// What the form saves, checked and transformed. Attempts borrow it, so none can consume it.
    type Prepared: Send + Sync;

    /// Turns the validated input into the values to save in a new record, or in the saved `record`. It runs outside the
    /// transaction and only once: what a rollback cannot undo belongs here, or after the commit.
    fn prepare(
        record: Option<&Self>,
        input: Self::Input,
        actor: &AdminUser,
    ) -> impl Future<Output = laravel::Result<Self::Prepared>> + Send;

    /// The media the save leaves each column of `ATTACHED_MEDIA` with: every column once, `None` for one without. A
    /// section with no such column leaves this out.
    fn media_claims(_values: &Self::Prepared) -> Vec<(&'static str, Option<u64>)> {
        Vec::new()
    }

    fn insert(values: &Self::Prepared) -> impl Future<Output = laravel::Result<Self>> + Send;

    fn change(&mut self, values: &Self::Prepared) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Writes what refers to the saved record, such as its translations and relations.
    fn write_dependents(&self, _values: &Self::Prepared) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Writes a new record and its dependents in the caller's transaction.
    fn write_new(values: &Self::Prepared) -> impl Future<Output = laravel::Result<Self>> + Send {
        async {
            claim_media::<Self>(None, &Self::media_claims(values)).await?;
            let record = Self::insert(values).await?;
            record.write_dependents(values).await?;
            Ok(record)
        }
    }

    /// Writes the changed record and its dependents in the caller's transaction.
    fn write_changes(&mut self, values: &Self::Prepared) -> impl Future<Output = laravel::Result<()>> + Send {
        async {
            claim_media::<Self>(Some(self.id()), &Self::media_claims(values)).await?;
            self.change(values).await?;
            self.write_dependents(values).await
        }
    }

    /// Saves a new record, its dependent writes in the same transaction.
    fn create_record(input: Self::Input, actor: &AdminUser) -> impl Future<Output = laravel::Result<Self>> + Send {
        async {
            let values = Self::prepare(None, input, actor).await?;
            db::transaction(async |_| Self::write_new(&values).await).await
        }
    }

    /// Saves the record, its dependent writes in the same transaction.
    fn update_record(
        mut self,
        input: Self::Input,
        actor: &AdminUser,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            let values = Self::prepare(Some(&self), input, actor).await?;
            db::transaction(async |_| self.write_changes(&values).await).await
        }
    }

    /// Saves the record from the edit form that `request` submitted. A section supplies its own only when the save also
    /// changes the session of the Admin User who saves.
    fn update_from_request(
        self,
        input: Self::Input,
        actor: &AdminUser,
        _request: &Request,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        self.update_record(input, actor)
    }
}
