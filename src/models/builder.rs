use std::pin::Pin;

use laravel::db::{self, Builder, Condition, Decode, Selection};
use laravel::model::{Column, Model};

use super::HasTree;
use crate::admin_list::Direction;
use crate::config::website_locales::WebsiteLocales;

pub trait HasActiveStatus: Sized {
    fn active_column() -> Column<Self, bool>;
}

/// A record placed by a nullable `sort` position, read in that order by `sorted`.
pub trait HasSortPosition: HasActiveStatus + Model {
    fn sort_column() -> Column<Self, Option<i32>>;
}

pub trait StatusBuilder: Sized {
    fn status(self, active: bool) -> Self;

    fn active(self) -> Self {
        self.status(true)
    }

    fn inactive(self) -> Self {
        self.status(false)
    }
}

impl<T> StatusBuilder for Builder<T>
where
    T: HasActiveStatus,
{
    fn status(self, active: bool) -> Self {
        self.filter(T::active_column().eq(active))
    }
}

pub trait SortedBuilder: StatusBuilder {
    /// The active records by ascending position, a missing one first.
    fn sorted(self) -> Self;
}

impl<T> SortedBuilder for Builder<T>
where
    T: HasSortPosition,
{
    fn sorted(self) -> Self {
        self.active()
            .order_by(Direction::Asc.nulls_lowest_int(T::sort_column()))
    }
}

pub trait TreeBuilder: Sized {
    /// The records without a parent.
    fn roots(self) -> Self;

    fn children_of(self, id: u64) -> Self;
}

impl<T: HasTree> TreeBuilder for Builder<T> {
    fn roots(self) -> Self {
        self.filter(T::parent_column().is_null())
    }

    fn children_of(self, id: u64) -> Self {
        self.filter(T::parent_column().eq(id))
    }
}

/// A record with a translation per Website Locale. `translated_fields!` and `translation_model!` implement it.
pub trait HasTranslations: Model {
    type Translation: Translation;

    fn available_in(locale: &str) -> Condition;

    /// Matches a record with its translation in `locale`.
    fn translation_link(locale: &str) -> Condition;

    fn load_primary_translation(query: Builder<Self>) -> Builder<Self>;

    fn key_column() -> Column<Self, u64>;

    fn title_column() -> Column<Self::Translation, String> {
        Self::Translation::title_column()
    }

    /// The loaded Primary Locale title, empty for a record without that translation.
    fn primary_title(&self) -> &str;
}

/// What an Admin Section whose title is translated takes from `translated_fields!`, as
/// `AdminSection::TRANSLATION`: its default title, record lookup and list query.
pub struct Translated<T> {
    pub load: fn(Builder<T>) -> Builder<T>,
    pub join: fn(Builder<T>) -> Builder<T>,
    pub title: for<'a> fn(&'a T) -> &'a str,
}

impl<T> Clone for Translated<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Translated<T> {}

impl<T: HasTranslations> Translated<T> {
    pub const RECORD: Self = Self {
        load: T::load_primary_translation,
        join: <Builder<T> as TranslationBuilder>::join_translation,
        title: T::primary_title,
    };
}

/// For the defaults that need a translation: in a `const` block, a section that declares none and does not write the
/// method fails `cargo build`.
pub const fn translated<T>(translation: Option<Translated<T>>) -> Translated<T> {
    match translation {
        Some(translation) => translation,
        None => panic!("AdminSection::TRANSLATION is missing: declare it, or write `title` and `list_query`"),
    }
}

/// The columns of the record that `TranslationBuilder::titles_with` reads beside the id and the title: one, or a pair.
pub trait TitleColumns<T> {
    type Row: Send + 'static;

    fn read(self, query: Builder, id: Column<T, u64>, title: impl Into<Selection>) -> Read<Self::Row>;
}

type Read<R> = Pin<Box<dyn Future<Output = laravel::Result<Vec<R>>> + Send>>;

impl<T: 'static, A: Decode + Send + 'static> TitleColumns<T> for Column<T, A> {
    type Row = (u64, String, A);

    fn read(self, query: Builder, id: Column<T, u64>, title: impl Into<Selection>) -> Read<Self::Row> {
        Box::pin(query.select((id, title.into(), self)).get())
    }
}

