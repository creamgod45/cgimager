//! The chunked upload endpoints (PHP `HandlesFileDropUploads`): init → chunk… → complete, plus
//! abort, remove and status. Chunks are appended to a temp file on disk, never held in memory;
//! each chunk's offset must equal the temp file's length, which rejects reordering and replays.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::auth::{Authenticatable, Authenticated};
use laravel::http::{Json, Response, StatusCode, UploadedFile};
use laravel::model::create;
use laravel::prelude::*;
use laravel::session::Session;
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use super::model::{StoredFile, file_type, owner_id};
use super::{config, token};

const TARGET_DIR: &str = "filedrop/files";

/// 2GB，實際限制由前端設定與反向代理決定
const MAX_BYTES: u64 = 2_147_483_648;

/// Chunks being written right now (PHP keeps the count in the cache across FPM workers; this
/// server is one process).
static INFLIGHT: AtomicUsize = AtomicUsize::new(0);

fn json_status(status: StatusCode, body: Value) -> Response {
    (status, Json(body)).into_response()
}

fn forbidden() -> Response {
    json_status(StatusCode::FORBIDDEN, json!({ "message": "invalid upload ticket" }))
}

fn temp_dir() -> PathBuf {
    laravel::config().app.base_path.join(config().temp_path)
}

fn temp_path(upload_id: &str) -> PathBuf {
    temp_dir().join(format!("{upload_id}.part"))
}

fn failed(what: &str) -> impl FnOnce(std::io::Error) -> laravel::Error + '_ {
    move |error| laravel::Error::msg(format!("{what}: {error}"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Init {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required)]
    size: u64,
    #[serde(default)]
    #[validate(max_length(191))]
    mime: Option<String>,
}

