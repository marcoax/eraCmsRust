use std::pin::Pin;

use laravel::db;
use laravel::http::Request;

use super::AdminForm;
use crate::models::{AdminUser, claim_media};

/// The save shared by Create and Edit, as eraCms PHP `AdminFormFieldsProcessor`: prepare the submission once, then
/// claim the Attached Media and write the record, its texts and what depends on it in one transaction. The section
/// supplies the typed steps.
///
/// An operation with its own transaction, such as one that takes a lock and retries, calls `prepare_save` before
/// opening it and `write_new` or `write_changes` inside. Each attempt has to load the record it changes.
pub trait AdminFormProcessor: AdminForm {
    /// The record's columns and relations as the form saves them, checked and transformed. Attempts borrow it, so none
    /// can consume it.
    type Prepared: Send + Sync;

    /// `Some(FormTexts::FORM)` when the section has translated texts. A section with `TRANSLATION` and without it fails
    /// `cargo build`.
    const TEXTS: Option<FormTexts<Self>> = None;

    /// Turns the validated input into the values to save in a new record, or in the saved `record`. It runs outside the
    /// transaction and only once: what a rollback cannot undo belongs here, or after the commit.
    fn prepare(
        record: Option<&Self>,
        input: Self::Input,
        actor: &AdminUser,
    ) -> impl Future<Output = laravel::Result<Self::Prepared>> + Send;

    /// The media the save claims for each column of `ATTACHED_MEDIA`, `None` for a column the input clears or omits. An
    /// omitted column must not be written.
    fn media_claims(input: &Self::Input) -> laravel::Result<Vec<(&'static str, Option<u64>)>> {
        submitted_media_claims::<Self>(input)
    }

    fn insert(values: &Self::Prepared) -> impl Future<Output = laravel::Result<Self>> + Send;

    fn change(&mut self, values: &Self::Prepared) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Writes what else refers to the saved record, such as its relations.
    fn write_dependents(&self, _values: &Self::Prepared) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }

    fn prepare_save(
        record: Option<&Self>,
        input: Self::Input,
        actor: &AdminUser,
    ) -> impl Future<Output = laravel::Result<PreparedSave<Self>>> + Send {
        Self::prepare_save_with(input, move |input| Self::prepare(record, input, actor))
    }

    /// `prepare_save` for an operation that builds `Prepared` itself, without a record or an Admin User at hand.
    fn prepare_save_with<F>(
        input: Self::Input,
        values: impl FnOnce(Self::Input) -> F + Send,
    ) -> impl Future<Output = laravel::Result<PreparedSave<Self>>> + Send
    where
        F: Future<Output = laravel::Result<Self::Prepared>> + Send,
    {
        const {
            assert!(
                Self::TRANSLATION.is_none() || Self::TEXTS.is_some(),
                "a section with `TRANSLATION` declares `AdminFormProcessor::TEXTS`"
            )
        }
        async move {
            let claims = Self::media_claims(&input)?;
            let texts = match Self::TEXTS {
                Some(texts) => Some((texts.read)(&input).await?),
                None => None,
            };
            let values = values(input).await?;
            Ok(PreparedSave { values, texts, claims })
        }
    }

    /// Writes a new record, its texts and its dependents in the caller's transaction.
    fn write_new(save: &PreparedSave<Self>) -> impl Future<Output = laravel::Result<Self>> + Send {
        async {
            claim_media::<Self>(None, &save.claims).await?;
            let record = Self::insert(&save.values).await?;
            if let Some(texts) = &save.texts {
                texts.save(&record).await?;
            }
            record.write_dependents(&save.values).await?;
            Ok(record)
        }
    }

    /// Writes the changed record, its texts and its dependents in the caller's transaction.
    fn write_changes(&mut self, save: &PreparedSave<Self>) -> impl Future<Output = laravel::Result<()>> + Send {
        async {
            claim_media::<Self>(Some(self.id()), &save.claims).await?;
            self.change(&save.values).await?;
            if let Some(texts) = &save.texts {
                texts.save(self).await?;
            }
            self.write_dependents(&save.values).await
        }
    }

    /// Saves a new record, its dependent writes in the same transaction.
    fn create_record(input: Self::Input, actor: &AdminUser) -> impl Future<Output = laravel::Result<Self>> + Send {
        async {
            let save = Self::prepare_save(None, input, actor).await?;
            db::transaction(async |_| Self::write_new(&save).await).await
        }
    }

    /// Saves the record, its dependent writes in the same transaction.
    fn update_record(
        mut self,
        input: Self::Input,
        actor: &AdminUser,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            let save = Self::prepare_save(Some(&self), input, actor).await?;
            db::transaction(async |_| self.write_changes(&save).await).await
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

/// What one submission saves, checked before any write.
pub struct PreparedSave<S: AdminFormProcessor> {
    pub values: S::Prepared,
    texts: Option<Box<dyn TextsToSave<S>>>,
    claims: Vec<(&'static str, Option<u64>)>,
}

/// The claims of the media the input submits, each under the column of the same name. A column the input has no key
/// for gets no claim, and `claim_media` panics on it.
pub fn submitted_media_claims<S: AdminForm>(input: &S::Input) -> laravel::Result<Vec<(&'static str, Option<u64>)>> {
    if S::ATTACHED_MEDIA.is_empty() {
        return Ok(Vec::new());
    }
    let submitted = serde_json::to_value(input)?;

    Ok(S::ATTACHED_MEDIA
        .iter()
        .filter_map(|column| Some((column.name(), submitted.get(column.name())?.as_u64())))
        .collect())
}

/// A record with a translated text block, which `translated_fields!` implements.
pub trait TranslatedRecord: Sized + Send + Sync {
    type TextInput;
    type Texts: Send + Sync + 'static;

    fn read_texts(input: &Self::TextInput) -> impl Future<Output = laravel::Result<Self::Texts>> + Send;

    fn write_texts(&self, texts: &Self::Texts) -> impl Future<Output = laravel::Result<()>> + Send;
}

type Boxed<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// The texts read from one submission, waiting for their record.
trait TextsToSave<S>: Send + Sync {
    fn save<'a>(&'a self, record: &'a S) -> Boxed<'a, ()>;
}

struct Read<S: TranslatedRecord>(S::Texts);

impl<S: TranslatedRecord> TextsToSave<S> for Read<S> {
    fn save<'a>(&'a self, record: &'a S) -> Boxed<'a, ()> {
        Box::pin(record.write_texts(&self.0))
    }
}

type ReadTexts<S> = for<'a> fn(&'a <S as AdminForm>::Input) -> Boxed<'a, Box<dyn TextsToSave<S>>>;

/// How the shared save reads a section's translated texts from its input.
pub struct FormTexts<S: AdminForm> {
    read: ReadTexts<S>,
}

impl<S: AdminForm> Clone for FormTexts<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: AdminForm> Copy for FormTexts<S> {}

impl<S> FormTexts<S>
where
    S: AdminForm + TranslatedRecord<TextInput = <S as AdminForm>::Input> + 'static,
{
    pub const FORM: Self = Self { read: read::<S> };
}

fn read<S>(input: &<S as AdminForm>::Input) -> Boxed<'_, Box<dyn TextsToSave<S>>>
where
    S: AdminForm + TranslatedRecord<TextInput = <S as AdminForm>::Input> + 'static,
{
    Box::pin(async move {
        let texts = S::read_texts(input).await?;
        Ok(Box::new(Read::<S>(texts)) as Box<dyn TextsToSave<S>>)
    })
}
