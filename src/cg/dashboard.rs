//! Stateless Linker component `Dashboard` (`data-linker="dashboard"`): the "建立文章" modal posts
//! here, and the upload card it clears afterwards is the `article_files` render fragment.

use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{
    Action, Args, FailureKind, LinkerComponent, LinkerContext, LinkerMode, LinkerResponse,
};
use cg_component::runtime::render::RenderInput;
use cg_component::{Component, File, FileDrop, Stack};
use laravel::db::{self, Driver, col};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use laravel::validation::{Validate, ValidationError};
use laravel::view::Html;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::services::AiAssistant;
use crate::jobs::{IndexArticleFulltext, IndexFileFulltext, SEARCH_QUEUE};
use crate::models::{Article, Permission, User};
use crate::services::knowledge_rag;

/// The render object the dashboard section declares; client state lives under it.
pub const SCOPE: &str = "form";
pub const MODAL: &str = "createFileForm";
pub const FILES_TARGET: &str = "article-files";
pub const FILES_FRAGMENT: &str = "article_files";
/// The files page's "最近上傳的檔案" row, loaded after the page with `data-render-auto`.
pub const RECENT_FILES_FRAGMENT: &str = "recent_files";
/// The filter drawer's render object scope, drawer name, and `dom.repeat` template ref.
pub const FILTER_SCOPE: &str = "filter-schema";
pub const FILTER_DRAWER: &str = "filters";
pub const SEARCH_REF: &str = "searchArticles";
pub const AI_DRAWER: &str = "aiAssistant";
pub const AI_REF: &str = "askKnowledge";
/// The dashboard cluster container updated dynamically via `renderBlade` without refreshing the page.
pub const CLUSTER_TARGET: &str = "dashboard-cluster";
pub const ARTICLE_PAGE_FRAGMENT: &str = "dashboard.article_page";
pub const CLUSTER_PAGE_FRAGMENT: &str = "dashboard.cluster_page";
const RECENT_FILES: u64 = 8;
const SEARCH_LIMIT: u64 = 20;

#[derive(Default, Serialize, Deserialize)]
pub struct Dashboard;

#[derive(Deserialize, Validate)]
struct NewArticle {
    #[serde(default)]
    #[validate(
        required.message("請輸入:attribute。"),
        min_length(3).message(":attribute至少要 :min 個字。"),
        label = "文章內容"
    )]
    body: String,
    #[serde(default)]
    #[validate(
        required.message("請選擇:attribute。"),
        one_of("public", "private", "limited_access").message("請選擇有效的:attribute。"),
        label = "權限"
    )]
    permission: String,
    #[serde(default)]
    #[validate(min_items(1).message("請先上傳至少一個檔案。"))]
    attachments: Vec<String>,
}

impl LinkerComponent for Dashboard {
    const ALIAS: &'static str = "dashboard";
    const MODE: LinkerMode = LinkerMode::Stateless;
    const METHODS: &'static [&'static str] = &[
        "store",
        "deleteArticle",
        "searchArticles",
        "viewArticle",
        "askKnowledge",
    ];
    const ALLOWS_REFERER_URLS: &'static [&'static str] = &["/dashboard", "/dashboard/*"];

    async fn call(&mut self, context: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        match method {
            "store" => store(context, args).await,
            "deleteArticle" => delete_article(context, args).await,
            "searchArticles" => search_articles(context, args).await,
            "viewArticle" => view_article(context, args).await,
            "askKnowledge" => ask_knowledge(context, args).await,
            _ => unreachable!("METHODS lists every exposed method"),
        }
    }
}

