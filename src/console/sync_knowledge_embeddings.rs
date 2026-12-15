use laravel::console::{Console, command};

use crate::jobs::{SEARCH_QUEUE, SyncKnowledgeEmbeddings, sync_stale_embeddings};

/// Sync vector embeddings for articles and indexed attachments into `knowledge_chunks` (`pgvector`).
#[command("knowledge:sync-embeddings")]
pub async fn sync_knowledge_embeddings(
    /// Run synchronously in this process instead of queueing on the `search` queue.
    #[arg(long)]
    sync: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if sync {
        sync_stale_embeddings(true).await?;
        console.success("已完成所有文章與已索引附件的向量嵌入同步。");
    } else {
        SyncKnowledgeEmbeddings.dispatch().on_queue(SEARCH_QUEUE).await?;
        console.success("已將 `knowledge.sync_embeddings` 任務推入 `search` 佇列。");
    }

    Ok(())
}
