use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chapters", |table| {
            table.id();
            table.foreign_id("novel_id").constrained().cascade_on_delete();
            table.string("slug");
            table.string("title");
            table.integer("position").default(0);
            table.text("body");
            table.boolean("published").default(false);
            table.timestamps();

            table.unique(["novel_id", "slug"]);
            table.index(["novel_id", "published", "position"]);
        })
        .await
}
