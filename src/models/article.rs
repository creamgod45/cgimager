use cg_component::file_drop::StoredFile;
use laravel::db::Builder;
use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Public,
    Private,
    LimitedAccess,
}

impl Permission {
    pub const OPTIONS: [(&'static str, &'static str); 3] =
        [("public", "公開"), ("private", "私人"), ("limited_access", "限定公開")];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Public => "公開",
            Self::Private => "私人",
            Self::LimitedAccess => "限定公開",
        }
    }
}

#[model]
pub struct Article {
    pub id: i64,
    pub user_id: i64,
    pub body: String,
    pub permission: Permission,
    pub slug: String,
    #[default]
    pub is_published: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[belongs_to_many(table = "article_file", related_join_key = "file_id")]
    pub files: BelongsToMany<StoredFile>,
}

impl Article {
    /// Articles anyone may see: public and published.
    pub fn shared(query: Builder<Self>) -> Builder<Self> {
        query.filter(Self::permission.eq(Permission::Public) & Self::is_published.eq(true))
    }
}
