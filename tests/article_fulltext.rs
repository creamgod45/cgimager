use app::jobs::{IndexArticleFulltext, SEARCH_QUEUE, SyncArticleFulltext, extract_searchable_text};
use app::models::{Article, ArticleFulltext, Permission, User};
use laravel::db::{self, Driver};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue;
use laravel::testing::prelude::*;

async fn user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Taylor",
        email: email,
        password: "secret"
    })
    .await
}

async fn article(owner: &User, body: &str, permission: Permission, is_published: bool) -> laravel::Result<Article> {
    create!(Article {
        user_id: owner.id,
        body: body,
        permission: permission,
        slug: laravel::str::random(16).to_lowercase(),
        is_published: is_published,
        published_at: is_published.then(|| laravel::now().timestamp()),
    })
    .await
}

#[laravel::test]
async fn sync_indexes_existing_article_content_and_updates_on_change(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let mut first = article(
        &owner,
        "<p>PostgreSQL 全文檢索</p><p>繁體中文 &amp; 索引優化</p>",
        Permission::Public,
        true,
    )
    .await?;
    let second = article(&owner, "私人草稿內容", Permission::Private, false).await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();

    assert_eq!(ArticleFulltext::query().count().await?, 2);

    let first_index = ArticleFulltext::query()
        .filter(ArticleFulltext::article_id.eq(first.id))
        .first()
        .await?
        .expect("indexed first article");
    assert_eq!(first_index.user_id, owner.id);
    assert_eq!(first_index.permission, Permission::Public);
    assert!(first_index.is_published);
    assert_eq!(first_index.content, "PostgreSQL 全文檢索 繁體中文 & 索引優化");
    assert_eq!(first_index.source_updated_at, first.updated_at);

    if db::default_connection()?.driver() == Driver::Postgres {
        let matched = db::query!(
            "SELECT article_id
             FROM article_fulltext
             WHERE is_published = true
               AND permission = 'public'
               AND search_tsv @@ websearch_to_tsquery('jiebacfg', '全文檢索')"
        )
        .scalar::<i64>()
        .await?;
        assert_eq!(matched, Some(first.id));
    }

    let second_index = ArticleFulltext::query()
        .filter(ArticleFulltext::article_id.eq(second.id))
        .first()
        .await?
        .expect("indexed second article");
    assert_eq!(second_index.permission, Permission::Private);
    assert!(!second_index.is_published);
    assert_eq!(second_index.content, "私人草稿內容");

    app.travel(2.minutes());
    update!(first {
        body: "<p>更新後的文章內容</p>"
    })
    .await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();

    assert_eq!(ArticleFulltext::query().count().await?, 2);
    let refreshed = ArticleFulltext::query()
        .filter(ArticleFulltext::article_id.eq(first.id))
        .first()
        .await?
        .expect("refreshed first article");
    assert_eq!(refreshed.content, "更新後的文章內容");
    assert_eq!(refreshed.source_updated_at, first.updated_at);

    Ok(())
}

#[laravel::test]
async fn sync_dispatches_queued_index_jobs_only_for_stale_articles(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let mut first = article(&owner, "第一篇", Permission::Public, true).await?;
    let second = article(&owner, "第二篇", Permission::Public, true).await?;

    app.job(IndexArticleFulltext {
        article_ids: vec![first.id],
    })
    .await
    .assert_succeeded();

    let queue = queue::fake();
    app.job(SyncArticleFulltext).await.assert_succeeded();

    queue.assert_pushed_times::<IndexArticleFulltext>(1);
    queue.assert_pushed_where::<IndexArticleFulltext>(|job| {
        job.queue() == SEARCH_QUEUE && job.article_ids == vec![second.id]
    });

    drop(queue);
    app.job(IndexArticleFulltext {
        article_ids: vec![second.id],
    })
    .await
    .assert_succeeded();

    let queue = queue::fake();
    app.job(SyncArticleFulltext).await.assert_succeeded();
    queue.assert_not_pushed::<IndexArticleFulltext>();

    app.travel(1.minutes());
    update!(first {
        body: "第一篇更新"
    })
    .await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();
    queue.assert_pushed_times::<IndexArticleFulltext>(1);
    queue.assert_pushed_where::<IndexArticleFulltext>(|job| {
        job.queue() == SEARCH_QUEUE && job.article_ids == vec![first.id]
    });

    Ok(())
}

#[laravel::test]
async fn sync_prunes_deleted_articles_from_fulltext(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let doomed = article(&owner, "即將刪除的文章", Permission::Public, true).await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();
    assert_eq!(ArticleFulltext::query().count().await?, 1);

    doomed.delete().await?;
    app.job(SyncArticleFulltext).await.assert_succeeded();

    assert_eq!(ArticleFulltext::query().count().await?, 0);
    Ok(())
}

#[test]
fn extract_searchable_text_strips_html_and_normalizes_whitespace() {
    let raw = "<style>.a{color:red}</style><p>你好&nbsp;&nbsp;<strong>世界</strong></p><script>alert(1)</script><div>1 < 2 &amp; 3 &gt; 2</div>";
    assert_eq!(extract_searchable_text(raw), "你好 世界 1 < 2 & 3 > 2");
}