async fn store(context: &LinkerContext, args: Args) -> laravel::Result<LinkerResponse> {
    let Ok(input) = serde_json::from_value::<NewArticle>(Value::Object(args)) else {
        return Ok(invalid([("body", "表單內容格式不正確。")]));
    };
    match input.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            let errors: Vec<(String, String)> = errors
                .errors()
                .iter()
                .filter_map(|(field, messages)| Some((field.to_string(), messages.first()?.to_string())))
                .collect();
            return Ok(invalid(errors.iter().map(|(f, m)| (f.as_str(), m.as_str()))));
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let user_id: i64 = context
        .user
        .parse()
        .map_err(|_| laravel::Error::msg("Linker 使用者 id 不是整數"))?;
    let ids: Vec<i64> = input.attachments.iter().filter_map(|id| id.parse().ok()).collect();
    let files = StoredFile::query()
        .filter(StoredFile::user_id.eq(user_id))
        .filter(StoredFile::id.is_in(ids.iter().copied()))
        .get()
        .await?;
    if files.len() != input.attachments.len() {
        return Ok(invalid([("attachments", "有檔案不存在或不屬於你，請重新上傳。")]));
    }
    let permission: Permission = serde_json::from_value(json!(input.permission))?;

    let article = db::transaction(async |_| {
        let article = create!(Article {
            user_id,
            body: input.body.trim().to_owned(),
            permission,
            slug: laravel::str::random(16).to_lowercase(),
            is_published: true,
            published_at: Some(laravel::now()),
        })
        .await?;
        article.files().attach(&files).await?;
        Ok(article)
    })
    .await?;

    IndexArticleFulltext {
        article_ids: vec![article.id],
    }
    .dispatch()
    .on_queue(SEARCH_QUEUE)
    .await?;

    let file_ids: Vec<i64> = files.iter().map(|file| file.id).collect();
    if !file_ids.is_empty() {
        IndexFileFulltext { file_ids }.dispatch().on_queue(SEARCH_QUEUE).await?;
    }

    Ok(LinkerResponse::ok()
        .data("article", article.id)
        .then(Action::state_set(SCOPE, MODAL, false))
        .then(Action::reset(None))
        // Fresh: an empty FileDrop has the same fingerprint every time, so without it the second
        // create keeps the old drop (and form.reset blanks its file names).
        .then(Action::render_fragment_fresh(
            &format!("#{FILES_TARGET}"),
            FILES_FRAGMENT,
            json!({}),
        ))
        .then(Action::toast("success", "文章已建立。")))
}

/// Deletes one of the caller's articles with its files: rows in one transaction, then the stored
/// bytes once it commits. A file another article still uses is kept.
async fn delete_article(context: &LinkerContext, args: Args) -> laravel::Result<LinkerResponse> {
    let user_id: i64 = context
        .user
        .parse()
        .map_err(|_| laravel::Error::msg("Linker 使用者 id 不是整數"))?;
    let Some(id) = args.get("article").and_then(Value::as_i64) else {
        return Ok(LinkerResponse::not_found());
    };
    let Some(article) = Article::query()
        .filter(Article::id.eq(id))
        .filter(Article::user_id.eq(user_id))
        .first()
        .await?
    else {
        return Ok(LinkerResponse::not_found());
    };

    let files = article.files().get().await?;
    let removed = db::transaction(async |_| {
        let mut removed = Vec::new();
        for file in files {
            let shared = db::table("article_file")
                .filter(col("file_id").eq(file.id) & col("article_id").ne(id))
                .count()
                .await?;
            if shared == 0 {
                removed.push((file.disk.clone(), file.path.clone()));
                file.delete().await?;
            }
        }
        article.delete().await?;
        Ok(removed)
    })
    .await?;
    for (disk, path) in removed {
        storage::disk(&disk)?.delete(&path).await?;
    }

    Ok(LinkerResponse::ok()
        .then(Action::class(
            &format!("#{}", article_card_id(id)),
            "hidden",
            Some(true),
        ))
        .then(Action::toast("success", "文章已刪除。")))
}

/// The DOM id of an article's card on the files page.
pub fn article_card_id(id: i64) -> String {
    format!("article-{id}")
}

#[derive(db::FromRow)]
struct SearchHit {
    article_id: i64,
    content: String,
    permission: Permission,
    published_at: Option<Timestamp>,
    source_updated_at: Timestamp,
    author: String,
}

