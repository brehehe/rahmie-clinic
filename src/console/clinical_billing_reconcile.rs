use laravel::console::{Console, command};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::clinical::lock_visit;
use crate::actions::pharmacy_pos::{TreatmentBillingPrice, bill_treatment_order};
use crate::actions::rbac::{require_branch_access, require_permission};
use crate::models::{TreatmentOrder, User, Visit};

/// Inspects billing links for one clinical visit and recovers an isolated unbilled treatment order.
#[command("clinical:reconcile-billing")]
pub async fn reconcile(
    /// Visit UUID from the clinical worklist.
    #[arg(long)]
    visit: Uuid,
    /// Completed treatment order UUID to recover after checking the original bill and receipts.
    #[arg(long, requires_all = ["expected_total", "actor"])]
    apply_order: Option<Uuid>,
    /// Confirmed original charge for this order, equal to the stored treatment snapshot.
    #[arg(long, requires = "apply_order")]
    expected_total: Option<Decimal>,
    /// Active user with invoice creation permission and access to the visit's branch.
    #[arg(long, requires = "apply_order")]
    actor: Option<Uuid>,
    console: &mut Console,
) -> laravel::Result<u8> {
    if let (Some(order_id), Some(total), Some(actor)) = (apply_order, expected_total, actor) {
        return match recover_treatment_bill(visit, order_id, total, actor).await? {
            Recovery::Created(invoice_id) => {
                console.line(format!("Tagihan diterbitkan: {invoice_id}"));
                Ok(0)
            }
            Recovery::AlreadyLinked => {
                console.line("Tindakan sudah memiliki tautan invoice lengkap.");
                Ok(0)
            }
            Recovery::Review(reason) => {
                console.error(reason);
                Ok(1)
            }
        };
    }

    let record = Visit::query()
        .filter(Visit::id.eq(visit))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Kunjungan tidak ditemukan."))?;
    console.line(format!("Kunjungan {} · status {}", record.id, record.status));

    let treatments = db::query!(
        "SELECT ord.id, COUNT(item.id)::bigint AS item_count,
            COUNT(*) FILTER (WHERE EXISTS (
                SELECT 1 FROM invoice_items line JOIN invoices bill ON bill.id = line.invoice_id
                WHERE line.item_type = 'treatment' AND line.source_id = item.id AND bill.visit_id = {visit}
            ))::bigint AS linked_count,
            COALESCE(SUM(item.subtotal), 0) AS snapshot_total
         FROM treatment_orders ord
         LEFT JOIN treatment_order_items item ON item.treatment_order_id = ord.id
         WHERE ord.visit_id = {visit} AND ord.status = 'completed'
         GROUP BY ord.id ORDER BY ord.id"
    )
    .select()
    .await?;
    for row in treatments {
        let id: Uuid = row.try_get("id")?;
        let items: i64 = row.try_get("item_count")?;
        let linked: i64 = row.try_get("linked_count")?;
        let total: Decimal = row.try_get("snapshot_total")?;
        console.line(format!(
            "Tindakan {id} · {linked}/{items} baris tertaut · snapshot Rp {total}"
        ));
    }

    let prescriptions = db::query!(
        "SELECT rx.id, rx.status,
            COUNT(DISTINCT ord.id)::bigint AS order_count,
            COUNT(item.id)::bigint AS item_count,
            COUNT(*) FILTER (WHERE EXISTS (
                SELECT 1 FROM invoice_items line JOIN invoices bill ON bill.id = line.invoice_id
                WHERE line.item_type = 'pharmacy' AND line.source_id = item.id AND bill.visit_id = {visit}
            ))::bigint AS linked_count
         FROM prescriptions rx
         LEFT JOIN pharmacy_orders ord ON ord.prescription_id = rx.id
         LEFT JOIN pharmacy_order_items item ON item.pharmacy_order_id = ord.id
         WHERE rx.visit_id = {visit} AND rx.status <> 'cancelled'
         GROUP BY rx.id ORDER BY rx.id"
    )
    .select()
    .await?;
    for row in prescriptions {
        let id: Uuid = row.try_get("id")?;
        let status: String = row.try_get("status")?;
        let orders: i64 = row.try_get("order_count")?;
        let items: i64 = row.try_get("item_count")?;
        let linked: i64 = row.try_get("linked_count")?;
        console.line(format!(
            "Resep {id} · {status} · {orders} order apotek · {linked}/{items} baris tertaut"
        ));
    }

    let invoices =
        db::query!("SELECT id, status, grand_total, paid_amount FROM invoices WHERE visit_id = {visit} ORDER BY id")
            .select()
            .await?;
    for row in invoices {
        let id: Uuid = row.try_get("id")?;
        let status: String = row.try_get("status")?;
        let total: Decimal = row.try_get("grand_total")?;
        let paid: Decimal = row.try_get("paid_amount")?;
        console.line(format!(
            "Invoice {id} · {status} · total Rp {total} · dibayar Rp {paid}"
        ));
    }
    console.line("Pemeriksaan baca-saja selesai.");
    Ok(0)
}

