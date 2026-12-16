use laravel::db::{self, Transaction};

/// Seeds the `admin` role of eraCms PHP and the `level` of both seeded roles. Levels as in `db/era_install.sql`.
///
/// An operator may already have created `admin` through the Roles section, so the row is kept as it is and
/// only an empty `level` is filled.
pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let now = laravel::now();
    db::query!(
        "INSERT INTO roles (name, display_name, description, level, created_at, updated_at)
         SELECT 'admin', 'admin', 'Admin User', 8, {now}, {now}
         WHERE NOT EXISTS (SELECT 1 FROM roles WHERE name = 'admin')"
    )
    .insert()
    .await?;

    db::query!("UPDATE roles SET level = 10 WHERE name = 'su' AND level IS NULL")
        .update()
        .await?;
    db::query!("UPDATE roles SET level = 8 WHERE name = 'admin' AND level IS NULL")
        .update()
        .await?;

    Ok(())
}
