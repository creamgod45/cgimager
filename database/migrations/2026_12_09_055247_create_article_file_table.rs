use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("article_file", |table| {
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.foreign_id("file_id").references("file").cascade_on_delete();

            table.unique(["article_id", "file_id"]);
        })
        .await
}
