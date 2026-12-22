use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::pharmacy_pos::{TreatmentBillingPrice, bill_treatment_order};
use crate::actions::rbac::{require_branch_access, require_permission};
use crate::models::{Branch, Commission, Treatment, TreatmentCategory, TreatmentOrder, TreatmentOrderItem};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentOrderRow {
    pub id: String,
    pub order_number: String,
    pub status: String,
    pub patient_name: String,
    pub patient_code: String,
    pub doctor_name: String,
    pub items_summary: String,
    pub requires_doctor: bool,
    pub total_amount: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutorOption {
    pub id: String,
    pub name: String,
    pub role_label: String,
    pub is_doctor: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentsSummary {
    pub pending: i64,
    pub in_progress: i64,
    pub completed: i64,
    pub total: i64,
}

pub struct TreatmentOrdersPageData {
    pub orders: Vec<TreatmentOrderRow>,
    pub executors: Vec<ExecutorOption>,
    pub summary: TreatmentsSummary,
    pub branch_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasterTreatmentRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub category_id: Option<String>,
    pub category_name: String,
    pub service_type: String,
    pub base_price: f64,
    pub commission_rate: f64,
    pub recommendation_rate: f64,
    pub duration_minutes: i32,
    pub requires_doctor: bool,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentCategoryOption {
    pub id: String,
    pub name: String,
}

pub struct MasterTreatmentsPageData {
    pub treatments: Vec<MasterTreatmentRow>,
    pub categories: Vec<TreatmentCategoryOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommissionRow {
    pub id: String,
    pub employee_name: String,
    pub source_type: String,
    pub reference_number: String,
    pub base_amount: f64,
    pub commission_rate: f64,
    pub commission_amount: f64,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommissionSummary {
    pub total_earned: f64,
    pub total_reversed: f64,
    pub total_records: i64,
}

pub struct CommissionsPageData {
    pub commissions: Vec<CommissionRow>,
    pub summary: CommissionSummary,
}

pub async fn list_treatment_orders_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status_filter: Option<&str>,
) -> laravel::Result<TreatmentOrdersPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let st_filter = status_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (branch_name_res, order_rows, summary_row, executors) = tokio::join!(
        async {
            if let Some(bid) = branch_id {
                Ok(Branch::query()
                    .filter(Branch::id.eq(bid) & Branch::deleted_at.is_null())
                    .first()
                    .await?
                    .map(|b| format!("{} — {}", b.code, b.name))
                    .unwrap_or_else(|| "Cabang Aktif".to_string()))
            } else {
                Ok::<_, laravel::Error>("Semua Cabang".to_string())
            }
        },
        async {
            db::query!(
                "SELECT o.id, o.id::text AS id_str, o.order_number, o.status, o.created_at::text AS created_at,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(p.patient_code, '—') AS patient_code,
                        COALESCE(doc.name, 'Dokter') AS doctor_name
                 FROM treatment_orders o
                 LEFT JOIN patients p ON p.id = o.patient_id
                 LEFT JOIN users doc ON doc.id = o.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR o.branch_id = {branch_id})
                   AND o.status NOT IN ('draft', 'cancelled')
                   AND NOT (
                       o.status IN ('ordered', 'pending') AND EXISTS (
                           SELECT 1 FROM medical_records mr WHERE mr.visit_id = o.visit_id AND mr.status = 'draft'
                       )
                   )
                   AND ({st_filter}::text IS NULL OR LOWER(o.status) = {st_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR o.order_number ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY o.created_at DESC
                 LIMIT 60"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT
                    COUNT(*) FILTER (WHERE status IN ('pending', 'ordered'))::bigint AS pending,
                    COUNT(*) FILTER (WHERE status = 'in_progress')::bigint AS in_progress,
                    COUNT(*) FILTER (WHERE status = 'completed')::bigint AS completed,
                    COUNT(*)::bigint AS total
                 FROM treatment_orders o
                 WHERE ({branch_id}::uuid IS NULL OR o.branch_id = {branch_id})
                   AND o.status NOT IN ('draft', 'cancelled')
                   AND NOT (
                       o.status IN ('ordered', 'pending') AND EXISTS (
                           SELECT 1 FROM medical_records mr WHERE mr.visit_id = o.visit_id AND mr.status = 'draft'
                       )
                   )"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        fetch_clinical_executors(branch_id),
    );

    let branch_name = branch_name_res?;

    let order_ids: Vec<Uuid> = order_rows.iter().filter_map(|r| r.try_get::<Uuid>("id").ok()).collect();

    let mut items_by_order: HashMap<Uuid, (f64, Vec<String>, bool)> = HashMap::new();
    if !order_ids.is_empty() {
        let item_rows = db::query!(
            "SELECT toi.treatment_order_id, toi.qty,
                    COALESCE(toi.subtotal, 0)::float8 AS subtotal,
                    COALESCE(t.name, 'Tindakan') AS treatment_name, COALESCE(t.requires_doctor, FALSE) AS requires_doctor
             FROM treatment_order_items toi
             LEFT JOIN treatments t ON t.id = toi.treatment_id
             WHERE toi.treatment_order_id IN ({...order_ids})"
        )
        .select()
        .await
        .unwrap_or_default();

        for item in item_rows {
            if let Ok(oid) = item.try_get::<Uuid>("treatment_order_id") {
                let subtotal: f64 = item.try_get("subtotal").unwrap_or(0.0);
                let qty: i32 = item.try_get("qty").unwrap_or(1);
                let name: String = item
                    .try_get("treatment_name")
                    .unwrap_or_else(|_| "Tindakan".to_string());
                let entry = items_by_order.entry(oid).or_default();
                entry.0 += subtotal;
                entry.1.push(format!("{name} x{qty}"));
                entry.2 |= item.try_get::<bool>("requires_doctor").unwrap_or(false);
            }
        }
    }

    let orders: Vec<TreatmentOrderRow> = order_rows
        .into_iter()
        .map(|row| {
            let oid = row.try_get::<Uuid>("id").unwrap_or_else(|_| Uuid::nil());
            let (total_amount, names, requires_doctor) = items_by_order.remove(&oid).unwrap_or_default();
            TreatmentOrderRow {
                id: row.try_get("id_str").unwrap_or_default(),
                order_number: row.try_get("order_number").unwrap_or_default(),
                status: row.try_get("status").unwrap_or_default(),
                patient_name: row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string()),
                patient_code: row.try_get("patient_code").unwrap_or_else(|_| "—".to_string()),
                doctor_name: row.try_get("doctor_name").unwrap_or_else(|_| "Dokter".to_string()),
                items_summary: if names.is_empty() {
                    "Paket / Tindakan".to_string()
                } else {
                    names.join(", ")
                },
                requires_doctor,
                total_amount,
                created_at: row.try_get("created_at").unwrap_or_default(),
            }
        })
        .collect();

    let (pending, in_progress, completed, total) = match summary_row {
        Some(r) => (
            r.try_get("pending").unwrap_or(0),
            r.try_get("in_progress").unwrap_or(0),
            r.try_get("completed").unwrap_or(0),
            r.try_get("total").unwrap_or(0),
        ),
        None => (0, 0, 0, 0),
    };

    Ok(TreatmentOrdersPageData {
        orders,
        executors,
        summary: TreatmentsSummary {
            pending,
            in_progress,
            completed,
            total,
        },
        branch_name,
    })
}

pub async fn start_treatment_order(
    order: TreatmentOrder,
    executor_id: Uuid,
    actor_id: Uuid,
) -> laravel::Result<TreatmentOrder> {
    let order = db::transaction(async |_| {
        let mut order = lock_treatment_order(&order).await?;
        if order.status != "pending" && order.status != "ordered" {
            return Err(laravel::abort(422));
        }

        require_branch_access(executor_id, order.branch_id).await?;
        require_permission(executor_id, "treatments.execute").await?;
        let active: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE id = {executor_id} AND is_active AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !active {
            return Err(laravel::abort(403));
        }
        require_doctor_for_treatments(&order, Some(executor_id), actor_id).await?;

        let now = laravel::now();
        let order_id = order.id;
        db::query!(
            "UPDATE treatment_order_items
             SET assigned_executor_id = {executor_id},
                 status = 'in_progress',
                 started_at = {now}
             WHERE treatment_order_id = {order_id}"
        )
        .update()
        .await?;

        update!(order { status: "in_progress" }).await?;

        // A visit in the treatment room is no longer "being examined".
        let visit_id = order.visit_id;
        db::query!(
            "UPDATE visits
             SET status = 'in_treatment', updated_at = {now}
             WHERE id = {visit_id} AND status = 'examined'"
        )
        .update()
        .await?;
        Ok(order)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(order.branch_id),
        actor_id: Some(actor_id),
        action: "treatment_order.started".to_string(),
        resource_type: "treatment_order".to_string(),
        resource_id: Some(order.id),
        request_id: None,
        before_data: Some(json!({ "status": "pending" })),
        after_data: Some(json!({ "status": "in_progress", "executor_id": executor_id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(order)
}

pub async fn complete_treatment_order(
    order: TreatmentOrder,
    actor_id: Uuid,
    recommended_by_employee_id: Option<Uuid>,
    notes: Option<String>,
) -> laravel::Result<TreatmentOrder> {
    let (order, previous_status) = db::transaction(async |tx| {
        let mut order = lock_treatment_order(&order).await?;
        let previous_status = order.status.clone();
        if order.status != "in_progress" && order.status != "pending" && order.status != "ordered" {
            return Err(laravel::abort(422));
        }

        require_doctor_for_treatments(&order, None, actor_id).await?;

        let now = laravel::now();
        let order_id = order.id;
        let items = TreatmentOrderItem::query()
            .filter(TreatmentOrderItem::treatment_order_id.eq(order_id))
            .get()
            .await?;

        let mut total_base = Decimal::from(0);
        let mut total_commission = Decimal::from(0);
        let mut total_rec_commission = Decimal::from(0);
        let mut primary_executor = order.doctor_id;

        for item in items.into_iter().filter(|item| item.status != "cancelled") {
            let billed_base = db::query!(
                tx,
                "SELECT ii.qty * ii.unit_price
                 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
                 WHERE ii.source_id = {item.id} AND ii.item_type = 'treatment'
                   AND i.visit_id = {order.visit_id} AND i.branch_id = {order.branch_id}
                   AND i.status NOT IN ('draft', 'voided')
                 ORDER BY i.issued_at, i.id LIMIT 1"
            )
            .scalar::<Decimal>()
            .await?;
            let item_base = billed_base.unwrap_or(item.subtotal);
            total_base += item_base.clone();

            let rates_row = db::query!(
                tx,
                "SELECT COALESCE(commission_rate, 5) AS commission_rate,
                        COALESCE(recommendation_rate, 0) AS recommendation_rate
                 FROM treatments WHERE id = {item.treatment_id} LIMIT 1"
            )
            .select()
            .await?
            .into_iter()
            .next();
            let (item_comm_rate, item_rec_rate) = match rates_row {
                Some(r) => (
                    r.try_get::<Decimal>("commission_rate").unwrap_or_else(|_| Decimal::from(5)),
                    r.try_get::<Decimal>("recommendation_rate").unwrap_or_default(),
                ),
                None => (Decimal::from(5), Decimal::default()),
            };
            total_commission += (item_base.clone() * item_comm_rate / Decimal::from(100)).round(2);
            total_rec_commission += (item_base * item_rec_rate / Decimal::from(100)).round(2);

            if let Some(ex_id) = item.assigned_executor_id {
                primary_executor = ex_id;
            }
        }

        db::query!(
            "UPDATE treatment_order_items
             SET status = 'completed',
                 completed_at = {now}
             WHERE treatment_order_id = {order_id} AND status <> 'cancelled'"
        )
        .update()
        .await?;

        update!(order { status: "completed" }).await?;

        let all_treatments_paid = db::query!(
            tx,
            "SELECT NOT EXISTS (
                 SELECT 1 FROM treatment_order_items toi
                 WHERE toi.treatment_order_id = {order_id} AND toi.status <> 'cancelled'
                   AND NOT EXISTS (
                       SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
                       WHERE ii.source_id = toi.id AND ii.item_type = 'treatment' AND i.status = 'paid'
                         AND i.visit_id = {order.visit_id} AND i.branch_id = {order.branch_id}
                   )
             )"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        let commission_status = if all_treatments_paid { "earned" } else { "pending" };
        if total_base > Decimal::from(0) && total_commission > Decimal::from(0) {
            let rate = (total_commission.clone() * Decimal::from(100) / total_base.clone()).round(2);

            create!(Commission {
                branch_id: order.branch_id,
                employee_user_id: primary_executor,
                source_type: "treatment_order",
                source_id: order.id,
                reference_number: order.order_number.clone(),
                base_amount: total_base.clone(),
                commission_rate: rate,
                commission_amount: total_commission,
                status: commission_status,
                notes: notes.clone(),
            })
            .await?;
        }

        // Optional nurse/therapist product recommendation marker, also settled on payment.
        if let Some(rec_emp_id) = recommended_by_employee_id {
            let rec_rate = if total_base > Decimal::from(0) {
                (total_rec_commission.clone() * Decimal::from(100) / total_base.clone()).round(2)
            } else {
                Decimal::default()
            };
            create!(Commission {
                branch_id: order.branch_id,
                employee_user_id: rec_emp_id,
                source_type: "product_recommendation",
                source_id: order.id,
                reference_number: order.order_number.clone(),
                base_amount: total_base,
                commission_rate: rec_rate,
                commission_amount: total_rec_commission,
                status: commission_status,
                notes: Some(notes.unwrap_or_else(|| "Rekomendasi produk ruang tindakan".to_string())),
            })
            .await?;
        }

        Box::pin(bill_treatment_order(
            &order,
            actor_id,
            TreatmentBillingPrice::CurrentPromotions,
        ))
        .await?;
        crate::actions::pharmacy_pos::complete_visit_if_settled(order.visit_id).await?;
        Ok((order, previous_status))
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(order.branch_id),
        actor_id: Some(actor_id),
        action: "treatment_order.completed".to_string(),
        resource_type: "treatment_order".to_string(),
        resource_id: Some(order.id),
        request_id: None,
        before_data: Some(json!({ "status": previous_status })),
        after_data: Some(json!({ "status": "completed", "recommended_by": recommended_by_employee_id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(order)
}

async fn lock_treatment_order(order: &TreatmentOrder) -> laravel::Result<TreatmentOrder> {
    let visit_id = order.visit_id;
    crate::actions::clinical::lock_visit(visit_id).await?;
    let record_is_draft: bool =
        db::query!("SELECT EXISTS(SELECT 1 FROM medical_records WHERE visit_id = {visit_id} AND status = 'draft')")
            .scalar()
            .await?
            .unwrap_or(false);
    if record_is_draft {
        return Err(laravel::abort(409));
    }
    TreatmentOrder::query()
        .filter(TreatmentOrder::id.eq(order.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

pub async fn list_master_treatments(
    search: Option<&str>,
    category_id: Option<&str>,
) -> laravel::Result<MasterTreatmentsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let cat_uuid = category_id
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .and_then(|s| s.parse::<Uuid>().ok());

    let (categories, treatment_rows) = tokio::join!(
        async {
            TreatmentCategory::query()
                .filter(TreatmentCategory::deleted_at.is_null())
                .order_by(TreatmentCategory::name.asc())
                .get()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT t.id::text AS id, t.code, t.name,
                        t.category_id::text AS category_id,
                        COALESCE(tc.name, 'Umum') AS category_name,
                        t.service_type,
                        COALESCE(t.base_price, 0)::float8 AS base_price,
                        COALESCE(t.commission_rate, 5)::float8 AS commission_rate,
                        COALESCE(t.recommendation_rate, 0)::float8 AS recommendation_rate,
                        t.duration_minutes, t.requires_doctor, t.is_active
                 FROM treatments t
                 LEFT JOIN treatment_categories tc ON tc.id = t.category_id
                 WHERE t.deleted_at IS NULL
                   AND ({cat_uuid}::uuid IS NULL OR t.category_id = {cat_uuid})
                   AND (
                     {search_pattern}::text IS NULL
                     OR t.name ILIKE {search_pattern}
                     OR t.code ILIKE {search_pattern}
                   )
                 ORDER BY t.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let treatments: Vec<MasterTreatmentRow> = treatment_rows
        .into_iter()
        .map(|row| MasterTreatmentRow {
            id: row.try_get("id").unwrap_or_default(),
            code: row.try_get("code").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            category_id: row.try_get::<Option<String>>("category_id").ok().flatten(),
            category_name: row.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            service_type: row.try_get("service_type").unwrap_or_default(),
            base_price: row.try_get("base_price").unwrap_or(0.0),
            commission_rate: row.try_get("commission_rate").unwrap_or(5.0),
            recommendation_rate: row.try_get("recommendation_rate").unwrap_or(0.0),
            duration_minutes: row.try_get("duration_minutes").unwrap_or(0),
            requires_doctor: row.try_get("requires_doctor").unwrap_or(false),
            is_active: row.try_get("is_active").unwrap_or(true),
        })
        .collect();

    let category_options = categories
        .into_iter()
        .map(|c| TreatmentCategoryOption {
            id: c.id.to_string(),
            name: c.name,
        })
        .collect();

    Ok(MasterTreatmentsPageData {
        treatments,
        categories: category_options,
    })
}

#[allow(clippy::too_many_arguments)]
pub async fn create_master_treatment(
    company_id: Uuid,
    code: String,
    name: String,
    category_id: Option<Uuid>,
    service_type: String,
    base_price: f64,
    commission_rate: f64,
    recommendation_rate: f64,
    duration_minutes: i32,
    requires_doctor: bool,
) -> laravel::Result<Treatment> {
    let clean_code = code.trim().to_uppercase();
    let clean_name = name.trim().to_string();
    let clean_service_type = service_type.trim().to_string();
    if !matches!(
        clean_service_type.to_ascii_lowercase().as_str(),
        "facial" | "aesthetic" | "laser" | "injection" | "jasa" | "treatment" | "consultation"
    ) {
        return Err(laravel::abort_with(422, "Jenis layanan tindakan tidak valid."));
    }
    if clean_code.is_empty()
        || clean_name.is_empty()
        || !base_price.is_finite()
        || base_price <= 0.0
        || base_price > 999_999_999_999.0
        || !commission_rate.is_finite()
        || !(0.0..=100.0).contains(&commission_rate)
        || !recommendation_rate.is_finite()
        || !(0.0..=100.0).contains(&recommendation_rate)
        || duration_minutes < 5
        || duration_minutes > 1440
    {
        return Err(laravel::abort_with(
            422,
            "Periksa kode, nama tindakan, tarif (> 0), durasi (5-1440 menit), dan persentase komisi (0-100%).",
        ));
    }
    if let Some(cat_id) = category_id {
        let cat_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM treatment_categories WHERE id = {cat_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !cat_exists {
            return Err(laravel::abort_with(422, "Kategori tindakan tidak ditemukan."));
        }
    }
    let dup: bool = db::query!(
        "SELECT EXISTS(SELECT 1 FROM treatments WHERE company_id = {company_id} AND UPPER(code) = {clean_code} AND deleted_at IS NULL)"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if dup {
        return Err(laravel::abort_with(422, "Kode tindakan sudah digunakan."));
    }

    let price_dec = format!("{base_price:.2}").parse::<Decimal>().unwrap_or_default();
    let comm_dec = format!("{commission_rate:.2}").parse::<Decimal>().unwrap_or_default();
    let rec_dec = format!("{recommendation_rate:.2}").parse::<Decimal>().unwrap_or_default();
    create!(Treatment {
        company_id,
        category_id,
        code: clean_code,
        name: clean_name,
        service_type,
        base_price: price_dec,
        commission_rate: comm_dec,
        recommendation_rate: rec_dec,
        duration_minutes,
        requires_doctor,
        is_active: true,
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_master_treatment(
    mut treatment: Treatment,
    name: String,
    category_id: Option<Uuid>,
    service_type: String,
    base_price: f64,
    commission_rate: f64,
    recommendation_rate: f64,
    duration_minutes: i32,
    requires_doctor: bool,
    is_active: bool,
) -> laravel::Result<Treatment> {
    let clean_name = name.trim().to_string();
    let clean_service_type = service_type.trim().to_string();
    if !matches!(
        clean_service_type.to_ascii_lowercase().as_str(),
        "facial" | "aesthetic" | "laser" | "injection" | "jasa" | "treatment" | "consultation"
    ) {
        return Err(laravel::abort_with(422, "Jenis layanan tindakan tidak valid."));
    }
    if clean_name.is_empty()
        || !base_price.is_finite()
        || base_price <= 0.0
        || base_price > 999_999_999_999.0
        || !commission_rate.is_finite()
        || !(0.0..=100.0).contains(&commission_rate)
        || !recommendation_rate.is_finite()
        || !(0.0..=100.0).contains(&recommendation_rate)
        || duration_minutes < 5
        || duration_minutes > 1440
    {
        return Err(laravel::abort_with(
            422,
            "Periksa nama tindakan, tarif (> 0), durasi (5-1440 menit), dan persentase komisi (0-100%).",
        ));
    }
    if let Some(cat_id) = category_id {
        let cat_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM treatment_categories WHERE id = {cat_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !cat_exists {
            return Err(laravel::abort_with(422, "Kategori tindakan tidak ditemukan."));
        }
    }

    let price_dec = format!("{base_price:.2}").parse::<Decimal>().unwrap_or_default();
    let comm_dec = format!("{commission_rate:.2}").parse::<Decimal>().unwrap_or_default();
    let rec_dec = format!("{recommendation_rate:.2}").parse::<Decimal>().unwrap_or_default();
    update!(treatment {
        name: clean_name,
        category_id,
        service_type: clean_service_type,
        base_price: price_dec,
        commission_rate: comm_dec,
        recommendation_rate: rec_dec,
        duration_minutes,
        requires_doctor,
        is_active,
    })
    .await?;

    Ok(treatment)
}

pub async fn list_commissions_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status_filter: Option<&str>,
) -> laravel::Result<CommissionsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let st_filter = status_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (commission_rows, summary_row) = tokio::join!(
        async {
            db::query!(
                "SELECT c.id::text AS id,
                        COALESCE(u.name, 'Karyawan') AS employee_name,
                        c.source_type, c.reference_number,
                        COALESCE(c.base_amount, 0)::float8 AS base_amount,
                        COALESCE(c.commission_rate, 0)::float8 AS commission_rate,
                        COALESCE(c.commission_amount, 0)::float8 AS commission_amount,
                        c.status, c.notes, c.created_at::text AS created_at
                 FROM commissions c
                 LEFT JOIN users u ON u.id = c.employee_user_id
                 WHERE ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                   AND ({st_filter}::text IS NULL OR LOWER(c.status) = {st_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR u.name ILIKE {search_pattern}
                     OR c.reference_number ILIKE {search_pattern}
                   )
                 ORDER BY c.created_at DESC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT
                    COALESCE(SUM(CASE WHEN status IN ('earned', 'paid') THEN commission_amount ELSE 0 END), 0)::float8 AS total_earned,
                    COALESCE(SUM(CASE WHEN status = 'reversed' THEN commission_amount ELSE 0 END), 0)::float8 AS total_reversed,
                    COUNT(*)::bigint AS total_records
                 FROM commissions
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
    );

    let commissions: Vec<CommissionRow> = commission_rows
        .into_iter()
        .map(|row| CommissionRow {
            id: row.try_get("id").unwrap_or_default(),
            employee_name: row.try_get("employee_name").unwrap_or_else(|_| "Karyawan".to_string()),
            source_type: row.try_get("source_type").unwrap_or_default(),
            reference_number: row.try_get("reference_number").unwrap_or_default(),
            base_amount: row.try_get("base_amount").unwrap_or(0.0),
            commission_rate: row.try_get("commission_rate").unwrap_or(0.0),
            commission_amount: row.try_get("commission_amount").unwrap_or(0.0),
            status: row.try_get("status").unwrap_or_default(),
            notes: row.try_get::<Option<String>>("notes").ok().flatten(),
            created_at: row.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let (total_earned, total_reversed, total_records) = match summary_row {
        Some(r) => (
            r.try_get("total_earned").unwrap_or(0.0),
            r.try_get("total_reversed").unwrap_or(0.0),
            r.try_get("total_records").unwrap_or(0),
        ),
        None => (0.0, 0.0, 0),
    };

    Ok(CommissionsPageData {
        commissions,
        summary: CommissionSummary {
            total_earned,
            total_reversed,
            total_records,
        },
    })
}

pub async fn require_doctor_for_treatments(
    order: &TreatmentOrder,
    executor: Option<Uuid>,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let order_id = order.id;
    let branch_id = order.branch_id;
    let invalid_executor: bool = db::query!(
        "SELECT EXISTS (
            SELECT 1 FROM treatment_order_items item JOIN treatments t ON t.id = item.treatment_id
            WHERE item.treatment_order_id = {order_id} AND t.requires_doctor
              AND NOT EXISTS (
                  SELECT 1 FROM users u
                  JOIN user_branches ub ON ub.user_id = u.id AND ub.branch_id = {branch_id}
                  JOIN user_roles ur ON ur.user_id = u.id
                  JOIN roles r ON r.id = ur.role_id
                  WHERE u.id = COALESCE({executor}, item.assigned_executor_id, {actor_id})
                    AND u.is_active AND u.deleted_at IS NULL AND r.code IN ('dokter', 'doctor')
              )
        )"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if invalid_executor {
        return Err(laravel::abort(403));
    }
    Ok(())
}

async fn fetch_clinical_executors(branch_id: Option<Uuid>) -> Vec<ExecutorOption> {
    let rows = db::query!(
        "SELECT u.id::text AS id, u.name, STRING_AGG(DISTINCT r.name, ', ' ORDER BY r.name) AS role_name,
                BOOL_OR(r.code IN ('dokter', 'doctor')) AS is_doctor
         FROM users u
         JOIN user_roles ur ON ur.user_id = u.id
         JOIN roles r ON r.id = ur.role_id
         WHERE u.is_active AND u.deleted_at IS NULL
           AND EXISTS (
               SELECT 1 FROM user_branches ub JOIN branches b ON b.id = ub.branch_id
               WHERE ub.user_id = u.id AND ({branch_id}::uuid IS NULL OR ub.branch_id = {branch_id})
                 AND b.is_active AND b.deleted_at IS NULL
           )
           AND EXISTS (
               SELECT 1 FROM user_roles role_assignment
               JOIN role_permissions rp ON rp.role_id = role_assignment.role_id
               JOIN permissions p ON p.id = rp.permission_id
               WHERE role_assignment.user_id = u.id AND p.code = 'treatments.execute'
           )
         GROUP BY u.id, u.name
         ORDER BY u.name, u.id"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|row| ExecutorOption {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            role_label: row.try_get("role_name").unwrap_or_default(),
            is_doctor: row.try_get("is_doctor").unwrap_or(false),
        })
        .collect()
}

/// Marks treatment commissions for this invoice as earned once the invoice is fully paid.
pub async fn settle_commissions_for_invoice(
    tx: &mut laravel::db::AnyTransaction<'_>,
    invoice_id: Uuid,
) -> laravel::Result<()> {
    let now = laravel::now();
    db::query!(
        tx,
        "UPDATE commissions c
         SET status = 'earned', updated_at = {now}
         WHERE c.status = 'pending'
           AND c.source_type IN ('treatment_order', 'product_recommendation')
           AND c.source_id IN (
               SELECT tord.id
               FROM treatment_orders tord
               INNER JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
               INNER JOIN invoice_items ii ON ii.source_id = toi.id AND ii.item_type = 'treatment'
               WHERE ii.invoice_id = {invoice_id}
           )"
    )
    .update()
    .await?;
    Ok(())
}

/// Reverses commissions tied to an invoice without deleting history. Used when a paid invoice is
/// voided or refunded.
pub async fn reverse_commissions_for_invoice(
    tx: &mut laravel::db::AnyTransaction<'_>,
    invoice_id: Uuid,
) -> laravel::Result<()> {
    let now = laravel::now();
    db::query!(
        tx,
        "UPDATE commissions c
         SET status = 'reversed', updated_at = {now}
         WHERE c.status IN ('pending', 'earned')
           AND c.source_type IN ('treatment_order', 'product_recommendation')
           AND c.source_id IN (
               SELECT tord.id
               FROM treatment_orders tord
               INNER JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
               INNER JOIN invoice_items ii ON ii.source_id = toi.id AND ii.item_type = 'treatment'
               WHERE ii.invoice_id = {invoice_id}
           )"
    )
    .update()
    .await?;
    Ok(())
}
