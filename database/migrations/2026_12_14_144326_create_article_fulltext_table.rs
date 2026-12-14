use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("article_fulltext", |table| {
            table.id();
            table.foreign_id("article_id").unique().constrained().cascade_on_delete();
            table.foreign_id("user_id");
            table.string("permission").default("public");
            table.boolean("is_published").default(false);
            table.timestamp("published_at").nullable();
            table.text("content");
            table.timestamp("source_updated_at");
            table.timestamp("indexed_at");
            table.timestamps();

            table.index(["is_published", "permission", "published_at"]);
            table.index(["user_id", "published_at"]);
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

        tx.query("ALTER TABLE article_fulltext SET (fillfactor = 90)")
            .statement()
            .await?;

        tx.query(
            "ALTER TABLE article_fulltext
                ALTER COLUMN content SET STORAGE EXTENDED,
                ADD COLUMN search_tsv tsvector
                    GENERATED ALWAYS AS (to_tsvector('jiebacfg'::regconfig, coalesce(content, ''))) STORED",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX article_fulltext_published_search_gin
                ON article_fulltext USING GIN (permission, user_id, search_tsv)
                WHERE is_published = true",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX article_fulltext_owner_search_gin
                ON article_fulltext USING GIN (user_id, search_tsv)",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX article_fulltext_content_trgm_gin
                ON article_fulltext USING GIN (content gin_trgm_ops)",
        )
        .statement()
        .await?;
    }

    Ok(())
}
