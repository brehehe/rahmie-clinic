use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::pharmacy_pos::{TreatmentBillingPrice, bill_treatment_order, deduct_single_product_stock};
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentConsumableItem {
    pub product_id: String,
    pub product_name: String,
    pub sku: String,
    pub qty: i32,
}

#[derive(Debug, Clone)]
pub struct TreatmentConsumableInputLine {
    pub product_id: Uuid,
    pub qty: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentProductOption {
    pub id: String,
    pub sku: String,
    pub name: String,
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
    pub uses_stock: bool,
    pub stock_mode: String,
    pub self_stock_qty: i32,
    pub consumables: Vec<TreatmentConsumableItem>,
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
    pub products: Vec<TreatmentProductOption>,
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
        let mut executor_totals: HashMap<Uuid, (Decimal, Decimal)> = HashMap::new();
        let mut total_rec_commission = Decimal::from(0);
        let mut active_items_for_stock: Vec<(Uuid, i32)> = Vec::new();

        for item in items.into_iter().filter(|item| item.status != "cancelled") {
            active_items_for_stock.push((item.treatment_id, item.qty));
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

            let trt_row = db::query!(
                tx,
                "SELECT service_type,
                        COALESCE(commission_rate, 5) AS commission_rate,
                        COALESCE(recommendation_rate, 0) AS recommendation_rate
                 FROM treatments WHERE id = {item.treatment_id} LIMIT 1"
            )
            .select()
            .await?
            .into_iter()
            .next();
            let (service_type, master_comm_rate, master_rec_rate) = match trt_row {
                Some(r) => (
                    r.try_get::<String>("service_type").unwrap_or_default(),
                    r.try_get::<Decimal>("commission_rate").unwrap_or_else(|_| Decimal::from(5)),
                    r.try_get::<Decimal>("recommendation_rate").unwrap_or_default(),
                ),
                None => (String::new(), Decimal::from(5), Decimal::default()),
            };

            let item_executor = item.assigned_executor_id.unwrap_or(order.doctor_id);
            let emp_comm_row = db::query!(
                tx,
                "SELECT etc.commission_rate AS override_comm,
                        e.consultation_commission_rate AS consult_comm,
                        e.treatment_commission_rate AS trt_comm
                 FROM employees e
                 LEFT JOIN employee_treatment_commissions etc
                   ON etc.employee_id = e.id AND etc.treatment_id = {item.treatment_id}
                 WHERE e.user_id = {item_executor} AND e.deleted_at IS NULL
                 LIMIT 1"
            )
            .select()
            .await?
            .into_iter()
            .next();
            let item_comm_rate = match emp_comm_row {
                Some(r) => {
                    let override_comm = r.try_get::<Option<Decimal>>("override_comm").ok().flatten();
                    let consult_comm = r.try_get::<Option<Decimal>>("consult_comm").ok().flatten();
                    let trt_comm = r.try_get::<Option<Decimal>>("trt_comm").ok().flatten();
                    let default_emp_rate = if service_type.eq_ignore_ascii_case("consultation") {
                        consult_comm
                    } else {
                        trt_comm
                    };
                    override_comm.or(default_emp_rate).unwrap_or(master_comm_rate)
                }
                None => master_comm_rate,
            };

            let item_rec_rate = if let Some(rec_uid) = recommended_by_employee_id {
                let rec_row = db::query!(
                    tx,
                    "SELECT etc.recommendation_rate AS override_rec,
                            e.recommendation_commission_rate AS emp_rec
                     FROM employees e
                     LEFT JOIN employee_treatment_commissions etc
                       ON etc.employee_id = e.id AND etc.treatment_id = {item.treatment_id}
                     WHERE e.user_id = {rec_uid} AND e.deleted_at IS NULL
                     LIMIT 1"
                )
                .select()
                .await?
                .into_iter()
                .next();
                match rec_row {
                    Some(r) => r
                        .try_get::<Option<Decimal>>("override_rec")
                        .ok()
                        .flatten()
                        .or_else(|| r.try_get::<Option<Decimal>>("emp_rec").ok().flatten())
                        .unwrap_or(master_rec_rate),
                    None => master_rec_rate,
                }
            } else {
                master_rec_rate
            };

            let item_comm_amount = (item_base.clone() * item_comm_rate / Decimal::from(100)).round(2);
            let entry = executor_totals
                .entry(item_executor)
                .or_insert_with(|| (Decimal::from(0), Decimal::from(0)));
            entry.0 += item_base.clone();
            entry.1 += item_comm_amount;
            total_rec_commission += (item_base * item_rec_rate / Decimal::from(100)).round(2);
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

        // Deduct branch stock for treatments configured with `stock_mode = 'consumables'` (idempotent per order).
        let mut required_consumables: HashMap<Uuid, i32> = HashMap::new();
        let mut required_self_treatments: HashMap<Uuid, i32> = HashMap::new();
        for (treatment_id, item_qty) in active_items_for_stock {
            if item_qty <= 0 {
                continue;
            }
            let mode: String = db::query!(
                tx,
                "SELECT COALESCE(stock_mode, CASE WHEN COALESCE(uses_stock, FALSE) THEN 'consumables' ELSE 'none' END)
                 FROM treatments WHERE id = {treatment_id}"
            )
            .scalar()
            .await?
            .unwrap_or_else(|| "none".to_string());

            if mode == "self" {
                *required_self_treatments.entry(treatment_id).or_insert(0) += item_qty;
            } else if mode == "consumables" {
                let cons_rows = db::query!(
                    tx,
                    "SELECT product_id, qty
                     FROM treatment_consumables
                     WHERE treatment_id = {treatment_id}"
                )
                .select()
                .await?;
                for cr in cons_rows {
                    let pid: Uuid = cr.try_get("product_id")?;
                    let per_unit: i32 = cr.try_get("qty")?;
                    if per_unit > 0 {
                        *required_consumables.entry(pid).or_insert(0) += per_unit * item_qty;
                    }
                }
            }
        }

        if !required_self_treatments.is_empty() {
            let already_deducted: i64 = db::query!(
                tx,
                "SELECT COUNT(*)::bigint FROM treatment_stock_movements
                 WHERE reference_type = 'treatment_order' AND reference_id = {order_id}"
            )
            .scalar()
            .await?
            .unwrap_or(0);

            if already_deducted == 0 {
                let mut tids: Vec<Uuid> = required_self_treatments.keys().copied().collect();
                tids.sort();
                let branch_id = order.branch_id;
                for tid in tids {
                    let needed = required_self_treatments[&tid];
                    let trt_name: String = db::query!(tx, "SELECT name FROM treatments WHERE id = {tid}")
                        .scalar()
                        .await?
                        .unwrap_or_else(|| "Tindakan".to_string());

                    let stock_row = db::query!(
                        tx,
                        "SELECT id, qty FROM treatment_stocks
                         WHERE treatment_id = {tid} AND branch_id = {branch_id}
                         FOR UPDATE"
                    )
                    .select()
                    .await?
                    .into_iter()
                    .next();

                    let (stock_id, available) = match stock_row {
                        Some(r) => (Some(r.try_get::<Uuid>("id")?), r.try_get::<i32>("qty")?),
                        None => (None, 0),
                    };

                    if needed > available {
                        return Err(laravel::abort_with(
                            422,
                            format!(
                                "Stok tindakan {trt_name} tidak mencukupi di cabang ini: dibutuhkan {needed}, tersedia {available}."
                            ),
                        ));
                    }

                    let new_qty = available - needed;
                    if let Some(sid) = stock_id {
                        db::query!(
                            tx,
                            "UPDATE treatment_stocks SET qty = {new_qty}, updated_at = NOW() WHERE id = {sid}"
                        )
                        .update()
                        .await?;
                    }
                    let mov_id = laravel::str::uuid7();
                    let neg_delta = -needed;
                    let mov_notes = format!("Order tindakan {}", order.order_number);
                    db::query!(
                        tx,
                        "INSERT INTO treatment_stock_movements
                         (id, treatment_id, branch_id, movement_type, qty_delta, balance_after, reference_type, reference_id, notes, actor_id, created_at)
                         VALUES ({mov_id}, {tid}, {branch_id}, 'stock_out', {neg_delta}, {new_qty}, 'treatment_order', {order_id}, {mov_notes}, {actor_id}, NOW())"
                    )
                    .update()
                    .await?;
                }
            }
        }

        if !required_consumables.is_empty() {
            let already_deducted: i64 = db::query!(
                tx,
                "SELECT COUNT(*)::bigint FROM stock_movements
                 WHERE reference_type = 'treatment_order' AND reference_id = {order_id}"
            )
            .scalar()
            .await?
            .unwrap_or(0);

            if already_deducted == 0 {
                let mut pids: Vec<Uuid> = required_consumables.keys().copied().collect();
                pids.sort();
                let branch_id = order.branch_id;
                for prod_id in pids {
                    let needed = required_consumables[&prod_id];
                    let prod_row = db::query!(
                        tx,
                        "SELECT p.name,
                                COALESCE((
                                    SELECT SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0))::int4
                                    FROM product_stocks ps
                                    INNER JOIN warehouses w ON w.id = ps.warehouse_id
                                    LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
                                    WHERE ps.product_id = p.id
                                      AND w.branch_id = {branch_id}
                                      AND w.is_active = TRUE
                                      AND w.deleted_at IS NULL
                                      AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
                                ), 0) AS available_stock
                         FROM products p
                         WHERE p.id = {prod_id}"
                    )
                    .select()
                    .await?
                    .into_iter()
                    .next()
                    .ok_or_else(|| laravel::abort_with(422, "Produk bahan tindakan tidak ditemukan."))?;
                    let prod_name: String = prod_row.try_get("name").unwrap_or_else(|_| "Produk".to_string());
                    let available: i32 = prod_row.try_get("available_stock").unwrap_or(0);
                    if needed > available {
                        return Err(laravel::abort_with(
                            422,
                            format!(
                                "Stok bahan tindakan tidak mencukupi untuk {prod_name}: dibutuhkan {needed} pcs, tersedia {available} pcs."
                            ),
                        ));
                    }
                    deduct_single_product_stock(
                        tx,
                        branch_id,
                        prod_id,
                        needed,
                        &order.order_number,
                        "treatment_order",
                        order.id,
                        actor_id,
                    )
                    .await?;
                }
            }
        }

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
        let mut sorted_executors: Vec<Uuid> = executor_totals.keys().copied().collect();
        sorted_executors.sort();
        for exec_uid in sorted_executors {
            let (exec_base, exec_comm) = executor_totals[&exec_uid].clone();
            if exec_base > Decimal::from(0) && exec_comm > Decimal::from(0) {
                let rate = (exec_comm.clone() * Decimal::from(100) / exec_base.clone()).round(2);

                create!(Commission {
                    branch_id: order.branch_id,
                    employee_user_id: exec_uid,
                    source_type: "treatment_order",
                    source_id: order.id,
                    reference_number: order.order_number.clone(),
                    base_amount: exec_base,
                    commission_rate: rate,
                    commission_amount: exec_comm,
                    status: commission_status,
                    notes: notes.clone(),
                })
                .await?;
            }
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
    branch_id: Option<Uuid>,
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

    let (categories, treatment_rows, consumable_rows, product_rows) = tokio::join!(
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
                        t.duration_minutes, t.requires_doctor,
                        COALESCE(t.uses_stock, FALSE) AS uses_stock,
                        COALESCE(t.stock_mode, CASE WHEN COALESCE(t.uses_stock, FALSE) THEN 'consumables' ELSE 'none' END) AS stock_mode,
                        COALESCE((
                            SELECT ts.qty FROM treatment_stocks ts
                            WHERE ts.treatment_id = t.id AND ({branch_id}::uuid IS NOT NULL AND ts.branch_id = {branch_id})
                            LIMIT 1
                        ), 0)::int4 AS self_stock_qty,
                        t.is_active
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
        async {
            db::query!(
                "SELECT tc.treatment_id::text AS treatment_id,
                        tc.product_id::text AS product_id,
                        p.name AS product_name,
                        p.sku AS sku,
                        tc.qty
                 FROM treatment_consumables tc
                 INNER JOIN products p ON p.id = tc.product_id
                 WHERE p.deleted_at IS NULL
                 ORDER BY p.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, sku, name
                 FROM products
                 WHERE is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let mut consumables_by_treatment: HashMap<String, Vec<TreatmentConsumableItem>> = HashMap::new();
    for cr in consumable_rows {
        let tid: String = cr.try_get("treatment_id").unwrap_or_default();
        consumables_by_treatment
            .entry(tid)
            .or_default()
            .push(TreatmentConsumableItem {
                product_id: cr.try_get("product_id").unwrap_or_default(),
                product_name: cr.try_get("product_name").unwrap_or_default(),
                sku: cr.try_get("sku").unwrap_or_default(),
                qty: cr.try_get("qty").unwrap_or(1),
            });
    }

    let treatments: Vec<MasterTreatmentRow> = treatment_rows
        .into_iter()
        .map(|row| {
            let id: String = row.try_get("id").unwrap_or_default();
            let consumables = consumables_by_treatment.remove(&id).unwrap_or_default();
            MasterTreatmentRow {
                id,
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
                uses_stock: row.try_get("uses_stock").unwrap_or(false),
                stock_mode: row.try_get("stock_mode").unwrap_or_else(|_| "none".to_string()),
                self_stock_qty: row.try_get("self_stock_qty").unwrap_or(0),
                consumables,
                is_active: row.try_get("is_active").unwrap_or(true),
            }
        })
        .collect();

    let category_options = categories
        .into_iter()
        .map(|c| TreatmentCategoryOption {
            id: c.id.to_string(),
            name: c.name,
        })
        .collect();

    let products = product_rows
        .into_iter()
        .map(|r| TreatmentProductOption {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
        })
        .collect();

    Ok(MasterTreatmentsPageData {
        treatments,
        categories: category_options,
        products,
    })
}

async fn validate_and_sync_treatment_consumables(
    company_id: Uuid,
    treatment_id: Uuid,
    uses_stock: bool,
    consumables: Vec<TreatmentConsumableInputLine>,
) -> laravel::Result<()> {
    let mut merged: HashMap<Uuid, i32> = HashMap::new();
    if uses_stock {
        for line in consumables {
            if line.qty <= 0 {
                invalid!(consumables => "Jumlah pemakaian produk/bahan tindakan minimal 1 pcs.");
            }
            *merged.entry(line.product_id).or_insert(0) += line.qty;
        }
        if merged.is_empty() {
            invalid!(consumables => "Pilih minimal 1 produk/bahan jika tindakan menggunakan stok.");
        }
        let pids: Vec<Uuid> = merged.keys().copied().collect();
        let valid_count: i64 = db::query!(
            "SELECT COUNT(*)::bigint FROM products
             WHERE id IN ({...pids}) AND company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL"
        )
        .scalar()
        .await?
        .unwrap_or(0);
        if valid_count != pids.len() as i64 {
            invalid!(consumables => "Produk bahan tindakan tidak ditemukan atau tidak aktif.");
        }
    }

    db::query!("DELETE FROM treatment_consumables WHERE treatment_id = {treatment_id}")
        .update()
        .await?;
    for (product_id, qty) in merged {
        let id = laravel::str::uuid7();
        db::query!(
            "INSERT INTO treatment_consumables (id, treatment_id, product_id, qty, created_at, updated_at)
             VALUES ({id}, {treatment_id}, {product_id}, {qty}, NOW(), NOW())"
        )
        .update()
        .await?;
    }
    Ok(())
}

fn resolve_stock_mode(stock_mode: Option<&str>, uses_stock: bool) -> laravel::Result<String> {
    if let Some(raw) = stock_mode.map(str::trim).filter(|s| !s.is_empty()) {
        let lower = raw.to_ascii_lowercase();
        if matches!(lower.as_str(), "none" | "self" | "consumables") {
            return Ok(lower);
        }
        invalid!(stock_mode => "Mode stok tindakan tidak valid.");
    }
    Ok(if uses_stock { "consumables" } else { "none" }.to_string())
}

pub async fn adjust_treatment_self_stock(
    treatment: Treatment,
    branch_id: Uuid,
    actor_id: Uuid,
    direction: &str,
    qty: i32,
    notes: Option<String>,
) -> laravel::Result<i32> {
    let dir = direction.trim().to_ascii_lowercase();
    if dir != "in" && dir != "out" {
        invalid!(direction => "Arah mutasi stok harus 'in' atau 'out'.");
    }
    if qty <= 0 {
        invalid!(qty => "Jumlah stok minimal 1.");
    }

    let tid = treatment.id;
    let mode: String = db::query!(
        "SELECT COALESCE(stock_mode, CASE WHEN COALESCE(uses_stock, FALSE) THEN 'consumables' ELSE 'none' END)
         FROM treatments WHERE id = {tid}"
    )
    .scalar()
    .await?
    .unwrap_or_else(|| "none".to_string());
    if mode != "self" {
        invalid!(direction => "Tindakan ini tidak menggunakan mode stok mandiri.");
    }

    let clean_notes = notes.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let balance_after = db::transaction(async |tx| {
        let row = db::query!(
            tx,
            "SELECT id, qty FROM treatment_stocks
             WHERE treatment_id = {tid} AND branch_id = {branch_id}
             FOR UPDATE"
        )
        .select()
        .await?
        .into_iter()
        .next();

        let (stock_id, current_qty) = match row {
            Some(r) => (Some(r.try_get::<Uuid>("id")?), r.try_get::<i32>("qty")?),
            None => (None, 0),
        };

        let delta = if dir == "in" {
            qty
        } else {
            if qty > current_qty {
                invalid!(qty => format!("Stok tindakan tidak mencukupi: tersedia {current_qty}, diminta {qty}."));
            }
            -qty
        };
        let next_qty = current_qty + delta;

        if let Some(sid) = stock_id {
            db::query!(
                tx,
                "UPDATE treatment_stocks SET qty = {next_qty}, updated_at = NOW() WHERE id = {sid}"
            )
            .update()
            .await?;
        } else {
            let sid = laravel::str::uuid7();
            db::query!(
                tx,
                "INSERT INTO treatment_stocks (id, treatment_id, branch_id, qty, created_at, updated_at)
                 VALUES ({sid}, {tid}, {branch_id}, {next_qty}, NOW(), NOW())"
            )
            .update()
            .await?;
        }

        let mov_id = laravel::str::uuid7();
        let mov_type = if dir == "in" { "stock_in" } else { "stock_out" };
        db::query!(
            tx,
            "INSERT INTO treatment_stock_movements
             (id, treatment_id, branch_id, movement_type, qty_delta, balance_after, reference_type, reference_id, notes, actor_id, created_at)
             VALUES ({mov_id}, {tid}, {branch_id}, {mov_type}, {delta}, {next_qty}, 'manual_adjustment', NULL, {clean_notes}, {actor_id}, NOW())"
        )
        .update()
        .await?;

        Ok(next_qty)
    })
    .await?;

    Ok(balance_after)
}

#[allow(clippy::too_many_arguments)]
pub async fn create_master_treatment(
    company_id: Uuid,
    branch_id: Option<Uuid>,
    actor_id: Uuid,
    code: String,
    name: String,
    category_id: Option<Uuid>,
    service_type: String,
    base_price: f64,
    commission_rate: f64,
    recommendation_rate: f64,
    duration_minutes: i32,
    requires_doctor: bool,
    uses_stock: bool,
    stock_mode: Option<String>,
    initial_stock_qty: Option<i32>,
    consumables: Vec<TreatmentConsumableInputLine>,
) -> laravel::Result<Treatment> {
    let resolved_mode = resolve_stock_mode(stock_mode.as_deref(), uses_stock)?;
    let uses_any_stock = resolved_mode != "none";
    let clean_code = code.trim().to_uppercase();
    let clean_name = name.trim().to_string();
    let clean_service_type = service_type.trim().to_string();
    if !matches!(
        clean_service_type.to_ascii_lowercase().as_str(),
        "facial" | "aesthetic" | "laser" | "injection" | "jasa" | "treatment" | "consultation"
    ) {
        invalid!(service_type => "Jenis layanan tindakan tidak valid.");
    }
    if clean_code.is_empty() {
        invalid!(code => "Kode tindakan wajib diisi.");
    }
    if clean_name.is_empty() {
        invalid!(name => "Nama tindakan wajib diisi.");
    }
    if !base_price.is_finite() || base_price <= 0.0 || base_price > 999_999_999_999.0 {
        invalid!(base_price => "Tarif dasar harus lebih dari Rp 0 dan maksimal Rp 999.999.999.999.");
    }
    if !(5..=1440).contains(&duration_minutes) {
        invalid!(duration_minutes => "Durasi tindakan harus antara 5 sampai 1440 menit.");
    }
    if !commission_rate.is_finite() || !(0.0..=100.0).contains(&commission_rate) {
        invalid!(commission_rate => "Komisi dokter / pelaksana harus antara 0% sampai 100%.");
    }
    if !recommendation_rate.is_finite() || !(0.0..=100.0).contains(&recommendation_rate) {
        invalid!(recommendation_rate => "Komisi rekomendasi harus antara 0% sampai 100%.");
    }
    if let Some(cat_id) = category_id {
        let cat_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM treatment_categories WHERE id = {cat_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !cat_exists {
            invalid!(category_id => "Kategori tindakan tidak ditemukan.");
        }
    }
    let dup: bool = db::query!(
        "SELECT EXISTS(SELECT 1 FROM treatments WHERE company_id = {company_id} AND UPPER(code) = {clean_code} AND deleted_at IS NULL)"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if dup {
        invalid!(code => "Kode tindakan sudah digunakan.");
    }

    let price_dec = format!("{base_price:.2}").parse::<Decimal>().unwrap_or_default();
    let comm_dec = format!("{commission_rate:.2}").parse::<Decimal>().unwrap_or_default();
    let rec_dec = format!("{recommendation_rate:.2}").parse::<Decimal>().unwrap_or_default();
    let created = create!(Treatment {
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
    .await?;
    let tid = created.id;
    db::query!("UPDATE treatments SET uses_stock = {uses_any_stock}, stock_mode = {resolved_mode} WHERE id = {tid}")
        .update()
        .await?;
    validate_and_sync_treatment_consumables(
        company_id,
        tid,
        resolved_mode == "consumables",
        consumables,
    )
    .await?;
    if resolved_mode == "self"
        && let (Some(bid), Some(init_qty)) = (branch_id, initial_stock_qty)
        && init_qty > 0
    {
        adjust_treatment_self_stock(
            created.clone(),
            bid,
            actor_id,
            "in",
            init_qty,
            Some("Stok awal master tindakan".to_string()),
        )
        .await?;
    }
    Ok(created)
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
    uses_stock: bool,
    stock_mode: Option<String>,
    consumables: Vec<TreatmentConsumableInputLine>,
    is_active: bool,
) -> laravel::Result<Treatment> {
    let resolved_mode = resolve_stock_mode(stock_mode.as_deref(), uses_stock)?;
    let uses_any_stock = resolved_mode != "none";
    let clean_name = name.trim().to_string();
    let clean_service_type = service_type.trim().to_string();
    if !matches!(
        clean_service_type.to_ascii_lowercase().as_str(),
        "facial" | "aesthetic" | "laser" | "injection" | "jasa" | "treatment" | "consultation"
    ) {
        invalid!(service_type => "Jenis layanan tindakan tidak valid.");
    }
    if clean_name.is_empty() {
        invalid!(name => "Nama tindakan wajib diisi.");
    }
    if !base_price.is_finite() || base_price <= 0.0 || base_price > 999_999_999_999.0 {
        invalid!(base_price => "Tarif dasar harus lebih dari Rp 0 dan maksimal Rp 999.999.999.999.");
    }
    if !(5..=1440).contains(&duration_minutes) {
        invalid!(duration_minutes => "Durasi tindakan harus antara 5 sampai 1440 menit.");
    }
    if !commission_rate.is_finite() || !(0.0..=100.0).contains(&commission_rate) {
        invalid!(commission_rate => "Komisi dokter / pelaksana harus antara 0% sampai 100%.");
    }
    if !recommendation_rate.is_finite() || !(0.0..=100.0).contains(&recommendation_rate) {
        invalid!(recommendation_rate => "Komisi rekomendasi harus antara 0% sampai 100%.");
    }
    if let Some(cat_id) = category_id {
        let cat_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM treatment_categories WHERE id = {cat_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !cat_exists {
            invalid!(category_id => "Kategori tindakan tidak ditemukan.");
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

    let tid = treatment.id;
    let cid = treatment.company_id;
    db::query!("UPDATE treatments SET uses_stock = {uses_any_stock}, stock_mode = {resolved_mode} WHERE id = {tid}")
        .update()
        .await?;
    validate_and_sync_treatment_consumables(cid, tid, resolved_mode == "consumables", consumables).await?;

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
