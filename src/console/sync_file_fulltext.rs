use laravel::console::{Console, command};

use crate::jobs::{SEARCH_QUEUE, SyncFileFulltext, sync_stale_files};

/// Sync uploaded attachments (text, Office documents, PDF via MarkItDown) into `file_fulltext`.
#[command("files:sync-fulltext")]
pub async fn sync_file_fulltext(
    /// Run synchronously in this process instead of queueing on the `search` queue.
    #[arg(long)]
    sync: bool,
    /// Also re-attempt files whose previous extraction failed.
    #[arg(long)]
    retry_failed: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if sync {
        sync_stale_files(true, retry_failed).await?;
        console.success("已同步完成所有待解析附件的全文索引。");
    } else if retry_failed {
        sync_stale_files(false, true).await?;
        console.success("已將待解析與先前失敗的附件批次推入 `search` 佇列。");
    } else {
        SyncFileFulltext.dispatch().on_queue(SEARCH_QUEUE).await?;
        console.success("已將 `files.sync_fulltext` 任務推入 `search` 佇列。");
    }

    Ok(())
}
