use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("novels", |table| {
            table.id();
            table.string("slug").unique();
            table.string("title");
            table.text("summary");
            table.string("cover");
            table.integer("position").default(0);
            table.boolean("published").default(false);
            table.timestamps();
        })
        .await
}
