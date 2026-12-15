use laravel::db::{self, values};
use laravel::queue::{Queueable, job};

use crate::config::services::AiEmbedding;
use crate::jobs::IndexKnowledgeEmbeddings;
use crate::models::Article;
use crate::services::embeddings::SOURCE_ARTICLE;

pub const SEARCH_QUEUE: &str = "search";
const SYNC_BATCH_SIZE: i64 = 100;

#[derive(db::FromRow)]
struct ArticleIdRow {
    id: i64,
}

#[derive(Queueable)]
pub struct SyncArticleFulltext;

#[job(
    name = "articles.sync_fulltext",
    queue = "search",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 5.minutes(),
)]
impl SyncArticleFulltext {
    pub async fn handle(self) -> laravel::Result<()> {
        sync_stale_articles(false).await
    }
}

/// Scans unindexed/updated articles and indexes them either synchronously (`inline = true`) or
/// by dispatching batched `IndexArticleFulltext` jobs onto the `search` queue.
pub async fn sync_stale_articles(inline: bool) -> laravel::Result<()> {
    prune_orphaned_fulltext().await?;

    let mut last_id: i64 = 0;

    loop {
        let rows: Vec<ArticleIdRow> = db::query!(
            "SELECT a.id
             FROM articles a
             LEFT JOIN article_fulltext f ON f.article_id = a.id
             WHERE a.id > {last_id}
               AND (f.article_id IS NULL OR a.updated_at > f.source_updated_at)
             ORDER BY a.id ASC
             LIMIT {SYNC_BATCH_SIZE}"
        )
        .select_as::<ArticleIdRow>()
        .await?;

        if rows.is_empty() {
            break;
        }

        let article_ids: Vec<i64> = rows.into_iter().map(|row| row.id).collect();
        last_id = *article_ids.last().expect("batch is non-empty");

        let job = IndexArticleFulltext { article_ids };
        if inline {
            job.dispatch_sync().await?;
        } else {
            job.dispatch().on_queue(SEARCH_QUEUE).await?;
        }
    }

    Ok(())
}

#[derive(Queueable)]
pub struct IndexArticleFulltext {
    pub article_ids: Vec<i64>,
}

#[job(
    name = "articles.index_fulltext",
    queue = "search",
    tries = 3,
    backoff = [10.seconds(), 1.minutes()],
    timeout = 2.minutes(),
)]
impl IndexArticleFulltext {
    pub async fn handle(self) -> laravel::Result<()> {
        if self.article_ids.is_empty() {
            return Ok(());
        }

        let articles = Article::query()
            .filter(Article::id.is_in(&self.article_ids))
            .get()
            .await?;

        if articles.is_empty() {
            return Ok(());
        }

        let now = laravel::now().timestamp();
        let rows: Vec<_> = articles
            .iter()
            .map(|article| {
                let content = extract_searchable_text(&article.body);
                values! {
                    article_id: article.id,
                    user_id: article.user_id,
                    permission: article.permission,
                    is_published: article.is_published,
                    published_at: article.published_at,
                    content: content,
                    source_updated_at: article.updated_at,
                    indexed_at: now,
                    created_at: now,
                    updated_at: now,
                }
            })
            .collect();

        db::table("article_fulltext")
            .upsert(
                rows,
                ["article_id"],
                [
                    "user_id",
                    "permission",
                    "is_published",
                    "published_at",
                    "content",
                    "source_updated_at",
                    "indexed_at",
                    "updated_at",
                ],
            )
            .await?;

        if laravel::config::config().section::<AiEmbedding>().enabled {
            for article in &articles {
                if let Err(err) = (IndexKnowledgeEmbeddings {
                    source_type: SOURCE_ARTICLE.to_owned(),
                    source_id: article.id,
                })
                .dispatch()
                .on_queue(SEARCH_QUEUE)
                .await
                {
                    tracing::warn!(
                        article_id = article.id,
                        error = %err,
                        "Failed to dispatch article embedding job; scheduled sync will retry",
                    );
                }
            }
        }

        Ok(())
    }
}

async fn prune_orphaned_fulltext() -> laravel::Result<()> {
    db::query!(
        "DELETE FROM article_fulltext
         WHERE NOT EXISTS (
             SELECT 1 FROM articles a WHERE a.id = article_fulltext.article_id
         )"
    )
    .delete()
    .await?;

    Ok(())
}

/// Extracts plain searchable text from article HTML/body content by stripping tags,
/// decoding common entities, and normalizing whitespace.
pub fn extract_searchable_text(body: &str) -> String {
    let mut stripped = String::with_capacity(body.len());
    let mut chars = body.char_indices().peekable();

    while let Some((idx, ch)) = chars.next() {
        if ch == '<' {
            let rest = &body[idx + 1..];
            let starts_tag = rest
                .chars()
                .next()
                .is_some_and(|next| next.is_ascii_alphabetic() || matches!(next, '/' | '!'));

            if starts_tag && let Some(close_offset) = rest.find('>') {
                let tag_inner = &rest[..close_offset];
                let tag_name = tag_inner
                    .split(|c: char| c.is_ascii_whitespace() || c == '/')
                    .next()
                    .unwrap_or("");
                let end_idx = idx + 1 + close_offset;

                while let Some(&(next_idx, _)) = chars.peek() {
                    if next_idx <= end_idx {
                        chars.next();
                    } else {
                        break;
                    }
                }

                if tag_name.eq_ignore_ascii_case("script") || tag_name.eq_ignore_ascii_case("style") {
                    let close_tag = format!("</{}>", tag_name.to_ascii_lowercase());
                    let remaining = &body[end_idx + 1..];
                    if let Some(skip_pos) = remaining.to_ascii_lowercase().find(&close_tag) {
                        let skip_until = end_idx + 1 + skip_pos + close_tag.len();
                        while let Some(&(next_idx, _)) = chars.peek() {
                            if next_idx < skip_until {
                                chars.next();
                            } else {
                                break;
                            }
                        }
                    }
                }

                stripped.push(' ');
                continue;
            }
        }

        stripped.push(ch);
    }

    let decoded = stripped
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'");

    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}