enum Recovery {
    Created(Uuid),
    AlreadyLinked,
    Review(&'static str),
}

async fn recover_treatment_bill(
    visit_id: Uuid,
    order_id: Uuid,
    expected_total: Decimal,
    actor_id: Uuid,
) -> laravel::Result<Recovery> {
    db::transaction(async |tx| {
        lock_visit(visit_id).await?;
        let visit = Visit::query().filter(Visit::id.eq(visit_id)).first().await?
            .ok_or_else(|| laravel::abort(404))?;
        let branch_id = visit.branch_id;
        User::query()
            .filter(User::id.eq(actor_id) & User::is_active.eq(true) & User::deleted_at.is_null())
            .first().await?
            .ok_or_else(|| laravel::Error::msg("Akun petugas tidak aktif atau tidak ada."))?;
        require_branch_access(actor_id, branch_id).await?;
        require_permission(actor_id, "invoices.create").await?;

        let order = TreatmentOrder::query()
            .filter(TreatmentOrder::id.eq(order_id) & TreatmentOrder::visit_id.eq(visit_id))
            .first().await?
            .ok_or_else(|| laravel::abort(404))?;
        if order.status != "completed" || order.branch_id != branch_id || order.patient_id != visit.patient_id {
            return Ok(Recovery::Review("Order harus selesai dan sesuai dengan pasien serta cabang kunjungan."));
        }

        let row = db::query!(
            tx,
            "SELECT COUNT(*)::bigint AS item_count,
                COUNT(*) FILTER (WHERE EXISTS (
                    SELECT 1 FROM invoice_items line JOIN invoices bill ON bill.id = line.invoice_id
                    WHERE line.source_id = item.id AND line.item_type = 'treatment' AND bill.visit_id = {visit_id}
                ))::bigint AS linked_count,
                COUNT(*) FILTER (WHERE EXISTS (
                    SELECT 1 FROM invoice_items line WHERE line.source_id = item.id AND line.item_type = 'treatment'
                ))::bigint AS billed_count,
                COALESCE(SUM(item.subtotal), 0) AS snapshot_total,
                COALESCE(BOOL_AND(item.status = 'completed' AND item.qty > 0
                    AND item.unit_price_snapshot >= 0 AND item.discount_amount = 0
                    AND item.subtotal = item.qty * item.unit_price_snapshot), FALSE) AS valid_snapshot
             FROM treatment_order_items item WHERE item.treatment_order_id = {order_id}"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(500))?;
        let item_count: i64 = row.try_get("item_count")?;
        if item_count > 0 && row.try_get::<i64>("linked_count")? == item_count {
            return Ok(Recovery::AlreadyLinked);
        }
        if row.try_get::<i64>("billed_count")? > 0 {
            return Ok(Recovery::Review("Ada baris yang sudah tertagih. Tinjau invoice lama secara manual."));
        }
        let total: Decimal = row.try_get("snapshot_total")?;
        if !row.try_get::<bool>("valid_snapshot")? || total <= Decimal::from(0) || total != expected_total {
            return Ok(Recovery::Review("Nilai yang dikonfirmasi harus sama dengan snapshot positif yang lengkap."));
        }

        let patient_id = visit.patient_id;
        let company_id = visit.company_id;
        let checked_in_at = visit.checked_in_at;
        let isolated: bool = db::query!(
            tx,
            "SELECT
                EXISTS (SELECT 1 FROM medical_records mr WHERE mr.visit_id = {visit_id} AND mr.status = 'finalized')
                AND NOT EXISTS (
                    SELECT 1 FROM treatment_orders o
                    WHERE o.visit_id = {visit_id} AND o.id <> {order_id} AND o.status <> 'cancelled'
                )
                AND NOT EXISTS (SELECT 1 FROM prescriptions rx WHERE rx.visit_id = {visit_id} AND rx.status <> 'cancelled')
                AND NOT EXISTS (SELECT 1 FROM pharmacy_orders po WHERE po.visit_id = {visit_id})
                AND NOT EXISTS (SELECT 1 FROM invoices bill WHERE bill.visit_id = {visit_id})
                AND NOT EXISTS (
                    SELECT 1 FROM invoices bill
                    JOIN invoice_items line ON line.invoice_id = bill.id
                    WHERE bill.company_id = {company_id} AND bill.patient_id = {patient_id}
                      AND bill.visit_id IS NULL AND bill.created_at >= {checked_in_at}
                      AND line.item_type = 'treatment' AND line.source_id IN (
                          SELECT item.treatment_id FROM treatment_order_items item WHERE item.treatment_order_id = {order_id}
                      )
                )"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !isolated || !matches!(visit.status.as_str(), "examined" | "in_treatment") {
            return Ok(Recovery::Review("Kunjungan atau riwayat tagihan perlu diperiksa manual sebelum pemulihan."));
        }

        let invoice = Box::pin(bill_treatment_order(&order, actor_id, TreatmentBillingPrice::Snapshot))
            .await?
            .ok_or_else(|| laravel::abort(409))?;
        record_audit_log(AuditEntry {
            company_id: Some(company_id),
            branch_id: Some(branch_id),
            actor_id: Some(actor_id),
            action: "invoice.clinical_billing_reconciled".into(),
            resource_type: "invoice".into(),
            resource_id: Some(invoice.id),
            request_id: None,
            before_data: None,
            after_data: Some(json!({ "visit_id": visit_id, "treatment_order_id": order_id, "confirmed_total": total })),
            ip_address: None,
            user_agent: None,
            reason: Some("Pemulihan dari snapshot tindakan".into()),
        }).await?;

        Ok(Recovery::Created(invoice.id))
    })
    .await
}
