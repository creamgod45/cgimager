use cg_component::file_drop::StoredFile;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

#[model(table = "file_fulltext")]
pub struct FileFulltext {
    pub id: i64,
    pub file_id: i64,
    pub user_id: i64,
    pub extractor: String,
    #[default]
    pub content_format: String,
    pub content: String,
    #[default]
    pub status: String,
    pub error: Option<String>,
    pub source_updated_at: Option<Timestamp>,
    pub indexed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub file: BelongsTo<StoredFile>,
}