async fn search_articles(context: &LinkerContext, args: Args) -> laravel::Result<LinkerResponse> {
    let user_id: i64 = context
        .user
        .parse()
        .map_err(|_| laravel::Error::msg("Linker 使用者 id 不是整數"))?;

    let keyword = args.get("q").and_then(Value::as_str).unwrap_or_default().trim();
    if keyword.chars().count() > 100 {
        return Ok(LinkerResponse::validation([("q", "關鍵字最多 100 個字。")]));
    }

    let status = match args.get("status").and_then(Value::as_str).unwrap_or_default().trim() {
        "" => None,
        "public" => Some(Permission::Public),
        "private" => Some(Permission::Private),
        "limited_access" => Some(Permission::LimitedAccess),
        _ => return Ok(LinkerResponse::validation([("status", "請選擇有效的狀態。")])),
    };

    let from_raw = args.get("from").and_then(Value::as_str).unwrap_or_default();
    let Ok(from_ts) = parse_from_date(from_raw) else {
        return Ok(LinkerResponse::validation([("from", "開始日期格式不正確。")]));
    };

    let driver = db::default_connection()?.driver();
    let mut query = db::table("article_fulltext as f")
        .join("users as u", col("u.id").eq(col("f.user_id")))
        .select([
            "f.article_id",
            "f.content",
            "f.permission",
            "f.published_at",
            "f.source_updated_at",
            "u.name as author",
        ])
        .filter(
            col("f.user_id").eq(user_id)
                | (col("f.is_published").eq(true) & col("f.permission").eq(Permission::Public)),
        );

    if let Some(status) = status {
        query = query.filter(col("f.permission").eq(status));
    }

    if let Some(from_ts) = from_ts {
        query = query.filter(db::raw!("coalesce(f.published_at, f.source_updated_at) >= {from_ts}"));
    }

    if !keyword.is_empty() {
        let like_pattern = format!("%{}%", escape_like(keyword));
        match driver {
            Driver::Postgres => {
                query = query
                    .filter(db::raw!(
                        "(f.search_tsv @@ websearch_to_tsquery('jiebacfg', {keyword})
                          OR f.content ILIKE {like_pattern} ESCAPE '!'
                          OR EXISTS (
                              SELECT 1
                              FROM article_file af
                              JOIN file_fulltext ff ON ff.file_id = af.file_id
                              WHERE af.article_id = f.article_id
                                AND ff.status = 'indexed'
                                AND (
                                    ff.search_tsv @@ websearch_to_tsquery('jiebacfg', {keyword})
                                    OR ff.content ILIKE {like_pattern} ESCAPE '!'
                                )
                          ))"
                    ))
                    .order_by(
                        db::raw!(
                            "GREATEST(
                                ts_rank_cd(f.search_tsv, websearch_to_tsquery('jiebacfg', {keyword})),
                                COALESCE((
                                    SELECT MAX(ts_rank_cd(ff.search_tsv, websearch_to_tsquery('jiebacfg', {keyword})))
                                    FROM article_file af
                                    JOIN file_fulltext ff ON ff.file_id = af.file_id
                                    WHERE af.article_id = f.article_id
                                      AND ff.status = 'indexed'
                                ), 0)
                            )"
                        )
                        .desc(),
                    );
            }
            _ => {
                query = query.filter(db::raw!(
                    "(f.content LIKE {like_pattern} ESCAPE '!'
                      OR EXISTS (
                          SELECT 1
                          FROM article_file af
                          JOIN file_fulltext ff ON ff.file_id = af.file_id
                          WHERE af.article_id = f.article_id
                            AND ff.status = 'indexed'
                            AND ff.content LIKE {like_pattern} ESCAPE '!'
                      ))"
                ));
            }
        }
    }

    let hits: Vec<SearchHit> = query
        .order_by(db::raw!("coalesce(f.published_at, f.source_updated_at)").desc())
        .order_by(col("f.article_id").desc())
        .limit(SEARCH_LIMIT)
        .get()
        .await?;

    let items: Vec<Value> = hits
        .into_iter()
        .map(|hit| {
            let published_on = hit
                .published_at
                .unwrap_or(hit.source_updated_at)
                .strftime("%Y-%m-%d")
                .to_string();
            json!({
                "id": hit.article_id,
                "excerpt": search_excerpt(&hit.content),
                "author": hit.author,
                "permission_label": hit.permission.label(),
                "published_on": published_on,
            })
        })
        .collect();
    let total = items.len();
    let empty_message = if total == 0 {
        "找不到符合條件的文章。"
    } else {
        ""
    };

    let repeat = Action::new(
        "dom.repeat",
        json!({
            "ref": SEARCH_REF,
            "items": {
                "data": items,
                "total": total,
                "empty_message": empty_message,
            },
            "mode": "replace",
        }),
    )
    .map_err(laravel::Error::msg)?;

    Ok(LinkerResponse::ok().data("searchTotal", total).then(repeat))
}

