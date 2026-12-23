use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_users", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name");
            table.string("email").unique();
            table.string("password");
            table.remember_token();
            table.boolean("is_active").default(true);
            table.string("locale").length(10).default("en");
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.string("display_name").nullable();
            table.string("description").nullable();
            table.integer("level").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("admin_user_role", |table| {
            table.foreign_id("admin_user_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();

            table.primary(["admin_user_id", "role_id"]);
        })
        .await
}
