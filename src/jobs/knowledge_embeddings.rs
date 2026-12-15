use laravel::config::Section;
use laravel::db;
use laravel::queue::{Queueable, job};

use crate::config::services::AiEmbedding;
use crate::jobs::SEARCH_QUEUE;
use crate::services::embeddings::{SOURCE_ARTICLE, SOURCE_FILE, index_source_chunks};

#[derive(db::FromRow)]
struct ArticleSourceRow {
    article_id: i64,
    user_id: i64,
    content: String,
}

#[derive(db::FromRow)]
struct FileSourceRow {
    file_id: i64,
    user_id: i64,
    content: String,
}

#[derive(Queueable)]
pub struct SyncKnowledgeEmbeddings;

#[job(
    name = "knowledge.sync_embeddings",
    queue = "search",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 10.minutes(),
)]
impl SyncKnowledgeEmbeddings {
    pub async fn handle(self) -> laravel::Result<()> {
        sync_stale_embeddings(false).await
    }
}

#[derive(Queueable)]
pub struct IndexKnowledgeEmbeddings {
    pub source_type: String,
    pub source_id: i64,
}

#[job(
    name = "knowledge.index_embeddings",
    queue = "search",
    tries = 3,
    backoff = [15.seconds(), 2.minutes()],
    timeout = 3.minutes(),
)]
impl IndexKnowledgeEmbeddings {
    pub async fn handle(self, embedding: Section<AiEmbedding>) -> laravel::Result<()> {
        if !embedding.enabled {
            return Ok(());
        }

        let source_id = self.source_id;
        match self.source_type.as_str() {
            SOURCE_ARTICLE => {
                let row = db::query!(
                    "SELECT article_id, user_id, content
                     FROM article_fulltext
                     WHERE article_id = {source_id}"
                )
                .select_as::<ArticleSourceRow>()
                .await?
                .into_iter()
                .next();

                if let Some(row) = row {
                    index_source_chunks(&embedding, SOURCE_ARTICLE, row.article_id, row.user_id, &row.content).await?;
                }
            }
            SOURCE_FILE => {
                let row = db::query!(
                    "SELECT file_id, user_id, content
                     FROM file_fulltext
                     WHERE file_id = {source_id} AND status = 'indexed'"
                )
                .select_as::<FileSourceRow>()
                .await?
                .into_iter()
                .next();

                if let Some(row) = row {
                    index_source_chunks(&embedding, SOURCE_FILE, row.file_id, row.user_id, &row.content).await?;
                }
            }
            _ => {}
        }

        Ok(())
    }
}

/// Scans all `article_fulltext` and indexed `file_fulltext` rows, prunes orphaned chunks, and
/// indexes vectors either inline (`inline = true`) or via the `search` queue.
pub async fn sync_stale_embeddings(inline: bool) -> laravel::Result<()> {
    prune_orphaned_chunks().await?;

    let articles: Vec<ArticleSourceRow> = db::query!(
        "SELECT article_id, user_id, content
         FROM article_fulltext
         WHERE trim(content) <> ''
         ORDER BY article_id ASC"
    )
    .select_as::<ArticleSourceRow>()
    .await?;

    for article in articles {
        let job = IndexKnowledgeEmbeddings {
            source_type: SOURCE_ARTICLE.to_owned(),
            source_id: article.article_id,
        };
        if inline {
            job.dispatch_sync().await?;
        } else {
            job.dispatch().on_queue(SEARCH_QUEUE).await?;
        }
    }

    let files: Vec<FileSourceRow> = db::query!(
        "SELECT file_id, user_id, content
         FROM file_fulltext
         WHERE status = 'indexed' AND trim(content) <> ''
         ORDER BY file_id ASC"
    )
    .select_as::<FileSourceRow>()
    .await?;

    for file in files {
        let job = IndexKnowledgeEmbeddings {
            source_type: SOURCE_FILE.to_owned(),
            source_id: file.file_id,
        };
        if inline {
            job.dispatch_sync().await?;
        } else {
            job.dispatch().on_queue(SEARCH_QUEUE).await?;
        }
    }

    Ok(())
}

async fn prune_orphaned_chunks() -> laravel::Result<()> {
    db::query!(
        "DELETE FROM knowledge_chunks
         WHERE (source_type = 'article' AND NOT EXISTS (
                    SELECT 1 FROM articles a WHERE a.id = knowledge_chunks.source_id
                ))
            OR (source_type = 'file' AND NOT EXISTS (
                    SELECT 1 FROM file f WHERE f.id = knowledge_chunks.source_id
                ))"
    )
    .delete()
    .await?;

    Ok(())
}
