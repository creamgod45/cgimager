use laravel::console::{Console, command};

use crate::jobs::{SEARCH_QUEUE, SyncArticleFulltext, sync_stale_articles};

/// Sync existing or updated articles into the `article_fulltext` search table.
#[command("articles:sync-fulltext")]
pub async fn sync_article_fulltext(
    /// Run synchronously in this process instead of queueing on the `search` queue.
    #[arg(long)]
    sync: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if sync {
        sync_stale_articles(true).await?;
        console.success("已同步完成所有待索引文章的全文資料更新。");
    } else {
        SyncArticleFulltext.dispatch().on_queue(SEARCH_QUEUE).await?;
        console.success("已將 `articles.sync_fulltext` 任務推入 `search` 佇列。");
    }

    Ok(())
}
