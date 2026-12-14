mod clinical_billing_reconcile;
mod clinical_photos_migrate;
pub mod db_verify;
mod dummy_transactions;
mod exports_prune;
mod inspire;
mod reports_reconcile;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // The daily rollup tables drift as soon as a write path misses them. Comparing them every night
    // catches the gap while it is one day wide instead of at month-end close.
    schedule.command("reports:reconcile").daily_at("02:15");

    // Exported PDFs are read once by the user and then never again; keep a week of them.
    schedule.command("exports:prune").daily_at("03:00");
}
