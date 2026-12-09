use std::fs;
use std::time::{Duration, SystemTime};

use laravel::console::{Console, command};

use crate::jobs::pos_report_export::export_dir;

/// Deletes generated report files that are past their retention window.
///
/// `export_requests` is the audit trail of who exported what, so it is never pruned here. Only the
/// files on disk expire — the PDFs and status JSON are written per request and are not read again
/// once the user has downloaded them.
#[command("exports:prune")]
pub async fn exports_prune(
    /// Delete files older than this many days.
    #[arg(long, default_value_t = 7)]
    days: u64,
    console: &mut Console,
) -> laravel::Result<()> {
    let dir = export_dir();
    if !dir.exists() {
        console.info(format!("Tidak ada direktori export di {}.", dir.display()));
        return Ok(());
    }

    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(days.saturating_mul(86_400)))
        .unwrap_or(SystemTime::UNIX_EPOCH);

    let entries = fs::read_dir(&dir).map_err(|_| laravel::abort(500))?;
    let mut removed = 0_usize;
    let mut freed = 0_u64;

    for entry in entries {
        let entry = entry.map_err(|_| laravel::abort(500))?;
        let metadata = entry.metadata().map_err(|_| laravel::abort(500))?;
        if !metadata.is_file() {
            continue;
        }
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        if modified >= cutoff {
            continue;
        }

        fs::remove_file(entry.path()).map_err(|_| laravel::abort(500))?;
        removed += 1;
        freed += metadata.len();
    }

    if removed == 0 {
        console.info(format!(
            "Tidak ada file export lebih dari {days} hari di {}.",
            dir.display()
        ));
    } else {
        console.info(format!(
            "Menghapus {removed} file export lebih dari {days} hari ({} KB) dari {}.",
            freed / 1024,
            dir.display()
        ));
    }

    Ok(())
}
