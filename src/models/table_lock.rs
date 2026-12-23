use laravel::db::{self, AssertSqlSafe, Driver};
use laravel::model::Model;

/// Takes the write lock on the table of `T` for the rest of the transaction, before a save reads what another save
/// could change: ancestors, sibling order, available slugs.
pub(crate) async fn lock_table_writes<T: Model>() -> laravel::Result<()> {
    let table = T::META.table;
    let connection = db::default_connection()?;
    if connection.driver() == Driver::Postgres {
        let lock = format!("LOCK TABLE \"{table}\" IN SHARE ROW EXCLUSIVE MODE");
        connection.query(AssertSqlSafe(lock)).statement().await?;
    } else {
        // SQLite enters a write transaction even when the update matches no rows...
        let lock = format!("UPDATE \"{table}\" SET id = id WHERE 1 = 0");
        connection.query(AssertSqlSafe(lock)).update().await?;
    }

    Ok(())
}
