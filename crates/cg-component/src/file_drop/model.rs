//! PHP `App\Models\File`: a file FileDrop finished uploading (`file` table).

use laravel::auth::Authenticatable;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[model(table = "file")]
pub struct StoredFile {
    pub id: i64,
    pub r#type: String,
    pub disk: String,
    pub path: String,
    pub filename: String,
    pub extension: String,
    pub store_name: String,
    pub original_name: String,
    pub size: String,
    pub mime_type: String,
    pub user_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl StoredFile {
    /// The user's files, newest first.
    ///
    /// # Errors
    ///
    /// When the query fails, or the user's id isn't an integer.
    pub async fn owned_by<U: Authenticatable>(user: &U) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::user_id.eq(owner_id(user)?))
            .order_by(Self::id.desc())
            .get()
            .await
    }

    /// The files with these ids that belong to the user, for ids a form submitted: ids of other
    /// users' files, or of files that don't exist, are left out.
    ///
    /// # Errors
    ///
    /// When the query fails, or the user's id isn't an integer.
    pub async fn owned<U: Authenticatable>(ids: &[i64], user: &U) -> laravel::Result<Vec<Self>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        Self::query()
            .filter(Self::user_id.eq(owner_id(user)?))
            .filter(Self::id.is_in(ids.iter().copied()))
            .order_by(Self::id.asc())
            .get()
            .await
    }

    /// The name users see: the display name, else the stored file name.
    #[must_use]
    pub fn name(&self) -> &str {
        if self.original_name.is_empty() {
            &self.filename
        } else {
            &self.original_name
        }
    }

    /// The public URL on the `public` disk.
    #[must_use]
    pub fn url(&self) -> Option<String> {
        (!self.path.is_empty() && self.disk == "public")
            .then(|| format!("/storage/{}", self.path.trim_start_matches('/')))
    }

    /// What FileDrop shows for an already attached file (PHP `toFileDropArray`).
    #[must_use]
    pub fn to_file_drop(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name(),
            "size": self.size.parse::<u64>().unwrap_or(0),
            "mime": self.mime_type,
            "url": self.url(),
        })
    }
}

/// The owner's id as stored in `file.user_id`.
pub(super) fn owner_id<U: Authenticatable>(user: &U) -> laravel::Result<i64> {
    let id = serde_json::to_value(user.auth_id()).ok();
    id.as_ref()
        .and_then(|id| id.as_i64().or_else(|| id.as_str()?.parse().ok()))
        .ok_or_else(|| laravel::Error::msg("FileDrop 需要整數的使用者 id"))
}

/// The `file.type` enum from a MIME type.
pub(super) fn file_type(mime: &str) -> &'static str {
    if mime.starts_with("image/") {
        "image"
    } else if mime.starts_with("video/") {
        "video"
    } else if mime.starts_with("audio/") {
        "audio"
    } else if ["pdf", "word", "excel", "text"].iter().any(|kind| mime.contains(kind)) {
        "document"
    } else if ["zip", "tar", "rar", "7z"].iter().any(|kind| mime.contains(kind)) {
        "archive"
    } else {
        "other"
    }
}
