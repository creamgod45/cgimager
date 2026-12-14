use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Article, Permission};

#[model(table = "article_fulltext")]
pub struct ArticleFulltext {
    pub id: i64,
    pub article_id: i64,
    pub user_id: i64,
    pub permission: Permission,
    #[default]
    pub is_published: bool,
    pub published_at: Option<Timestamp>,
    pub content: String,
    pub source_updated_at: Timestamp,
    pub indexed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
}