async fn view_article(context: &LinkerContext, args: Args) -> laravel::Result<LinkerResponse> {
    let user_id: i64 = context
        .user
        .parse()
        .map_err(|_| laravel::Error::msg("Linker 使用者 id 不是整數"))?;
    let Some(article_id) = parse_id(args.get("article")) else {
        return Ok(LinkerResponse::not_found());
    };
    let Some(article) = find_visible_article(user_id, article_id).await? else {
        return Ok(LinkerResponse::not_found());
    };

    Ok(LinkerResponse::ok()
        .data("activeArticle", article.id)
        .then(Action::render_fragment(
            &format!("#{CLUSTER_TARGET}"),
            ARTICLE_PAGE_FRAGMENT,
            json!({ "article": article.id.to_string() }),
        ))
        .then(Action::state_set(FILTER_SCOPE, FILTER_DRAWER, false))
        .then(Action::state_set(FILTER_SCOPE, AI_DRAWER, false)))
}

async fn ask_knowledge(context: &LinkerContext, args: Args) -> laravel::Result<LinkerResponse> {
    let user_id: i64 = context
        .user
        .parse()
        .map_err(|_| laravel::Error::msg("Linker 使用者 id 不是整數"))?;

    let question = args.get("question").and_then(Value::as_str).unwrap_or_default().trim();
    if question.is_empty() {
        return Ok(LinkerResponse::validation([("question", "請輸入想查詢的問題。")]));
    }
    if question.chars().count() > 500 {
        return Ok(LinkerResponse::validation([("question", "問題最多 500 個字。")]));
    }

    let config = laravel::config::config().section::<AiAssistant>().clone();
    let result = match knowledge_rag::ask(&config, user_id, question).await {
        Ok(result) => result,
        Err(error) => {
            let message = error.to_string();
            return Ok(LinkerResponse::fail(FailureKind::Service)
                .message(&message)
                .catch(Action::toast("error", &message)));
        }
    };

    let items: Vec<Value> = result
        .sources
        .iter()
        .map(|source| {
            json!({
                "index": source.index,
                "article_id": source.article_id,
                "excerpt": source.excerpt,
                "author": source.author,
                "permission_label": source.permission_label,
                "published_on": source.published_on,
                "attachment_summary": source.attachment_summary,
            })
        })
        .collect();
    let total = items.len();
    let empty_message = if total == 0 {
        "找不到相關的知識庫來源。"
    } else {
        ""
    };

    let model_label = if result.search_mode == "hybrid" {
        format!("{} · Hybrid 語意", result.model)
    } else {
        format!("{} · 全文檢索", result.model)
    };

    let repeat = Action::new(
        "dom.repeat",
        json!({
            "ref": AI_REF,
            "items": {
                "data": items,
                "total": total,
                "answer": result.answer,
                "model": model_label,
                "empty_message": empty_message,
            },
            "mode": "replace",
        }),
    )
    .map_err(laravel::Error::msg)?;

    Ok(LinkerResponse::ok()
        .data("aiAnswer", result.answer)
        .data("aiModel", result.model)
        .data("aiSearchMode", result.search_mode)
        .data("aiSources", total)
        .then(repeat))
}

/// Loads an article the signed-in user may view: either their own or a public published article.
pub async fn find_visible_article(user_id: i64, article_id: i64) -> laravel::Result<Option<Article>> {
    Article::query()
        .with((Article::user, Article::files))
        .filter(Article::id.eq(article_id))
        .filter(
            Article::user_id.eq(user_id)
                | (Article::is_published.eq(true) & Article::permission.eq(Permission::Public)),
        )
        .first()
        .await
}

/// Renders the dashboard cluster switched to the standalone "文章檢視" page mode without a reload.
pub async fn article_page(input: RenderInput) -> laravel::Result<Html> {
    let Some(user_id) = input.user.as_deref().and_then(|id| id.parse::<i64>().ok()) else {
        return Ok(Html::raw(String::new()));
    };
    let Some(user) = User::find(user_id).await? else {
        return Ok(Html::raw(String::new()));
    };
    let Some(article_id) = input.param("article").and_then(|id| id.parse::<i64>().ok()) else {
        return crate::http::handlers::dashboard::render_cluster(Some(&user), "home", None).await;
    };
    let article = find_visible_article(user_id, article_id).await?;
    crate::http::handlers::dashboard::render_cluster(Some(&user), "article", article).await
}

