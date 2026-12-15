use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("knowledge_chunks", |table| {
            table.id();
            table.string("source_type");
            table.big_integer("source_id");
            table.foreign_id("user_id");
            table.integer("chunk_index");
            table.text("content");
            table.string("content_hash");
            table.string("model");
            table.integer("dimensions");
            table.text("embedding_json").nullable();
            table.timestamps();

            table.unique(["source_type", "source_id", "chunk_index"]);
            table.index(["user_id", "source_type", "source_id"]);
            table.index(["source_type", "source_id", "model"]);
        })
        .await?;

    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS vector")
            .statement()
            .await?;

        tx.query(
            "ALTER TABLE knowledge_chunks
                ALTER COLUMN content SET STORAGE EXTENDED,
                ADD COLUMN embedding vector(1024)",
        )
        .statement()
        .await?;

        tx.query(
            "CREATE INDEX knowledge_chunks_embedding_hnsw
                ON knowledge_chunks USING hnsw (embedding vector_cosine_ops)
                WHERE embedding IS NOT NULL",
        )
        .statement()
        .await?;
    }

    Ok(())
}
