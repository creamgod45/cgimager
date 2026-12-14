use cg_component::file_drop::StoredFile;
use laravel::config::Section;
use laravel::db::{self, values};
use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::config::services::MarkItDown;
use crate::jobs::SEARCH_QUEUE;
use crate::services::document_extractor::{ExtractorKind, detect_extractor, extract_bytes};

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
        sync_stale_files(false, false).await
    }
}

/// Scans unindexed or updated files and processes them either inline (`inline = true`) or by
/// dispatching batched `IndexFileFulltext` jobs onto the `search` queue.
pub async fn sync_stale_files(inline: bool, retry_failed: bool) -> laravel::Result<()> {
    prune_orphaned_file_fulltext().await?;

    let mut last_id: i64 = 0;

    loop {
        let rows: Vec<FileIdRow> = if retry_failed {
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
        } else {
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
    pub async fn handle(self, markitdown: Section<MarkItDown>) -> laravel::Result<()> {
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

        for file in &files {
            let kind = detect_extractor(&file.extension, &file.mime_type);
            let (extractor, content_format, content, status, error) = if kind == ExtractorKind::Unsupported {
                (kind.as_str(), "text", String::new(), "skipped", None)
            } else {
                match read_and_extract(file, kind, &markitdown).await {
                    Ok((format, text)) => (kind.as_str(), format, text, "indexed", None),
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

        Ok(())
    }
}

async fn read_and_extract(
    file: &StoredFile,
    kind: ExtractorKind,
    markitdown: &MarkItDown,
) -> laravel::Result<(&'static str, String)> {
    let bytes = storage::disk(&file.disk)?
        .get_with_limit(&file.path, MAX_EXTRACT_BYTES)
        .await?;
    let extracted = extract_bytes(kind, bytes.to_vec(), file.name(), &file.mime_type, markitdown).await?;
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
