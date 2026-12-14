mod inspire;
pub mod serve_all;
mod sync_article_fulltext;
mod sync_file_fulltext;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::jobs::{SyncArticleFulltext, SyncFileFulltext};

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
}
