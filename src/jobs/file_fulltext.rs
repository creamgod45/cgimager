use cg_component::file_drop::StoredFile;
use laravel::config::Section;
use laravel::db::{self, values};
use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::config::services::{AiEmbedding, MarkItDown, Ocr};
use crate::jobs::{IndexKnowledgeEmbeddings, SEARCH_QUEUE};
use crate::services::document_extractor::{ExtractorKind, detect_extractor, extract_bytes};
use crate::services::embeddings::SOURCE_FILE;

const SYNC_BATCH_SIZE: i64 = 50;
const MAX_EXTRACT_BYTES: u64 = 50 * 1024 * 1024;

#[derive(db::FromRow)]
struct FileIdRow {
    id: i64,
}

#[derive(Queueable)]
pub struct SyncFileFulltext;

#[job(
    name = "files.sync_fulltext",
    queue = "search",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 5.minutes(),
)]
impl SyncFileFulltext {
    pub async fn handle(self) -> laravel::Result<()> {
        sync_stale_files(false, false, false).await
    }
}

/// Scans unindexed or updated files and processes them either inline (`inline = true`) or by
/// dispatching batched `IndexFileFulltext` jobs onto the `search` queue.
pub async fn sync_stale_files(inline: bool, retry_failed: bool, retry_skipped: bool) -> laravel::Result<()> {
    prune_orphaned_file_fulltext().await?;

    let mut last_id: i64 = 0;

    loop {
        let rows: Vec<FileIdRow> = match (retry_failed, retry_skipped) {
            (true, true) => {
                db::query!(
                    "SELECT f.id
                     FROM file f
                     LEFT JOIN file_fulltext ff ON ff.file_id = f.id
                     WHERE f.id > {last_id}
                       AND (
                           ff.file_id IS NULL
                           OR ff.status IN ('failed', 'skipped')
                           OR (f.updated_at IS NOT NULL AND (ff.source_updated_at IS NULL OR f.updated_at > ff.source_updated_at))
                       )
                     ORDER BY f.id ASC
                     LIMIT {SYNC_BATCH_SIZE}"
                )
                .select_as::<FileIdRow>()
                .await?
            }
            (true, false) => {
                db::query!(
                    "SELECT f.id
                     FROM file f
                     LEFT JOIN file_fulltext ff ON ff.file_id = f.id
                     WHERE f.id > {last_id}
                       AND (
                           ff.file_id IS NULL
                           OR ff.status = 'failed'
                           OR (f.updated_at IS NOT NULL AND (ff.source_updated_at IS NULL OR f.updated_at > ff.source_updated_at))
                       )
                     ORDER BY f.id ASC
                     LIMIT {SYNC_BATCH_SIZE}"
                )
                .select_as::<FileIdRow>()
                .await?
            }
            (false, true) => {
                db::query!(
                    "SELECT f.id
                     FROM file f
                     LEFT JOIN file_fulltext ff ON ff.file_id = f.id
                     WHERE f.id > {last_id}
                       AND (
                           ff.file_id IS NULL
                           OR ff.status = 'skipped'
                           OR (f.updated_at IS NOT NULL AND (ff.source_updated_at IS NULL OR f.updated_at > ff.source_updated_at))
                       )
                     ORDER BY f.id ASC
                     LIMIT {SYNC_BATCH_SIZE}"
                )
                .select_as::<FileIdRow>()
                .await?
            }
            (false, false) => {
                db::query!(
                    "SELECT f.id
                     FROM file f
                     LEFT JOIN file_fulltext ff ON ff.file_id = f.id
                     WHERE f.id > {last_id}
                       AND (
                           ff.file_id IS NULL
                           OR (f.updated_at IS NOT NULL AND (ff.source_updated_at IS NULL OR f.updated_at > ff.source_updated_at))
                       )
                     ORDER BY f.id ASC
                     LIMIT {SYNC_BATCH_SIZE}"
                )
                .select_as::<FileIdRow>()
                .await?
            }
        };

        if rows.is_empty() {
            break;
        }

        let file_ids: Vec<i64> = rows.into_iter().map(|row| row.id).collect();
        last_id = *file_ids.last().expect("batch is non-empty");

        let job = IndexFileFulltext { file_ids };
        if inline {
            job.dispatch_sync().await?;
        } else {
            job.dispatch().on_queue(SEARCH_QUEUE).await?;
        }
    }

    Ok(())
}