/// Opens an upload: the name, size and type go in the ticket, so chunks needn't be trusted.
pub(super) async fn init<U: Authenticatable>(
    session: Session,
    user: Authenticated<U>,
    Valid(input): Valid<Init>,
) -> laravel::Result<Response> {
    if input.size > MAX_BYTES {
        laravel::validation::invalid!(size => format!("The size field must not be greater than {MAX_BYTES}."));
    }
    let mime = input
        .mime
        .filter(|mime| !mime.is_empty())
        .unwrap_or_else(|| "application/octet-stream".to_owned());
    let (upload_id, token) = token::issue(
        &session,
        json!({ "name": input.name, "size": input.size, "mime": mime, "user_id": owner_id(&*user)? }),
    );
    tokio::fs::create_dir_all(temp_dir())
        .await
        .map_err(failed("cannot create the FileDrop temp directory"))?;
    Ok(Json(json!({ "uploadId": upload_id, "token": token, "offset": 0 })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct Chunk {
    #[serde(rename = "uploadId")]
    #[validate(required, uuid)]
    upload_id: String,
    #[validate(required)]
    token: String,
    #[validate(required)]
    offset: u64,
    #[validate(required)]
    chunk: UploadedFile,
}

/// Appends one chunk. A wrong offset answers 409 with the real one, so the browser resumes.
pub(super) async fn chunk(session: Session, Valid(input): Valid<Chunk>) -> laravel::Result<Response> {
    let Some(ticket) = token::verify(&session, &input.upload_id, &input.token) else {
        return Ok(forbidden());
    };
    let path = temp_path(&input.upload_id);
    let current = tokio::fs::metadata(&path).await.map_or(0, |meta| meta.len());
    if input.offset != current {
        return Ok(json_status(
            StatusCode::CONFLICT,
            json!({ "message": "offset mismatch", "offset": current }),
        ));
    }
    let declared = ticket["meta"]["size"].as_u64().unwrap_or(0);
    if current + input.chunk.size() > declared {
        return Ok(json_status(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({ "message": "chunk exceeds declared size" }),
        ));
    }

    INFLIGHT.fetch_add(1, Ordering::SeqCst);
    let appended = async {
        let mut source = tokio::fs::File::open(input.chunk.path()).await?;
        let mut target = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .await?;
        tokio::io::copy(&mut source, &mut target).await?;
        target.flush().await?;
        tokio::fs::metadata(&path).await.map(|meta| meta.len())
    }
    .await;
    // 失敗時也要減回去，否則計數器永久偏高
    INFLIGHT.fetch_sub(1, Ordering::SeqCst);
    let received = appended.map_err(failed("cannot append the upload chunk"))?;

    token::advance(&session, &input.upload_id, received);
    let inflight = INFLIGHT.load(Ordering::SeqCst);
    Ok(Json(json!({
        "offset": received,
        "done": received >= declared,
        "inflight": inflight,
        "busy": inflight >= config().capacity,
    }))
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct Complete {
    #[serde(rename = "uploadId")]
    #[validate(required, uuid)]
    upload_id: String,
    #[validate(required)]
    token: String,
    #[serde(default, rename = "displayName")]
    #[validate(max_length(255))]
    display_name: Option<String>,
}

/// Moves the finished temp file onto the disk and records it.
pub(super) async fn complete<U: Authenticatable>(
    session: Session,
    user: Authenticated<U>,
    Valid(input): Valid<Complete>,
) -> laravel::Result<Response> {
    let Some(ticket) = token::verify(&session, &input.upload_id, &input.token) else {
        return Ok(forbidden());
    };
    let temp = temp_path(&input.upload_id);
    let Ok(metadata) = tokio::fs::metadata(&temp).await else {
        return Ok(json_status(
            StatusCode::NOT_FOUND,
            json!({ "message": "upload not found" }),
        ));
    };
    let meta = &ticket["meta"];
    let declared = meta["size"].as_u64().unwrap_or(0);
    if metadata.len() != declared {
        return Ok(json_status(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({ "message": format!("size mismatch: expected {declared}, got {}", metadata.len()) }),
        ));
    }

    let original = meta["name"].as_str().unwrap_or_default().to_owned();
    let extension = std::path::Path::new(&original)
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| extension.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(str::to_lowercase)
        .unwrap_or_default();
    // 存檔名用隨機字串：使用者控制檔名會導致路徑穿越與覆寫
    let stored = if extension.is_empty() {
        laravel::str::random(40)
    } else {
        format!("{}.{extension}", laravel::str::random(40))
    };
    let relative = format!("{TARGET_DIR}/{stored}");
    let disk_name = config().disk;
    let disk = laravel::storage::disk(&disk_name)?;
    let source = tokio::fs::File::open(&temp)
        .await
        .map_err(failed("cannot open the finished upload"))?;
    disk.write_stream(&relative, ReaderStream::new(source)).await?;
    let _ = tokio::fs::remove_file(&temp).await;
    token::revoke(&session, &input.upload_id);

    let mime = meta["mime"].as_str().unwrap_or("application/octet-stream").to_owned();
    let display = input.display_name.filter(|name| !name.is_empty()).unwrap_or(original);
    let file = create!(StoredFile {
        r#type: file_type(&mime),
        disk: disk_name,
        path: relative,
        filename: stored.clone(),
        extension,
        store_name: stored,
        original_name: display,
        size: metadata.len().to_string(),
        mime_type: mime,
        user_id: meta["user_id"].as_i64().map_or_else(|| owner_id(&*user), Ok)?,
    })
    .await?;

    Ok(Json(json!({
        "id": file.id,
        "name": file.original_name,
        "size": metadata.len(),
        "mime": file.mime_type,
        "url": file.url(),
    }))
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct Abort {
    #[serde(rename = "uploadId")]
    #[validate(required, uuid)]
    upload_id: String,
    #[validate(required)]
    token: String,
}

/// Drops the temp file and the ticket. Answers 200 even for a dead ticket: the browser is only
/// cleaning up.
pub(super) async fn abort(session: Session, Valid(input): Valid<Abort>) -> Response {
    if token::verify(&session, &input.upload_id, &input.token).is_some() {
        let _ = tokio::fs::remove_file(temp_path(&input.upload_id)).await;
        token::revoke(&session, &input.upload_id);
    }
    Json(json!({ "ok": true })).into_response()
}

#[laravel::input]
#[validate(authenticated)]
pub struct Remove {
    #[validate(required)]
    id: i64,
}

/// Deletes one of the user's own files.
pub(super) async fn remove<U: Authenticatable>(
    user: Authenticated<U>,
    Valid(input): Valid<Remove>,
) -> laravel::Result<Response> {
    let file = StoredFile::find(input.id).await?.or_abort(404)?;
    laravel::abort_unless(file.user_id == owner_id(&*user)?, 403)?;
    if let Ok(disk) = laravel::storage::disk(&file.disk) {
        let _ = disk.delete(&file.path).await;
    }
    file.delete().await?;
    Ok(Json(json!({ "ok": true })).into_response())
}

/// How busy uploads are: the browser waits `retryAfter` ms while `busy`.
pub(super) async fn status() -> Response {
    let inflight = INFLIGHT.load(Ordering::SeqCst);
    let capacity = config().capacity;
    let busy = inflight >= capacity;
    Json(json!({
        "ok": true,
        "inflight": inflight,
        "capacity": capacity,
        "busy": busy,
        "retryAfter": if busy { 1500 } else { 0 },
    }))
    .into_response()
}
