//! The search bar: its filters, their kinds, the options and suggestions they offer, and the typed query each one
//! runs. A model declares its filters once with `list_filters!`.

use std::any::Any;
use std::marker::PhantomData;
use std::pin::Pin;

use laravel::db::{self, Builder, Expr};
use laravel::model::{Column, ComparableTo, Model};
use laravel::time::civil::Date;
use serde::Serialize;

use super::actions::allows;
use super::{AdminList, ListSection, filter_status};
use crate::models::{AdminUser, HasActiveStatus};

pub type Suggestions = Pin<Box<dyn Future<Output = laravel::Result<Vec<Suggestion>>> + Send>>;
pub(crate) type FilterOptions = Pin<Box<dyn Future<Output = laravel::Result<Vec<FilterOption>>> + Send>>;

const ACTIVE_OPTIONS: &[(&str, &str)] = &[("0", "list.no"), ("1", "list.yes")];

/// The filters of a section without any.
#[laravel::query]
#[derive(Serialize)]
pub struct NoFilters {}

/// A filter of the search bar, as an entry of PHP `field_searchable`. The key belongs to the query binding.
///
/// ```compile_fail
/// let mut field = app::models::Country::FILTERS[0];
/// field.key = "iso_code";
/// ```
#[derive(Clone, Copy)]
pub struct SearchField {
    pub label: &'static str,
    pub kind: FilterKind,
    /// The roles that may filter by it, as PHP `roles`; empty for all.
    pub roles: &'static [&'static str],
    binding: FilterBinding,
}

/// The typed query and options of a filter, with the model they belong to.
#[derive(Clone, Copy)]
struct FilterBinding {
    key: &'static str,
    /// The model that declared the filter.
    model: &'static str,
    operation: &'static (dyn Any + Send + Sync),
}

pub(crate) struct FilterOperation<M: AdminList> {
    pub(crate) apply: fn(Builder<M>, &M::Filters) -> Builder<M>,
    pub(crate) options: fn(&M::Page, &M::Filters) -> FilterOptions,
}

impl SearchField {
    pub(crate) const fn new<M: AdminList>(
        key: &'static str,
        label: &'static str,
        kind: FilterKind,
        roles: &'static [&'static str],
        operation: &'static FilterOperation<M>,
    ) -> Self {
        Self {
            label,
            kind,
            roles,
            binding: FilterBinding {
                key,
                model: M::META.name,
                operation,
            },
        }
    }

    pub const fn key(&self) -> &'static str {
        self.binding.key
    }

    pub(crate) const fn model(&self) -> &'static str {
        self.binding.model
    }

    fn operation<M: AdminList>(&self) -> laravel::Result<&'static FilterOperation<M>> {
        let operation: &'static dyn Any = self.binding.operation;
        operation.downcast_ref().ok_or_else(|| {
            laravel::Error::msg(format!(
                "filter `{}` belongs to {}, not to {}",
                self.key(),
                self.binding.model,
                M::META.name
            ))
        })
    }

    /// Narrows `query` by the value the query string carries for this filter, if any.
    pub fn apply<M: AdminList>(&self, query: Builder<M>, filters: &M::Filters) -> laravel::Result<Builder<M>> {
        Ok((self.operation::<M>()?.apply)(query, filters))
    }

    /// The relation options or the selected suggestion.
    pub async fn options<M: AdminList>(
        &self,
        page: &M::Page,
        filters: &M::Filters,
    ) -> laravel::Result<Vec<FilterOption>> {
        (self.operation::<M>()?.options)(page, filters).await
    }
}

#[derive(Clone, Copy)]
pub enum FilterKind {
    /// Rows whose value contains the text.
    Text,
    /// Rows whose value equals the number.
    Number,
    /// One of fixed options, whose labels are Label keys.
    Select(&'static [(&'static str, &'static str)]),
    /// One of the records the declaration offers.
    Relation,
    Suggest(fn(String) -> Suggestions),
    DateRange,
    Distinct,
}

/// What one bound of a date range does when the other is empty. With both, the range is inclusive either way.
#[derive(Clone, Copy)]
pub(crate) enum DateMode {
    /// The bound is an inclusive lower or upper limit.
    OpenEnded,
    /// The bound matches that exact day.
    SingleDay,
}

/// A filter as `list_filters!` declares it: `T` is the type its value is read as.
pub(crate) struct Filter<M: AdminList, T> {
    pub(crate) label: &'static str,
    pub(crate) kind: FilterKind,
    pub(crate) roles: &'static [&'static str],
    pub(crate) apply: fn(Builder<M>, T) -> Builder<M>,
    pub(crate) options: fn(&M::Page, Option<T>) -> FilterOptions,
}

impl<M: AdminList, T> Filter<M, T> {
    const fn new(label: &'static str, kind: FilterKind, apply: fn(Builder<M>, T) -> Builder<M>) -> Self {
        Self {
            label,
            kind,
            roles: &[],
            apply,
            options: |_, _| Box::pin(async { Ok(Vec::new()) }),
        }
    }