/// Renders the dashboard cluster for `home` or `files` via `renderBlade` without losing drawer state.
pub async fn cluster_page(input: RenderInput) -> laravel::Result<Html> {
    let Some(user_id) = input.user.as_deref().and_then(|id| id.parse::<i64>().ok()) else {
        return Ok(Html::raw(String::new()));
    };
    let user = User::find(user_id).await?;
    let page = match input.param("page") {
        Some("files") => "files",
        _ => "home",
    };
    crate::http::handlers::dashboard::render_cluster(user.as_ref(), page, None).await
}

fn parse_id(value: Option<&Value>) -> Option<i64> {
    value.and_then(|v| v.as_i64().or_else(|| v.as_str()?.parse().ok()))
}

fn parse_from_date(raw: &str) -> Result<Option<Timestamp>, ()> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let date: laravel::time::civil::Date = trimmed.parse().map_err(|_| ())?;
    let ts: Timestamp = format!("{date}T00:00:00Z").parse().map_err(|_| ())?;
    Ok(Some(ts))
}

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(ch, '!' | '%' | '_') {
            escaped.push('!');
        }
        escaped.push(ch);
    }
    escaped
}

fn search_excerpt(content: &str) -> String {
    const LIMIT: usize = 60;
    let mut text: String = content.chars().take(LIMIT).collect();
    if content.chars().count() > LIMIT {
        text.push('…');
    }
    if text.is_empty() {
        "（無內文）".to_owned()
    } else {
        text
    }
}

/// Field errors paint under their inputs; FileDrop's inputs are `attachments[]`, so its message
/// also goes out as a toast.
fn invalid<'a>(errors: impl IntoIterator<Item = (&'a str, &'a str)>) -> LinkerResponse {
    let errors: Vec<(&str, &str)> = errors.into_iter().collect();
    let attachment = errors
        .iter()
        .find(|(field, _)| *field == "attachments")
        .map(|(_, message)| *message);
    let response = LinkerResponse::validation(errors.iter().copied());
    match attachment {
        Some(message) => response.catch(Action::toast("error", message)),
        None => response,
    }
}

/// The upload field of the article form.
pub fn attachments_drop() -> FileDrop {
    FileDrop::new("attachments")
        .id("attachments-drop")
        .multiple(10)
        .concurrency(3)
        .preview(true, true, true)
        .grid()
        .accept([
            "image/*", ".pdf", ".txt", ".md", ".csv", ".json", ".docx", ".pptx", ".xlsx", ".xls", ".ods", "video/*",
            "audio/*", ".svg",
        ])
        .max_size("10GB")
        .locale("zh_TW")
}

/// A fresh, empty upload field, swapped in after an article is created.
pub async fn article_files(_input: RenderInput) -> laravel::Result<Html> {
    Ok(Html::raw(attachments_drop().render().into_string()))
}

/// The signed-in user's latest uploads, newest first: images as thumbnails, other files as links.
pub async fn recent_files(input: RenderInput) -> laravel::Result<Html> {
    let Some(user_id) = input.user.as_deref().and_then(|id| id.parse::<i64>().ok()) else {
        return Ok(Html::raw(String::new()));
    };
    let files = StoredFile::query()
        .filter(StoredFile::user_id.eq(user_id))
        .order_by(StoredFile::id.desc())
        .limit(RECENT_FILES)
        .get()
        .await?;
    if files.is_empty() {
        return Ok(Html::raw(
            r#"<p class="text-sm text-slate-500">還沒有上傳的檔案。</p>"#.to_owned(),
        ));
    }

    let mut row = Stack::new().direction("row").gap("sm").wrap(true);
    for file in &files {
        let url = file_url(file).await?;
        row = row.push(
            File::new(file.name(), url)
                .size_bytes(file.size.parse().unwrap_or(0))
                .mime_type(file.mime_type.clone())
                .variant("compact"),
        );
    }
    Ok(row.render())
}

/// Files on the `public` disk have a direct URL; anything else gets a short-lived signed one.
pub async fn file_url(file: &StoredFile) -> laravel::Result<String> {
    match file.url() {
        Some(url) => Ok(url),
        None => storage::disk(&file.disk)?.temporary_url(&file.path, 5.minutes()).await,
    }
}