#[derive(Queueable)]
pub struct IndexFileFulltext {
    pub file_ids: Vec<i64>,
}

#[job(
    name = "files.index_fulltext",
    queue = "search",
    tries = 3,
    backoff = [15.seconds(), 2.minutes()],
    timeout = 5.minutes(),
)]
impl IndexFileFulltext {
    pub async fn handle(self, markitdown: Section<MarkItDown>, ocr: Section<Ocr>) -> laravel::Result<()> {
        if self.file_ids.is_empty() {
            return Ok(());
        }

        let files = StoredFile::query()
            .filter(StoredFile::id.is_in(&self.file_ids))
            .get()
            .await?;

        if files.is_empty() {
            return Ok(());
        }

        let now = laravel::now().timestamp();
        let mut rows = Vec::with_capacity(files.len());
        let mut indexed_file_ids = Vec::new();

        for file in &files {
            let kind = detect_extractor(&file.extension, &file.mime_type);
            let skipped = kind == ExtractorKind::Unsupported || (kind == ExtractorKind::Ocr && !ocr.enabled);
            let (extractor, content_format, content, status, error) = if skipped {
                (kind.as_str(), kind.content_format(), String::new(), "skipped", None)
            } else {
                match read_and_extract(file, kind, &markitdown, &ocr).await {
                    Ok((format, text)) => {
                        if !text.trim().is_empty() {
                            indexed_file_ids.push(file.id);
                        }
                        (kind.as_str(), format, text, "indexed", None)
                    }
                    Err(err) => {
                        tracing::warn!(
                            file_id = file.id,
                            filename = file.name(),
                            extractor = kind.as_str(),
                            error = %err,
                            "Failed to extract fulltext from attachment",
                        );
                        (
                            kind.as_str(),
                            kind.content_format(),
                            String::new(),
                            "failed",
                            Some(err.to_string()),
                        )
                    }
                }
            };

            rows.push(values! {
                file_id: file.id,
                user_id: file.user_id,
                extractor: extractor,
                content_format: content_format,
                content: content,
                status: status,
                error: error,
                source_updated_at: file.updated_at,
                indexed_at: now,
                created_at: now,
                updated_at: now,
            });
        }

        db::table("file_fulltext")
            .upsert(
                rows,
                ["file_id"],
                [
                    "user_id",
                    "extractor",
                    "content_format",
                    "content",
                    "status",
                    "error",
                    "source_updated_at",
                    "indexed_at",
                    "updated_at",
                ],
            )
            .await?;

        if laravel::config::config().section::<AiEmbedding>().enabled {
            for file_id in indexed_file_ids {
                if let Err(err) = (IndexKnowledgeEmbeddings {
                    source_type: SOURCE_FILE.to_owned(),
                    source_id: file_id,
                })
                .dispatch()
                .on_queue(SEARCH_QUEUE)
                .await
                {
                    tracing::warn!(
                        file_id = file_id,
                        error = %err,
                        "Failed to dispatch file embedding job; scheduled sync will retry",
                    );
                }
            }
        }

        Ok(())
    }
}

async fn read_and_extract(
    file: &StoredFile,
    kind: ExtractorKind,
    markitdown: &MarkItDown,
    ocr: &Ocr,
) -> laravel::Result<(&'static str, String)> {
    let bytes = storage::disk(&file.disk)?
        .get_with_limit(&file.path, MAX_EXTRACT_BYTES)
        .await?;
    let extracted = extract_bytes(kind, bytes.to_vec(), file.name(), &file.mime_type, markitdown, ocr).await?;
    Ok((extracted.content_format, extracted.content))
}

async fn prune_orphaned_file_fulltext() -> laravel::Result<()> {
    db::query!(
        "DELETE FROM file_fulltext
         WHERE NOT EXISTS (
             SELECT 1 FROM file f WHERE f.id = file_fulltext.file_id
         )"
    )
    .delete()
    .await?;

    Ok(())
}
