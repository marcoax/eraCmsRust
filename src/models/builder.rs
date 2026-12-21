use laravel::db::Builder;
use laravel::model::Column;

pub trait HasActiveStatus: Sized {
    fn active_column() -> Column<Self, bool>;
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
