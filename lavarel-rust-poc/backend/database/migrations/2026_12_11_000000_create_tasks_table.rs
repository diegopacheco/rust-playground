use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title").length(120);
            table.text("notes").nullable();
            table.boolean("done").default(false);
            table.timestamps();

            table.index(["done"]);
        })
        .await
}
