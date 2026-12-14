use laravel::db;
use laravel::str::Uuid;
use laravel::time::civil::Date;

/// Lowercased, trimmed poli identifier used as the counter key. Empty values fall back to `umum`
/// so a branch without an explicit poli still gets sequential numbers.
pub fn poli_key(poli_name: Option<&str>) -> String {
    poli_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| "umum".to_string())
}

pub fn default_poli_for_purpose(purpose: &str) -> &'static str {
    match purpose {
        "doctor" => "Poli Dokter Kecantikan",
        "treatment" => "Ruang Perawatan / Facial",
        "pharmacy" => "Apotek",
        _ => "Poli Umum",
    }
}

pub fn queue_code(poli_name: Option<&str>, number: i32) -> String {
    let Some(poli_name) = poli_name.map(str::trim).filter(|name| !name.is_empty()) else {
        return format!("ANT{number:03}");
    };
    let prefix = match poli_key(Some(poli_name)).as_str() {
        "poli umum" => "PUM",
        "poli dokter kecantikan" => "PDK",
        "ruang perawatan / facial" => "RPF",
        "poli gigi" => "PGG",
        "apotek" => "APT",
        other => return format!("{}-{number:03}", other.to_uppercase()),
    };
    format!("{prefix}{number:03}")
}

/// Allocates the next queue number for a branch/poli/business date inside the caller's
/// transaction. The upsert serialises concurrent registrations, replacing `MAX(queue_number)+1`.
pub async fn next_queue_number(
    tx: &mut db::AnyTransaction<'_>,
    branch_id: Uuid,
    poli_key: &str,
    business_date: Date,
) -> laravel::Result<i32> {
    let counter_id = laravel::str::uuid7();
    let now = laravel::now();
    let next_seq: i64 = db::query!(
        tx,
        "INSERT INTO visit_queue_counters
            (id, branch_id, poli_key, business_date, last_number, created_at, updated_at)
         VALUES ({counter_id}, {branch_id}, {poli_key}, {business_date}, 1, {now}, {now})
         ON CONFLICT (branch_id, poli_key, business_date)
         DO UPDATE SET last_number = visit_queue_counters.last_number + 1, updated_at = {now}
         RETURNING last_number"
    )
    .scalar()
    .await?
    .unwrap_or(1);

    Ok(i32::try_from(next_seq).unwrap_or(i32::MAX))
}

/// Visit status only advances when it is still at or behind the expected step, so concurrent
/// callers cannot move a completed visit backwards.
pub async fn advance_visit_status(
    tx: &mut db::AnyTransaction<'_>,
    visit_id: Uuid,
    from: &[&str],
    to: &str,
) -> laravel::Result<u64> {
    let now = laravel::now();
    db::query!(
        tx,
        "UPDATE visits SET status = {to}, updated_at = {now}
         WHERE id = {visit_id} AND status IN ({...from})"
    )
    .update()
    .await
}
