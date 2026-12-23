use laravel::db::{Builder, Condition};
use laravel::model::{Column, Model};

use crate::admin_list::Direction;
use crate::config::website_locales::WebsiteLocales;

pub trait HasActiveStatus: Sized {
    fn active_column() -> Column<Self, bool>;
}

/// A record placed by a nullable `sort` position, read in that order by eraCms PHP `EraCmsBuilder::sorted()`.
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
    /// The active records by ascending position, a missing one first as in MySQL under eraCms PHP.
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

/// A record with a translation per Website Locale. `translated_fields!` implements it.
pub trait HasTranslations: Model {
    type Translation: Model;

    /// Matches a record with its translation in `locale`.
    fn translation_link(locale: &str) -> Condition;

    fn load_primary_translation(query: Builder<Self>) -> Builder<Self>;
}

/// The Primary Locale translation of the records of a query, whatever the Admin Locale. A joined translation also has
/// its columns available to filters and ordering. None of these looks at publication or at the title.
pub trait TranslationBuilder: Sized {
    /// Loads the relation alone.
    fn with_translation(self) -> Self;

    /// Loads and joins the relation, leaving out the records without it.
    fn join_translation(self) -> Self;

    /// Loads and joins the relation, keeping the records without it: their `translation` must be an `Option`.
    fn left_join_translation(self) -> Self;
}

impl<T: HasTranslations> TranslationBuilder for Builder<T> {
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

fn in_primary_locale<T: HasTranslations>() -> Condition {
    T::translation_link(&laravel::config().section::<WebsiteLocales>().primary)
}
