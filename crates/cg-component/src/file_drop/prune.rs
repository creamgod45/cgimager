//! PHP `FileDropPruneCommand`: removes `.part` files that interrupted uploads left behind.

use std::path::Path;
use std::time::{Duration, SystemTime};

use laravel::console::{Console, command};

/// What a prune pass removed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PruneReport {
    pub removed: usize,
    pub bytes: u64,
    pub dir_missing: bool,
}

/// Removes the `.part` files in `dir` last written more than `minutes` before `now`.
///
/// # Errors
///
/// When the directory can't be read.
pub async fn prune_stale_uploads(dir: &Path, minutes: u64, now: SystemTime) -> laravel::Result<PruneReport> {
    if !tokio::fs::try_exists(dir).await.unwrap_or(false) {
        return Ok(PruneReport {
            dir_missing: true,
            ..PruneReport::default()
        });
    }
    let unreadable = |error: std::io::Error| laravel::Error::msg(format!("cannot read {}: {error}", dir.display()));
    let cutoff = now.checked_sub(Duration::from_secs(minutes.saturating_mul(60)));
    let mut entries = tokio::fs::read_dir(dir).await.map_err(unreadable)?;
    let mut report = PruneReport::default();

    while let Some(entry) = entries.next_entry().await.map_err(unreadable)? {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("part") {
            continue;
        }
        let Ok(meta) = entry.metadata().await else {
            continue;
        };
        // 用最後寫入時間判斷：大檔案可能傳很久，只要還在寫就不該清掉
        let recent = matches!((meta.modified(), cutoff), (Ok(modified), Some(cutoff)) if modified > cutoff);
        if !meta.is_file() || recent {
            continue;
        }
        if tokio::fs::remove_file(&path).await.is_ok() {
            report.removed += 1;
            report.bytes += meta.len();
        }
    }
    Ok(report)
}

/// Remove stale FileDrop chunk files.
#[command("filedrop:prune")]
pub async fn filedrop_prune(
    /// 保留幾分鐘，預設讀 FILEDROP_PRUNE_AFTER（180）
    #[arg(long)]
    minutes: Option<u64>,
    console: &mut Console,
) -> laravel::Result<()> {
    let config = super::config();
    let minutes = minutes
        .filter(|&minutes| minutes > 0)
        .unwrap_or(config.prune_after.max(1));
    let dir = laravel::config().app.base_path.join(&config.temp_path);
    let report = prune_stale_uploads(&dir, minutes, SystemTime::now()).await?;

    if report.dir_missing {
        console.info("沒有暫存目錄，不需要清理。");
    } else {
        console.info(format!(
            "清掉 {} 個暫存檔，釋放 {} bytes。",
            report.removed, report.bytes
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn removes_only_stale_part_files() {
        let dir = std::env::temp_dir().join(format!("cg-filedrop-prune-{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        tokio::fs::write(dir.join("old.part"), b"12345").await.unwrap();
        tokio::fs::write(dir.join("keep.txt"), b"x").await.unwrap();

        let fresh = prune_stale_uploads(&dir, 60, SystemTime::now()).await.unwrap();
        assert_eq!(fresh.removed, 0);

        let later = SystemTime::now() + Duration::from_secs(2 * 3600);
        let report = prune_stale_uploads(&dir, 60, later).await.unwrap();
        assert_eq!((report.removed, report.bytes), (1, 5));
        assert!(dir.join("keep.txt").exists());

        tokio::fs::remove_dir_all(&dir).await.unwrap();
        assert!(prune_stale_uploads(&dir, 60, later).await.unwrap().dir_missing);
    }
}
