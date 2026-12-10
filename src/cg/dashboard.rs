//! Stateless Linker component `Dashboard` (`data-linker="dashboard"`): the "建立文章" modal posts
//! here, and the upload card it clears afterwards is the `article_files` render fragment.

use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerMode, LinkerResponse};
use cg_component::runtime::render::RenderInput;
use cg_component::{Component, FileDrop};
use laravel::db;
use laravel::model::create;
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
    const METHODS: &'static [&'static str] = &["store"];
    const ALLOWS_REFERER_URLS: &'static [&'static str] = &["/dashboard", "/dashboard/*"];

    async fn call(&mut self, context: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        match method {
            "store" => store(context, args).await,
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
        .then(Action::render_fragment(
            &format!("#{FILES_TARGET}"),
            FILES_FRAGMENT,
            json!({}),
        ))
        .then(Action::toast("success", "文章已建立。")))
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