    pub(crate) const fn roles(mut self, roles: &'static [&'static str]) -> Self {
        self.roles = roles;
        self
    }
}

impl<M: AdminList> Filter<M, String> {
    pub(crate) const fn text(label: &'static str, apply: fn(Builder<M>, String) -> Builder<M>) -> Self {
        Self::new(label, FilterKind::Text, apply)
    }

    /// Chooses among the values the records hold.
    pub(crate) const fn distinct(
        label: &'static str,
        apply: fn(Builder<M>, String) -> Builder<M>,
        options: fn(&M::Page, Option<String>) -> FilterOptions,
    ) -> Self {
        Self {
            options,
            ..Self::new(label, FilterKind::Distinct, apply)
        }
    }
}

impl<M: AdminList> Filter<M, i32> {
    pub(crate) const fn number(label: &'static str, apply: fn(Builder<M>, i32) -> Builder<M>) -> Self {
        Self::new(label, FilterKind::Number, apply)
    }
}

impl<M: AdminList> Filter<M, u64> {
    pub(crate) const fn relation(
        label: &'static str,
        apply: fn(Builder<M>, u64) -> Builder<M>,
        options: fn(&M::Page, Option<u64>) -> FilterOptions,
    ) -> Self {
        Self {
            options,
            ..Self::new(label, FilterKind::Relation, apply)
        }
    }

    /// `selected` offers the chosen record alone, so that the field can show its caption.
    pub(crate) const fn suggest(
        label: &'static str,
        apply: fn(Builder<M>, u64) -> Builder<M>,
        lookup: fn(String) -> Suggestions,
        selected: fn(&M::Page, Option<u64>) -> FilterOptions,
    ) -> Self {
        Self {
            options: selected,
            ..Self::new(label, FilterKind::Suggest(lookup), apply)
        }
    }
}

impl<M: AdminList + HasActiveStatus> Filter<M, u8> {
    pub(crate) const fn active_status(label: &'static str) -> Self {
        Self::new(label, FilterKind::Select(ACTIVE_OPTIONS), |query, status| {
            filter_status(query, Some(status))
        })
    }
}

/// The two bounds of a date range on one column.
pub(crate) struct DateFilter<M> {
    column: &'static str,
    mode: DateMode,
    model: PhantomData<fn() -> M>,
}

impl<M: Model> DateFilter<M> {
    /// A calendar date column, required (`Date`) or nullable (`Option<Date>`).
    pub(crate) const fn new<T>(column: Column<M, T>, mode: DateMode) -> Self
    where
        Date: ComparableTo<T>,
    {
        Self {
            column: column.name(),
            mode,
            model: PhantomData,
        }
    }

    fn column(&self) -> Expr {
        db::col(format!("{}.{}", M::META.table, self.column))
    }

    /// Applies the `from` bound, which `SingleDay` matches exactly when `to` is empty.
    pub(crate) fn from(&self, query: Builder<M>, from: Option<Date>, to: Option<Date>) -> Builder<M> {
        match (from, to, self.mode) {
            (Some(day), None, DateMode::SingleDay) => query.filter(self.column().eq(day)),
            (Some(from), _, _) => query.filter(self.column().ge(from)),
            (None, _, _) => query,
        }
    }

    /// As [`from`](Self::from) for the `to` bound.
    pub(crate) fn to(&self, query: Builder<M>, from: Option<Date>, to: Option<Date>) -> Builder<M> {
        match (from, to, self.mode) {
            (None, Some(day), DateMode::SingleDay) => query.filter(self.column().eq(day)),
            (_, Some(to), _) => query.filter(self.column().le(to)),
            (_, None, _) => query,
        }
    }
}

