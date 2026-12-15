mod inspire;
pub mod serve_all;
mod sync_article_fulltext;
mod sync_file_fulltext;
mod sync_knowledge_embeddings;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::jobs::{SyncArticleFulltext, SyncFileFulltext, SyncKnowledgeEmbeddings};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .job(SyncArticleFulltext)
        .every_five_minutes()
        .without_overlapping_for(10.minutes())
        .on_one_runner();
    schedule
        .job(SyncFileFulltext)
        .every_five_minutes()
        .without_overlapping_for(10.minutes())
        .on_one_runner();
    schedule
        .job(SyncKnowledgeEmbeddings)
        .every_ten_minutes()
        .without_overlapping_for(15.minutes())
        .on_one_runner();
}