impl<T: 'static, A: Decode + Send + 'static, B: Decode + Send + 'static> TitleColumns<T>
    for (Column<T, A>, Column<T, B>)
{
    type Row = (u64, String, A, B);

    fn read(self, query: Builder, id: Column<T, u64>, title: impl Into<Selection>) -> Read<Self::Row> {
        Box::pin(query.select((id, title.into(), self.0, self.1)).get())
    }
}

pub trait Translation: Model {
    fn locale_column() -> Column<Self, String>;
    fn title_column() -> Column<Self, String>;
    fn title(&self) -> &str;

    fn is_available(&self) -> bool {
        !self.title().trim().is_empty()
    }

    fn available_title() -> Condition {
        // SQL trim defaults to spaces alone. Pass the Unicode White_Space set used by str::trim.
        let whitespace = concat!(
            "\t\n\u{b}\u{c}\r \u{85}\u{a0}\u{1680}",
            "\u{2000}\u{2001}\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\u{2008}\u{2009}\u{200a}",
            "\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}"
        );
        let title = Self::title_column();
        db::raw!("trim({title}, {whitespace}) <> ''").into()
    }
}

pub trait TranslationQuery {
    fn for_locale(self, locale: &str) -> Self;
    fn available(self) -> Self;
}

impl<T: Translation> TranslationQuery for Builder<T> {
    fn for_locale(self, locale: &str) -> Self {
        self.filter(T::locale_column().eq(locale))
    }

    fn available(self) -> Self {
        self.filter(T::available_title())
    }
}

pub trait HasLocalizedTranslation: HasTranslations {
    fn load_locale(query: Builder<Self>, locale: &str) -> Builder<Self>;
}

pub trait TranslationBuilder: Sized {
    type Record: HasTranslations;

    fn has_translation(self, locale: &str) -> Self;

    fn with_locale(self, locale: &str) -> Self
    where
        Self::Record: HasLocalizedTranslation;

    /// The id and Primary Locale title of the records that have one, by title then id, read with one query of those
    /// columns alone. Add filters, `limit` and any order that comes first before the call.
    fn titles(self) -> impl Future<Output = laravel::Result<Vec<(u64, String)>>> + Send;

    /// `titles` with the named columns of the record after the title.
    fn titles_with<C: TitleColumns<Self::Record>>(
        self,
        columns: C,
    ) -> impl Future<Output = laravel::Result<Vec<C::Row>>> + Send;

    /// Loads the relation alone.
    fn with_translation(self) -> Self;

    /// Loads and joins the relation, leaving out the records without it.
    fn join_translation(self) -> Self;

    /// Loads and joins the relation, keeping the records without it: their `translation` must be an `Option`.
    fn left_join_translation(self) -> Self;
}

impl<T: HasTranslations> TranslationBuilder for Builder<T> {
    type Record = T;

    fn has_translation(self, locale: &str) -> Self {
        self.filter(T::available_in(locale))
    }

    fn with_locale(self, locale: &str) -> Self
    where
        T: HasLocalizedTranslation,
    {
        T::load_locale(self, locale)
    }

    fn titles(self) -> impl Future<Output = laravel::Result<Vec<(u64, String)>>> + Send {
        let query = title_rows(self);
        query.select((T::key_column(), T::title_column())).get()
    }

    fn titles_with<C: TitleColumns<T>>(self, columns: C) -> impl Future<Output = laravel::Result<Vec<C::Row>>> + Send {
        columns.read(title_rows(self), T::key_column(), T::title_column())
    }

    fn with_translation(self) -> Self {
        T::load_primary_translation(self)
    }

    fn join_translation(self) -> Self {
        self.join(T::Translation::META.table, in_primary_locale::<T>())
            .with_translation()
    }

    fn left_join_translation(self) -> Self {
        self.left_join(T::Translation::META.table, in_primary_locale::<T>())
            .with_translation()
    }
}

/// The joined query of `titles`, without the eager load: its rows are not models.
fn title_rows<T: HasTranslations>(query: Builder<T>) -> Builder {
    query
        .join(T::Translation::META.table, in_primary_locale::<T>())
        .order_by(T::title_column())
        .order_by(T::key_column())
        .select_column(T::key_column())
}

fn in_primary_locale<T: HasTranslations>() -> Condition {
    T::translation_link(&laravel::config().section::<WebsiteLocales>().primary)
}
