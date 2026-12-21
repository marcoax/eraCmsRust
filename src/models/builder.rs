use laravel::db::Builder;
use laravel::model::{Column, Model};

use crate::admin_list::Direction;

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
