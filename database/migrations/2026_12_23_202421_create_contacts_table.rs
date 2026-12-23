use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contacts", |table| {
            table.id();
            table.string("subject");
            table.text("message");
            table.string("name").nullable();
            table.string("surname").default("").nullable();
            table.string("company").nullable();
            table.string("email").nullable();
            table.string("phone").nullable();
            table
                .foreign_id("request_product_id")
                .nullable()
                .references("products")
                .null_on_delete();
            table.boolean("status").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await
}
