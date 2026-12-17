use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("countries", |table| {
            table.id();
            table.string("name");
            table.string("iso_code").length(3).unique();
            table.boolean("eu").nullable();
            table.decimal("vat", 4, 1);
            table.boolean("is_active").nullable().default(true);
            table.timestamps();
        })
        .await
}