/// Declares a model's list filters once, in the order the search bar shows them: the typed query input `$input` and
/// `$model::FILTERS`, which the registry selects. A key is both the input's field and the query string's parameter.
///
/// Each entry is `key: Type => Filter`, and `dates(from, to): Date => DateFilter` declares a date range. The caller writes
/// `#[laravel::query]` itself: the attribute's expansion must share the hygiene of the field types, or it fails to
/// compile.
macro_rules! list_filters {
    (@entry [$pound:tt $query:tt] $model:ident, $input:ident, [$($fields:tt)*] [$($definitions:expr,)*]
        $(#[$meta:meta])* $key:ident: $type:ty => $filter:expr, $($rest:tt)*) => {
        list_filters!(@entry [$pound $query] $model, $input,
            [$($fields)* $(#[$meta])* $key: Option<$type>,]
            [$($definitions,)* {
                const FILTER: $crate::admin_list::Filter<$model, $type> = $filter;
                $crate::admin_list::SearchField::new::<$model>(
                    stringify!($key), FILTER.label, FILTER.kind, FILTER.roles,
                    const {
                        &$crate::admin_list::FilterOperation::<$model> {
                            apply: |query, filters: &$input| match filters.$key.clone() {
                                Some(value) => (FILTER.apply)(query, value),
                                None => query,
                            },
                            options: |page, filters: &$input| (FILTER.options)(page, filters.$key.clone()),
                        }
                    },
                )
            },]
            $($rest)*);
    };

    (@entry [$pound:tt $query:tt] $model:ident, $input:ident, [$($fields:tt)*] [$($definitions:expr,)*]
        dates($from:ident, $to:ident): $type:ty => $filter:expr, $($rest:tt)*) => {
        list_filters!(@entry [$pound $query] $model, $input,
            [$($fields)* $from: Option<$type>, $to: Option<$type>,]
            [$($definitions,)*
                list_filters!(@bound $model, $input, $from, "list.dateFrom", from, $from, $to, $filter),
                list_filters!(@bound $model, $input, $to, "list.dateTo", to, $from, $to, $filter),
            ]
            $($rest)*);
    };

    (@bound $model:ident, $input:ident, $key:ident, $label:literal, $bound:ident, $from:ident, $to:ident,
        $filter:expr) => {{
        const FILTER: $crate::admin_list::DateFilter<$model> = $filter;
        $crate::admin_list::SearchField::new::<$model>(
            stringify!($key), $label, $crate::admin_list::FilterKind::DateRange, &[],
            const {
                &$crate::admin_list::FilterOperation::<$model> {
                    apply: |query, filters: &$input| FILTER.$bound(query, filters.$from, filters.$to),
                    options: |_, _| Box::pin(async { Ok(Vec::new()) }),
                }
            },
        )
    }};

    (@entry [$pound:tt $query:tt] $model:ident, $input:ident, [$($fields:tt)*] [$($definitions:expr,)*]) => {
        #[doc = concat!("The ", stringify!($model), " list's filters, as the query string carries them.")]
        $pound $query
        #[derive(::serde::Serialize)]
        pub struct $input {
            $($fields)*
        }

        impl $model {
            pub const FILTERS: &'static [$crate::admin_list::SearchField] = &[$($definitions),*];
        }
    };

    // Last: `@entry` and `@bound` would otherwise match the two leading `tt`.
    ($pound:tt $query:tt $model:ident, $input:ident, $($entries:tt)+) => {
        list_filters!(@entry [$pound $query] $model, $input, [] [] $($entries)+);
    };
}

pub(crate) use list_filters;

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

impl ListSection {
    /// The filters the Admin User may use, as PHP `AdminSectionConfig::searchableFields`.
    pub fn search_for(&self, admin_user: &AdminUser) -> Vec<&SearchField> {
        self.search
            .iter()
            .filter(|field| allows(field.roles, admin_user))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use laravel::db;
    use laravel::model::{create, model};
    use laravel::testing::prelude::*;
    use laravel::time::civil::{Date, date};

    use super::{DateFilter, DateMode};

    #[model]
    pub struct Booking {
        pub id: u64,
        pub starts_on: Date,
        pub ends_on: Option<Date>,
    }

    async fn found(filter: DateFilter<Booking>, from: Option<Date>, to: Option<Date>) -> laravel::Result<Vec<u64>> {
        let query = filter.to(filter.from(Booking::query(), from, to), from, to);
        query.order_by(Booking::id.asc()).pluck(Booking::id).await
    }

    #[laravel::test(app = crate::testing::create)]
    async fn a_date_range_filters_a_required_and_a_nullable_column_alike(_app: Application) -> laravel::Result<()> {
        db::query!("CREATE TABLE bookings (id BIGSERIAL PRIMARY KEY, starts_on DATE NOT NULL, ends_on DATE)")
            .statement()
            .await?;
        let [first, second, third] = [date(2026, 5, 1), date(2026, 5, 2), date(2026, 5, 3)];
        let mut ids = Vec::new();
        for day in [first, second, third] {
            ids.push(
                create!(Booking {
                    starts_on: day,
                    ends_on: Some(day)
                })
                .await?
                .id,
            );
        }
        // Without an end, only the required column can match.
        let open = create!(Booking {
            starts_on: date(2020, 1, 1),
            ends_on: None
        })
        .await?
        .id;

        let day = Some(second);
        for (mode, from, to, expected) in [
            (DateMode::OpenEnded, day, None, &ids[1..]),
            (DateMode::OpenEnded, day, day, &ids[1..2]),
            (DateMode::SingleDay, day, None, &ids[1..2]),
            (DateMode::SingleDay, None, day, &ids[1..2]),
            (DateMode::SingleDay, day, Some(third), &ids[1..]),
        ] {
            assert_eq!(
                found(DateFilter::new(Booking::starts_on, mode), from, to).await?,
                expected
            );
            assert_eq!(
                found(DateFilter::new(Booking::ends_on, mode), from, to).await?,
                expected
            );
        }

        let until = |filter| found(filter, None, day);
        let required = until(DateFilter::new(Booking::starts_on, DateMode::OpenEnded)).await?;
        assert_eq!(required, [ids[0], ids[1], open]);
        let nullable = until(DateFilter::new(Booking::ends_on, DateMode::OpenEnded)).await?;
        assert_eq!(nullable, ids[..2]);
        Ok(())
    }
}
