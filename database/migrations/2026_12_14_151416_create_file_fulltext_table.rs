use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("file_fulltext", |table| {
            table.id();
            table.foreign_id("file_id").unique().references("file").cascade_on_delete();
            table.foreign_id("user_id");
            table.string("extractor");
            table.string("content_format").default("text");
            table.text("content");
            table.string("status").default("indexed");
            table.text("error").nullable();
            table.timestamp("source_updated_at").nullable();
            table.timestamp("indexed_at");
            table.timestamps();

            table.index(["user_id", "status"]);
            table.index(["status", "indexed_at"]);
        })
        .await?;

    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS pg_jieba")
            .statement()
            .await?;
        tx.query("CREATE EXTENSION IF NOT EXISTS btree_gin")
            .statement()
            .await?;
        tx.query("CREATE EXTENSION IF NOT EXISTS pg_trgm")
            .statement()
            .await?;

        tx.query("ALTER TABLE file_fulltext SET (fillfactor = 90)")
            .statement()
            .await?;

        tx.query(
            "ALTER TABLE file_fulltext
                ALTER COLUMN content SET STORAGE EXTENDED,
                ADD COLUMN search_tsv tsvector
                    GENERATED ALWAYS AS (to_tsvector('jiebacfg'::regconfig, coalesce(content, ''))) STORED",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX file_fulltext_user_search_gin
                ON file_fulltext USING GIN (user_id, search_tsv)
                WHERE status = 'indexed'",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX file_fulltext_search_gin
                ON file_fulltext USING GIN (search_tsv)
                WHERE status = 'indexed'",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX file_fulltext_content_trgm_gin
                ON file_fulltext USING GIN (content gin_trgm_ops)
                WHERE status = 'indexed'",
        )
        .statement()
        .await?;
    }

    Ok(())
}
