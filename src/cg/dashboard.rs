//! Stateless Linker component `Dashboard` (`data-linker="dashboard"`): the "建立文章" modal posts
//! here, and the upload card it clears afterwards is the `article_files` render fragment.

use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerMode, LinkerResponse};
use cg_component::runtime::render::RenderInput;
use cg_component::{Component, File, FileDrop, Image, Stack};
use laravel::db::{self, col};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::{Validate, ValidationError};
use laravel::view::Html;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Article, Permission};

/// The render object the dashboard section declares; client state lives under it.
pub const SCOPE: &str = "form";
pub const MODAL: &str = "createFileForm";
pub const FILES_TARGET: &str = "article-files";
pub const FILES_FRAGMENT: &str = "article_files";
/// The files page's "最近上傳的檔案" row, loaded after the page with `data-render-auto`.
pub const RECENT_FILES_FRAGMENT: &str = "recent_files";
const RECENT_FILES: u64 = 8;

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
    const METHODS: &'static [&'static str] = &["store", "deleteArticle"];
    const ALLOWS_REFERER_URLS: &'static [&'static str] = &["/dashboard", "/dashboard/*"];

    async fn call(&mut self, context: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        match method {
            "store" => store(context, args).await,
            "deleteArticle" => delete_article(context, args).await,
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
        .accept(["image/*", ".pdf", "video/*", "audio/*", ".svg"])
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
