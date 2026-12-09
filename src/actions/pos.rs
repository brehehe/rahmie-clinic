use std::collections::HashMap;
use std::str::FromStr;

use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date, tz::Offset};
use serde::{Deserialize, Serialize};

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::next_document_number;
use crate::models::{Branch, CashierSession, Deposit, Invoice, InvoiceItem, InvoiceStatus, Patient, ProductStock};
use crate::support::document_number::DocumentType;
use crate::support::promotions::{active_promotion_rules, resolve_discount};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosInvoiceItemRow {
    pub id: String,
    pub item_type: String,
    pub description: String,
    pub qty: i32,
    pub unit_price: f64,
    pub discount_amount: f64,
    pub line_total: f64,
    pub is_compounded: bool,
    pub detail_subtitle: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPaymentRow {
    pub id: String,
    pub payment_number: String,
    pub payment_method: String,
    pub amount: f64,
    pub cash_received: Option<f64>,
    pub change_amount: f64,
    pub reference_no: Option<String>,
    pub paid_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosDepositOption {
    pub id: String,
    pub label: String,
    pub service_type: String,
    pub balance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPrescriptionIngredient {
    pub product_id: Option<String>,
    pub name: String,
    pub strength: Option<String>,
    pub qty: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPrescriptionItemSummary {
    pub id: String,
    pub product_name: String,
    pub qty: i32,
    pub dosage_instruction: String,
    pub notes: Option<String>,
    pub is_compounded: bool,
    pub racikan_group: Option<String>,
    pub dosage_form: Option<String>,
    pub dose_per_unit: Option<String>,
    pub frequency: Option<String>,
    pub route: Option<String>,
    pub duration_days: Option<i32>,
    pub ingredients: Vec<PosPrescriptionIngredient>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPrescriptionSummary {
    pub prescription_number: String,
    pub doctor_name: String,
    pub notes: Option<String>,
    pub items: Vec<PosPrescriptionItemSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosTreatmentSummary {
    pub id: String,
    pub order_number: String,
    pub treatment_name: String,
    pub qty: i32,
    pub status: String,
    pub executor_name: Option<String>,
    pub instructions: Option<String>,
    pub subtotal: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosInvoiceRow {
    pub id: String,
    pub invoice_number: String,
    pub patient_id: Option<String>,
    pub patient_name: String,
    pub patient_code: Option<String>,
    pub patient_phone: Option<String>,
    pub subtotal: f64,
    pub discount_total: f64,
    /// Why a manual discount was granted; `None` when the discount came from a promotion.
    pub discount_reason: Option<String>,
    pub tax_total: f64,
    pub grand_total: f64,
    pub paid_amount: f64,
    pub remaining_amount: f64,
    pub status: String,
    pub issued_at: String,
    pub items: Vec<PosInvoiceItemRow>,
    pub payments: Vec<PosPaymentRow>,
    pub deposits: Vec<PosDepositOption>,
    pub prescription: Option<PosPrescriptionSummary>,
    pub visit_treatments: Vec<PosTreatmentSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosSessionInfo {
    pub id: String,
    pub opened_at: String,
    pub opening_cash: f64,
    pub cash_collected: f64,
    pub non_cash_collected: f64,
    pub expected_cash: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosSummary {
    pub waiting_count: usize,
    pub partial_count: usize,
    pub paid_count: usize,
    pub total_collected: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosSessionHistoryRow {
    pub id: String,
    pub cashier_name: String,
    pub opened_at: String,
    pub closed_at: Option<String>,
    pub opening_cash: f64,
    pub expected_cash: Option<f64>,
    pub actual_cash: Option<f64>,
    pub variance_amount: Option<f64>,
    pub variance_reason: Option<String>,
    pub status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosCatalogItem {
    pub id: String,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub price: f64,
    pub stock: Option<i32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPatientOption {
    pub id: String,
    pub patient_code: String,
    pub name: String,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosMethodRecapRow {
    pub payment_method: String,
    pub tx_count: usize,
    pub total_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosProductSalesRow {
    pub description: String,
    pub item_type: String,
    pub total_qty: i32,
    pub total_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosCommissionRow {
    pub bill_number: String,
    pub recommender_name: String,
    pub customer_name: String,
    pub grand_total: f64,
    pub handover_status: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPagination {
    pub page: i64,
    pub per_page: i64,
    pub has_more: bool,
    pub estimated_total: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosWorkspaceData {
    pub invoices: Vec<PosInvoiceRow>,
    pub pagination: PosPagination,
    pub active_session: Option<PosSessionInfo>,
    pub sessions_history: Vec<PosSessionHistoryRow>,
    pub catalog_items: Vec<PosCatalogItem>,
    pub patients: Vec<PosPatientOption>,
    pub method_recap: Vec<PosMethodRecapRow>,
    pub product_sales: Vec<PosProductSalesRow>,
    pub commissions: Vec<PosCommissionRow>,
    pub summary: PosSummary,
    pub branch_name: String,
}

fn d2f(val: impl std::fmt::Display) -> f64 {
    val.to_string().parse::<f64>().unwrap_or(0.0)
}

pub async fn get_active_cashier_session(branch_id: Uuid, cashier_id: Uuid) -> laravel::Result<Option<CashierSession>> {
    CashierSession::query()
        .filter(
            CashierSession::branch_id.eq(branch_id)
                & CashierSession::cashier_id.eq(cashier_id)
                & CashierSession::status.eq("open"),
        )
        .order_by(CashierSession::opened_at.desc())
        .first()
        .await
}

#[derive(db::FromRow)]
struct PosWorkspaceInvoice {
    id: Uuid,
    invoice_number: String,
    patient_id: Option<Uuid>,
    visit_id: Option<Uuid>,
    subtotal: Decimal,
    discount_total: Decimal,
    discount_reason: Option<String>,
    tax_total: Decimal,
    grand_total: Decimal,
    paid_amount: Decimal,
    status: String,
    issued_at: Timestamp,
}

pub async fn get_pos_workspace_data(
    branch_id: Option<Uuid>,
    cashier_id: Uuid,
    search: Option<&str>,
    status_filter: Option<&str>,
    page: i64,
) -> laravel::Result<PosWorkspaceData> {
    let page = page.max(1);
    let per_page: i64 = 25;
    let offset = (page - 1).saturating_mul(per_page);
    let fetch_limit = per_page + 1;

    let branch_name = if let Some(bid) = branch_id {
        Branch::query()
            .filter(Branch::id.eq(bid) & Branch::deleted_at.is_null())
            .first()
            .await?
            .map(|b| format!("{} — {}", b.code, b.name))
            .unwrap_or_else(|| "-".to_string())
    } else {
        "Semua Cabang".to_string()
    };

    let mut query = db::table("invoices").select([
        "id",
        "invoice_number",
        "patient_id",
        "visit_id",
        "subtotal",
        "discount_total",
        "discount_reason",
        "tax_total",
        "grand_total",
        "paid_amount",
        "status",
        "issued_at",
    ]);
    if let Some(bid) = branch_id {
        query = query.filter(Invoice::branch_id.eq(bid));
    }
    if let Some(status) = status_filter
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "all")
    {
        query = query.filter(Invoice::status.eq(status));
    }
    if let Some(search) = search.map(str::trim).filter(|value| !value.is_empty()) {
        let pattern = format!("%{search}%");
        let matching_patient_ids = db::table("patients")
            .select(["id"])
            .filter(
                Patient::deleted_at.is_null() & (Patient::name.like(&pattern) | Patient::patient_code.like(&pattern)),
            )
            .limit(40)
            .get::<Uuid>()
            .await?;
        let mut search_filter = Invoice::invoice_number.like(&pattern);
        if !matching_patient_ids.is_empty() {
            search_filter |= Invoice::patient_id.is_in(matching_patient_ids);
        }
        query = query.filter(search_filter);
    }

    let mut all_invoices = query
        .order_by(Invoice::created_at.desc())
        .limit(fetch_limit as u64)
        .offset(offset as u64)
        .get::<PosWorkspaceInvoice>()
        .await?;

    let has_more = all_invoices.len() as i64 > per_page;
    if has_more {
        all_invoices.truncate(per_page as usize);
    }

    let estimated_total: i64 =
        db::query!("SELECT GREATEST(COALESCE(reltuples::bigint, 0), 0) FROM pg_class WHERE relname = 'invoices'")
            .scalar()
            .await
            .unwrap_or(Some(0))
            .unwrap_or(0)
            .max(all_invoices.len() as i64);

    let mut waiting_count = 0usize;
    let mut partial_count = 0usize;
    let mut paid_count = 0usize;
    let mut total_collected = 0.0f64;

    for inv in &all_invoices {
        let paid = d2f(&inv.paid_amount);
        total_collected += paid;
        if inv.status == InvoiceStatus::Paid.as_str() {
            paid_count += 1;
        } else if inv.status == InvoiceStatus::PartiallyPaid.as_str() {
            partial_count += 1;
        } else if inv.status == InvoiceStatus::Issued.as_str() {
            waiting_count += 1;
        }
    }

    let invoice_ids: Vec<Uuid> = all_invoices.iter().map(|i| i.id).collect();
    let patient_ids: Vec<Uuid> = all_invoices.iter().filter_map(|i| i.patient_id).collect();
    let visit_ids: Vec<Uuid> = all_invoices.iter().filter_map(|i| i.visit_id).collect();

    let (
        patient_map_res,
        items_by_invoice_res,
        payments_by_invoice_res,
        deposits_by_patient_res,
        active_session_res,
        sessions_history,
        product_catalog_rows,
        treatment_catalog_rows,
        patients_options,
        commissions,
        prescriptions_by_visit,
        treatments_by_visit,
    ) = tokio::join!(
        async {
            let mut map: HashMap<Uuid, Patient> = HashMap::new();
            if !patient_ids.is_empty() {
                for p in Patient::query()
                    .filter(Patient::id.is_in(patient_ids.clone()))
                    .get()
                    .await?
                {
                    map.insert(p.id, p);
                }
            }
            Ok::<_, laravel::Error>(map)
        },
        async {
            let mut map: HashMap<Uuid, Vec<PosInvoiceItemRow>> = HashMap::new();
            if !invoice_ids.is_empty() {
                let rows = db::query!(
                    "SELECT ii.id::text AS id,
                            ii.invoice_id,
                            ii.item_type,
                            ii.description,
                            ii.qty,
                            COALESCE(ii.unit_price, 0)::float8 AS unit_price,
                            COALESCE(ii.discount_amount, 0)::float8 AS discount_amount,
                            COALESCE(ii.line_total, 0)::float8 AS line_total,
                            tord.order_number AS trt_order_number,
                            toi.instructions AS trt_instructions,
                            exec_u.name AS trt_executor_name,
                            COALESCE(pri.is_compounded, FALSE) AS rx_is_compounded,
                            pri.racikan_group AS rx_racikan_group,
                            pri.dosage_form AS rx_dosage_form,
                            pri.dose_per_unit AS rx_dose_per_unit,
                            pri.frequency AS rx_frequency,
                            pri.route AS rx_route,
                            pri.duration_days AS rx_duration_days,
                            pri.dosage_instruction AS rx_dosage_instruction,
                            pri.ingredients_json::text AS rx_ingredients_json
                     FROM invoice_items ii
                     LEFT JOIN treatment_order_items toi
                            ON ii.item_type = 'treatment' AND toi.id = ii.source_id
                     LEFT JOIN treatment_orders tord
                            ON tord.id = toi.treatment_order_id
                     LEFT JOIN users exec_u
                            ON exec_u.id = toi.assigned_executor_id
                     LEFT JOIN pharmacy_order_items poi
                            ON ii.item_type = 'pharmacy' AND poi.id = ii.source_id
                     LEFT JOIN pharmacy_orders po
                            ON po.id = poi.pharmacy_order_id
                     LEFT JOIN LATERAL (
                         SELECT pi.*
                         FROM prescription_items pi
                         WHERE po.prescription_id IS NOT NULL
                           AND pi.prescription_id = po.prescription_id
                           AND (
                               (poi.product_id IS NOT NULL AND pi.product_id = poi.product_id)
                               OR pi.product_name_snapshot = poi.product_name_snapshot
                               OR ii.description LIKE ('%' || pi.product_name_snapshot || '%')
                           )
                         ORDER BY CASE WHEN poi.product_id IS NOT NULL AND pi.product_id = poi.product_id THEN 0 ELSE 1 END ASC
                         LIMIT 1
                     ) pri ON TRUE
                     WHERE ii.invoice_id IN ({...invoice_ids})
                     ORDER BY CASE
                                WHEN ii.item_type = 'treatment' THEN 0
                                WHEN ii.item_type = 'pharmacy' AND COALESCE(pri.is_compounded, FALSE) = FALSE THEN 1
                                WHEN ii.item_type = 'pharmacy' AND COALESCE(pri.is_compounded, FALSE) = TRUE THEN 2
                                ELSE 3
                              END ASC,
                              ii.id ASC"
                )
                .select()
                .await
                .unwrap_or_default();

                for row in rows {
                    let Ok(inv_id) = row.try_get::<Uuid>("invoice_id") else {
                        continue;
                    };
                    let item_type: String = row.try_get("item_type").unwrap_or_default();
                    let is_compounded: bool = row.try_get("rx_is_compounded").unwrap_or(false);

                    let detail_subtitle = if item_type == "treatment" {
                        let mut parts: Vec<String> = Vec::new();
                        if let Some(ord) = row.try_get::<Option<String>>("trt_order_number").ok().flatten() {
                            parts.push(ord);
                        }
                        if let Some(exec) = row.try_get::<Option<String>>("trt_executor_name").ok().flatten() {
                            parts.push(format!("Pelaksana: {exec}"));
                        }
                        if let Some(instr) = row
                            .try_get::<Option<String>>("trt_instructions")
                            .ok()
                            .flatten()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                        {
                            parts.push(instr);
                        }
                        if parts.is_empty() {
                            None
                        } else {
                            Some(parts.join(" · "))
                        }
                    } else if item_type == "pharmacy" {
                        let mut parts: Vec<String> = Vec::new();
                        if is_compounded {
                            if let Some(grp) = row
                                .try_get::<Option<String>>("rx_racikan_group")
                                .ok()
                                .flatten()
                                .filter(|s| !s.trim().is_empty())
                            {
                                parts.push(grp);
                            }
                            if let Some(form) = row
                                .try_get::<Option<String>>("rx_dosage_form")
                                .ok()
                                .flatten()
                                .filter(|s| !s.trim().is_empty())
                            {
                                parts.push(form);
                            }
                            if let Some(signa) = row
                                .try_get::<Option<String>>("rx_dosage_instruction")
                                .ok()
                                .flatten()
                                .filter(|s| !s.trim().is_empty())
                            {
                                parts.push(format!("Signa: {signa}"));
                            }
                            if let Some(ing_str) = row.try_get::<Option<String>>("rx_ingredients_json").ok().flatten()
                                && let Ok(ings) = serde_json::from_str::<Vec<serde_json::Value>>(&ing_str)
                            {
                                let comp: Vec<String> = ings
                                    .iter()
                                    .filter_map(|v| {
                                        let n = v.get("name").and_then(|x| x.as_str())?.trim();
                                        if n.is_empty() {
                                            return None;
                                        }
                                        let st = v
                                            .get("strength")
                                            .and_then(|x| x.as_str())
                                            .map(str::trim)
                                            .filter(|s| !s.is_empty());
                                        let q = v
                                            .get("qty")
                                            .and_then(|x| x.as_str())
                                            .map(str::trim)
                                            .filter(|s| !s.is_empty());
                                        Some(match (st, q) {
                                            (Some(s), Some(qty)) => format!("{n} {s} ({qty})"),
                                            (Some(s), None) => format!("{n} {s}"),
                                            (None, Some(qty)) => format!("{n} ({qty})"),
                                            (None, None) => n.to_string(),
                                        })
                                    })
                                    .collect();
                                if !comp.is_empty() {
                                    parts.push(format!("Komposisi: {}", comp.join(", ")));
                                }
                            }
                        } else {
                            if let Some(signa) = row
                                .try_get::<Option<String>>("rx_dosage_instruction")
                                .ok()
                                .flatten()
                                .filter(|s| !s.trim().is_empty())
                            {
                                parts.push(format!("Signa: {signa}"));
                            }
                            if let Some(dose) = row
                                .try_get::<Option<String>>("rx_dose_per_unit")
                                .ok()
                                .flatten()
                                .filter(|s| !s.trim().is_empty())
                            {
                                parts.push(dose);
                            }
                            if let Some(route) = row
                                .try_get::<Option<String>>("rx_route")
                                .ok()
                                .flatten()
                                .filter(|s| !s.trim().is_empty())
                            {
                                parts.push(route);
                            }
                            if let Some(dur) = row.try_get::<Option<i32>>("rx_duration_days").ok().flatten() {
                                parts.push(format!("{dur} hari"));
                            }
                        }
                        if parts.is_empty() {
                            None
                        } else {
                            Some(parts.join(" · "))
                        }
                    } else {
                        None
                    };

                    map.entry(inv_id).or_default().push(PosInvoiceItemRow {
                        id: row.try_get("id").unwrap_or_default(),
                        item_type,
                        description: row.try_get("description").unwrap_or_default(),
                        qty: row.try_get("qty").unwrap_or(1),
                        unit_price: row.try_get("unit_price").unwrap_or(0.0),
                        discount_amount: row.try_get("discount_amount").unwrap_or(0.0),
                        line_total: row.try_get("line_total").unwrap_or(0.0),
                        is_compounded,
                        detail_subtitle,
                    });
                }
            }
            Ok::<_, laravel::Error>(map)
        },
        async {
            let mut map: HashMap<Uuid, Vec<PosPaymentRow>> = HashMap::new();
            if !invoice_ids.is_empty() {
                let rows = db::query!(
                    "SELECT pa.invoice_id,
                            COALESCE(pa.allocated_amount, 0)::float8 AS allocated_amount,
                            p.id::text AS payment_id, p.payment_number, p.payment_method,
                            p.cash_received::float8 AS cash_received,
                            COALESCE(p.change_amount, 0)::float8 AS change_amount,
                            p.reference_no, p.paid_at::text AS paid_at
                     FROM payment_allocations pa
                     INNER JOIN payments p ON p.id = pa.payment_id
                     WHERE pa.invoice_id IN ({...invoice_ids})
                     ORDER BY p.paid_at DESC"
                )
                .select()
                .await
                .unwrap_or_default();

                for row in rows {
                    if let Ok(inv_id) = row.try_get::<Uuid>("invoice_id") {
                        map.entry(inv_id).or_default().push(PosPaymentRow {
                            id: row.try_get("payment_id").unwrap_or_default(),
                            payment_number: row.try_get("payment_number").unwrap_or_default(),
                            payment_method: row.try_get("payment_method").unwrap_or_default(),
                            amount: row.try_get("allocated_amount").unwrap_or(0.0),
                            cash_received: row.try_get::<Option<f64>>("cash_received").ok().flatten(),
                            change_amount: row.try_get("change_amount").unwrap_or(0.0),
                            reference_no: row.try_get::<Option<String>>("reference_no").ok().flatten(),
                            paid_at: row.try_get("paid_at").unwrap_or_default(),
                        });
                    }
                }
            }
            map
        },
        async {
            let mut map: HashMap<Uuid, Vec<PosDepositOption>> = HashMap::new();
            if !patient_ids.is_empty() {
                for dep in Deposit::query()
                    .filter(Deposit::patient_id.is_in(patient_ids.clone()))
                    .get()
                    .await?
                {
                    let bal = d2f(&dep.balance);
                    if bal > 0.0 {
                        map.entry(dep.patient_id).or_default().push(PosDepositOption {
                            id: dep.id.to_string(),
                            label: dep.label,
                            service_type: dep.service_type,
                            balance: bal,
                        });
                    }
                }
            }
            Ok::<_, laravel::Error>(map)
        },
        async {
            if let Some(bid) = branch_id
                && let Some(sess) = get_active_cashier_session(bid, cashier_id).await?
            {
                let sid = sess.id;
                let totals = db::query!(
                        "SELECT
                            COALESCE(SUM(CASE WHEN payment_method = 'cash' THEN amount ELSE 0 END), 0)::float8 AS cash_collected,
                            COALESCE(SUM(CASE WHEN payment_method <> 'cash' THEN amount ELSE 0 END), 0)::float8 AS non_cash_collected
                         FROM payments
                         WHERE cashier_session_id = {sid}"
                    )
                    .select()
                    .await
                    .ok()
                    .and_then(|rows| rows.into_iter().next());

                let (cash_collected, non_cash_collected) = match totals {
                    Some(r) => (
                        r.try_get("cash_collected").unwrap_or(0.0),
                        r.try_get("non_cash_collected").unwrap_or(0.0),
                    ),
                    None => (0.0, 0.0),
                };
                let opening_cash = d2f(&sess.opening_cash);
                return Ok::<_, laravel::Error>(Some(PosSessionInfo {
                    id: sess.id.to_string(),
                    opened_at: sess.opened_at.to_string(),
                    opening_cash,
                    cash_collected,
                    non_cash_collected,
                    expected_cash: opening_cash + cash_collected,
                }));
            }
            Ok::<_, laravel::Error>(None)
        },
        async {
            let rows = db::query!(
                "SELECT cs.id::text AS id, COALESCE(u.name, '-') AS cashier_name,
                        cs.opened_at::text AS opened_at, cs.closed_at::text AS closed_at,
                        COALESCE(cs.opening_cash, 0)::float8 AS opening_cash,
                        cs.expected_cash::float8 AS expected_cash,
                        cs.actual_cash::float8 AS actual_cash,
                        cs.variance_amount::float8 AS variance_amount,
                        cs.variance_reason, cs.status
                 FROM cashier_sessions cs
                 LEFT JOIN users u ON u.id = cs.cashier_id
                 WHERE ({branch_id}::uuid IS NULL OR cs.branch_id = {branch_id})
                 ORDER BY cs.opened_at DESC
                 LIMIT 40"
            )
            .select()
            .await
            .unwrap_or_default();

            rows.into_iter()
                .map(|row| PosSessionHistoryRow {
                    id: row.try_get("id").unwrap_or_default(),
                    cashier_name: row.try_get("cashier_name").unwrap_or_else(|_| "-".to_string()),
                    opened_at: row.try_get("opened_at").unwrap_or_default(),
                    closed_at: row.try_get::<Option<String>>("closed_at").ok().flatten(),
                    opening_cash: row.try_get("opening_cash").unwrap_or(0.0),
                    expected_cash: row.try_get::<Option<f64>>("expected_cash").ok().flatten(),
                    actual_cash: row.try_get::<Option<f64>>("actual_cash").ok().flatten(),
                    variance_amount: row.try_get::<Option<f64>>("variance_amount").ok().flatten(),
                    variance_reason: row.try_get::<Option<String>>("variance_reason").ok().flatten(),
                    status: row.try_get("status").unwrap_or_default(),
                })
                .collect::<Vec<_>>()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name, p.requires_prescription,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        COALESCE(ps.total_stock, 0)::int4 AS stock
                 FROM products p
                 LEFT JOIN (
                     SELECT product_id,
                            SUM(GREATEST(on_hand_qty - reserved_qty - quarantined_qty, 0))::int4 AS total_stock
                     FROM product_stocks
                     GROUP BY product_id
                 ) ps ON ps.product_id = p.id
                 WHERE p.is_active = TRUE AND p.deleted_at IS NULL
                 ORDER BY p.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, code, name, COALESCE(base_price, 0)::float8 AS base_price
                 FROM treatments
                 WHERE is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            Patient::query()
                .filter(Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|p| PosPatientOption {
                    id: p.id.to_string(),
                    patient_code: p.patient_code,
                    name: p.name,
                    phone: p.phone,
                })
                .collect::<Vec<_>>()
        },
        async {
            if let Some(bid) = branch_id {
                let rows = db::query!(
                    "SELECT po.bill_number, COALESCE(u.name, '-') AS recommender_name,
                            po.customer_name, COALESCE(po.grand_total, 0)::float8 AS grand_total,
                            po.handover_status, po.created_at::text AS created_at
                     FROM pharmacy_orders po
                     LEFT JOIN users u ON u.id = po.recommended_by_employee_id
                     WHERE po.branch_id = {bid}
                       AND po.recommended_by_employee_id IS NOT NULL
                     ORDER BY po.created_at DESC
                     LIMIT 80"
                )
                .select()
                .await
                .unwrap_or_default();

                rows.into_iter()
                    .map(|row| PosCommissionRow {
                        bill_number: row.try_get("bill_number").unwrap_or_default(),
                        recommender_name: row.try_get("recommender_name").unwrap_or_else(|_| "-".to_string()),
                        customer_name: row.try_get("customer_name").unwrap_or_default(),
                        grand_total: row.try_get("grand_total").unwrap_or(0.0),
                        handover_status: row.try_get("handover_status").unwrap_or_default(),
                        created_at: row.try_get("created_at").unwrap_or_default(),
                    })
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        },
        async {
            let mut rx_map: HashMap<Uuid, PosPrescriptionSummary> = HashMap::new();
            if !visit_ids.is_empty() {
                let rx_rows = db::query!(
                    "SELECT pr.visit_id, pr.prescription_number, pr.notes AS rx_notes,
                            COALESCE(u.name, '-') AS doctor_name,
                            pi.id::text AS item_id, pi.product_name_snapshot, pi.qty,
                            pi.dosage_instruction, pi.notes AS item_notes,
                            COALESCE(pi.is_compounded, FALSE) AS is_compounded,
                            pi.racikan_group, pi.dosage_form, pi.dose_per_unit,
                            pi.frequency, pi.route, pi.duration_days,
                            pi.ingredients_json::text AS ingredients_json
                     FROM prescriptions pr
                     LEFT JOIN users u ON u.id = pr.doctor_id
                     INNER JOIN prescription_items pi ON pi.prescription_id = pr.id
                     WHERE pr.visit_id IN ({...visit_ids})
                     ORDER BY pr.submitted_at DESC, pi.is_compounded ASC, pi.racikan_group ASC NULLS LAST, pi.id ASC"
                )
                .select()
                .await
                .unwrap_or_default();

                for row in rx_rows {
                    let Ok(vid) = row.try_get::<Uuid>("visit_id") else {
                        continue;
                    };
                    let rx_num: String = row.try_get("prescription_number").unwrap_or_default();
                    let entry = rx_map.entry(vid).or_insert_with(|| PosPrescriptionSummary {
                        prescription_number: rx_num.clone(),
                        doctor_name: row.try_get("doctor_name").unwrap_or_else(|_| "-".to_string()),
                        notes: row.try_get::<Option<String>>("rx_notes").ok().flatten(),
                        items: Vec::new(),
                    });
                    if entry.prescription_number != rx_num {
                        continue;
                    }
                    let ing_str: Option<String> = row.try_get("ingredients_json").ok().flatten();
                    let ingredients: Vec<PosPrescriptionIngredient> = ing_str
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok())
                        .unwrap_or_default();
                    entry.items.push(PosPrescriptionItemSummary {
                        id: row.try_get("item_id").unwrap_or_default(),
                        product_name: row.try_get("product_name_snapshot").unwrap_or_default(),
                        qty: row.try_get("qty").unwrap_or(1),
                        dosage_instruction: row.try_get("dosage_instruction").unwrap_or_default(),
                        notes: row.try_get::<Option<String>>("item_notes").ok().flatten(),
                        is_compounded: row.try_get("is_compounded").unwrap_or(false),
                        racikan_group: row.try_get::<Option<String>>("racikan_group").ok().flatten(),
                        dosage_form: row.try_get::<Option<String>>("dosage_form").ok().flatten(),
                        dose_per_unit: row.try_get::<Option<String>>("dose_per_unit").ok().flatten(),
                        frequency: row.try_get::<Option<String>>("frequency").ok().flatten(),
                        route: row.try_get::<Option<String>>("route").ok().flatten(),
                        duration_days: row.try_get::<Option<i32>>("duration_days").ok().flatten(),
                        ingredients,
                    });
                }
            }
            rx_map
        },
        async {
            let mut trt_map: HashMap<Uuid, Vec<PosTreatmentSummary>> = HashMap::new();
            if !visit_ids.is_empty() {
                let trt_rows = db::query!(
                    "SELECT tord.visit_id, tord.order_number, toi.id::text AS item_id,
                            t.name AS treatment_name, toi.qty, toi.status,
                            exec_u.name AS executor_name, toi.instructions,
                            COALESCE(toi.subtotal, 0)::float8 AS subtotal
                     FROM treatment_orders tord
                     INNER JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
                     INNER JOIN treatments t ON t.id = toi.treatment_id
                     LEFT JOIN users exec_u ON exec_u.id = toi.assigned_executor_id
                     WHERE tord.visit_id IN ({...visit_ids})
                     ORDER BY tord.created_at ASC, toi.id ASC"
                )
                .select()
                .await
                .unwrap_or_default();

                for row in trt_rows {
                    let Ok(vid) = row.try_get::<Uuid>("visit_id") else {
                        continue;
                    };
                    trt_map.entry(vid).or_default().push(PosTreatmentSummary {
                        id: row.try_get("item_id").unwrap_or_default(),
                        order_number: row.try_get("order_number").unwrap_or_default(),
                        treatment_name: row.try_get("treatment_name").unwrap_or_default(),
                        qty: row.try_get("qty").unwrap_or(1),
                        status: row.try_get("status").unwrap_or_default(),
                        executor_name: row.try_get::<Option<String>>("executor_name").ok().flatten(),
                        instructions: row.try_get::<Option<String>>("instructions").ok().flatten(),
                        subtotal: row.try_get("subtotal").unwrap_or(0.0),
                    });
                }
            }
            trt_map
        },
    );

    let patient_map = patient_map_res?;
    let mut items_by_invoice = items_by_invoice_res?;
    let mut payments_by_invoice = payments_by_invoice_res;
    let deposits_by_patient = deposits_by_patient_res?;
    let active_session = active_session_res?;

    let mut invoices = Vec::with_capacity(all_invoices.len());
    for inv in all_invoices {
        let patient = inv.patient_id.and_then(|pid| patient_map.get(&pid));
        let patient_name = patient
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Pelanggan Langsung (Walk-in)".to_string());
        let patient_code = patient.map(|p| p.patient_code.clone());
        let patient_phone = patient.and_then(|p| p.phone.clone());

        let grand_total = d2f(&inv.grand_total);
        let paid_amount = d2f(&inv.paid_amount);
        let remaining_amount = (grand_total - paid_amount).max(0.0);
        let prescription = inv.visit_id.and_then(|vid| prescriptions_by_visit.get(&vid).cloned());
        let visit_treatments = inv
            .visit_id
            .and_then(|vid| treatments_by_visit.get(&vid).cloned())
            .unwrap_or_default();

        invoices.push(PosInvoiceRow {
            id: inv.id.to_string(),
            invoice_number: inv.invoice_number,
            patient_id: inv.patient_id.map(|id| id.to_string()),
            patient_name,
            patient_code,
            patient_phone,
            subtotal: d2f(&inv.subtotal),
            discount_total: d2f(&inv.discount_total),
            discount_reason: inv.discount_reason,
            tax_total: d2f(&inv.tax_total),
            grand_total,
            paid_amount,
            remaining_amount,
            status: inv.status,
            issued_at: inv.issued_at.to_string(),
            items: items_by_invoice.remove(&inv.id).unwrap_or_default(),
            payments: payments_by_invoice.remove(&inv.id).unwrap_or_default(),
            deposits: inv
                .patient_id
                .and_then(|pid| deposits_by_patient.get(&pid).cloned())
                .unwrap_or_default(),
            prescription,
            visit_treatments,
        });
    }

    let mut catalog_items: Vec<PosCatalogItem> = product_catalog_rows
        .into_iter()
        .map(|row| {
            let requires_rx: bool = row.try_get("requires_prescription").unwrap_or(false);
            PosCatalogItem {
                id: row.try_get("id").unwrap_or_default(),
                code: row.try_get("sku").unwrap_or_default(),
                name: row.try_get("name").unwrap_or_default(),
                kind: if requires_rx {
                    "Produk Resep".to_string()
                } else {
                    "Produk OTC".to_string()
                },
                price: row.try_get("sell_price").unwrap_or(0.0),
                stock: Some(row.try_get("stock").unwrap_or(0)),
            }
        })
        .collect();

    for row in treatment_catalog_rows {
        catalog_items.push(PosCatalogItem {
            id: row.try_get("id").unwrap_or_default(),
            code: row.try_get("code").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            kind: "Tindakan".to_string(),
            price: row.try_get("base_price").unwrap_or(0.0),
            stock: None,
        });
    }

    let patients = patients_options;

    let mut method_totals: HashMap<String, (usize, f64)> = HashMap::new();
    let mut product_totals: HashMap<(String, String), (i32, f64)> = HashMap::new();
    for inv in &invoices {
        for p in &inv.payments {
            let entry = method_totals.entry(p.payment_method.clone()).or_insert((0, 0.0));
            entry.0 += 1;
            entry.1 += p.amount;
        }
        for it in &inv.items {
            let entry = product_totals
                .entry((it.description.clone(), it.item_type.clone()))
                .or_insert((0, 0.0));
            entry.0 += it.qty;
            entry.1 += it.line_total;
        }
    }
    let method_recap: Vec<PosMethodRecapRow> = method_totals
        .into_iter()
        .map(|(payment_method, (tx_count, total_amount))| PosMethodRecapRow {
            payment_method,
            tx_count,
            total_amount,
        })
        .collect();
    let product_sales: Vec<PosProductSalesRow> = product_totals
        .into_iter()
        .map(
            |((description, item_type), (total_qty, total_amount))| PosProductSalesRow {
                description,
                item_type,
                total_qty,
                total_amount,
            },
        )
        .collect();

    Ok(PosWorkspaceData {
        invoices,
        pagination: PosPagination {
            page,
            per_page,
            has_more,
            estimated_total,
        },
        active_session,
        sessions_history,
        catalog_items,
        patients,
        method_recap,
        product_sales,
        commissions,
        summary: PosSummary {
            waiting_count,
            partial_count,
            paid_count,
            total_collected,
        },
        branch_name,
    })
}

pub async fn open_cashier_session(
    branch_id: Uuid,
    cashier_id: Uuid,
    opening_cash: Decimal,
) -> laravel::Result<CashierSession> {
    if opening_cash < Decimal::from(0) {
        return Err(laravel::abort(422));
    }
    if get_active_cashier_session(branch_id, cashier_id).await?.is_some() {
        return Err(laravel::abort(409));
    }

    let sess = create!(CashierSession {
        branch_id,
        cashier_id,
        opened_at: Timestamp::now(),
        opening_cash: opening_cash.clone(),
        status: "open".to_string(),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(branch_id),
        actor_id: Some(cashier_id),
        action: "cashier_session.opened".to_string(),
        resource_type: "cashier_session".to_string(),
        resource_id: Some(sess.id),
        request_id: None,
        before_data: None,
        after_data: None,
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(sess)
}

pub async fn close_cashier_session(
    session_id: Uuid,
    branch_id: Uuid,
    cashier_id: Uuid,
    actual_cash: Decimal,
    variance_reason: Option<String>,
) -> laravel::Result<()> {
    if actual_cash < Decimal::from(0) {
        return Err(laravel::abort(422));
    }

    let sess = CashierSession::query()
        .filter(
            CashierSession::id.eq(session_id)
                & CashierSession::branch_id.eq(branch_id)
                & CashierSession::status.eq("open"),
        )
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let cash_collected: f64 = db::query!(
        "SELECT COALESCE(SUM(amount), 0)::float8
         FROM payments
         WHERE cashier_session_id = {session_id}
           AND payment_method = 'cash'"
    )
    .scalar::<f64>()
    .await
    .ok()
    .flatten()
    .unwrap_or(0.0);

    // Cash handed back to customers during this shift leaves the drawer, so it must reduce the
    // expected amount. Without this every shift with a refund closes with a fake shortfall.
    let cash_refunded: f64 = db::query!(
        "SELECT COALESCE(SUM(amount), 0)::float8
         FROM refunds
         WHERE cashier_session_id = {session_id}
           AND payment_method = 'cash'
           AND status IN ('approved', 'processing', 'completed')"
    )
    .scalar::<f64>()
    .await
    .ok()
    .flatten()
    .unwrap_or(0.0);

    let expected_f = d2f(&sess.opening_cash) + cash_collected - cash_refunded;
    let actual_f = d2f(&actual_cash);
    let variance_f = actual_f - expected_f;

    let expected_dec = Decimal::from_str(&format!("{expected_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
    let variance_dec = Decimal::from_str(&format!("{variance_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
    let now = Timestamp::now();
    let clean_reason = variance_reason.filter(|r| !r.trim().is_empty());

    db::query!(
        "UPDATE cashier_sessions
         SET closed_at = {now},
             expected_cash = {expected_dec},
             actual_cash = {actual_cash},
             variance_amount = {variance_dec},
             variance_reason = {clean_reason},
             status = 'closed'
         WHERE id = {session_id}"
    )
    .update()
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(branch_id),
        actor_id: Some(cashier_id),
        action: "cashier_session.closed".to_string(),
        resource_type: "cashier_session".to_string(),
        resource_id: Some(session_id),
        request_id: None,
        before_data: None,
        after_data: None,
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

pub struct PosInvoiceLineInput {
    pub item_type: String,
    pub source_id: Uuid,
    pub description: String,
    pub qty: i32,
    /// Manual per-line discount requested by the cashier. Zero when absent.
    pub discount_amount: Option<Decimal>,
    /// Why the cashier granted a manual discount. Optional because the approval policy that would
    /// make it mandatory is still an open decision (D10); recorded whenever it is supplied so the
    /// audit trail exists as soon as the policy lands.
    pub discount_reason: Option<String>,
}

/// Price snapshot resolved on the server from the master record. `line_total` is
/// `unit_price × qty` computed with `Decimal`, never through `f64`.
#[derive(Clone)]
struct PricedLine {
    item_type: String,
    source_id: Uuid,
    description: String,
    qty: i32,
    unit_price: Decimal,
    discount_amount: Decimal,
    line_total: Decimal,
    net_total: Decimal,
    /// The promotion that produced the discount, when it beat the cashier's manual discount.
    promotion_item_id: Option<Uuid>,
    promotion_name: Option<String>,
    /// The cashier's stated reason, kept only when the manual discount was the one applied. A
    /// promotion explains itself; a reason typed next to a promotion that won would be misleading.
    discount_reason: Option<String>,
}

/// Collects the cashier's manual-discount reasons into a single invoice-level note.
///
/// The reason lives on the line the cashier typed it against, but the invoice header is what an
/// auditor opens first. Lines whose discount came from a promotion have no reason (the promotion
/// names itself), so only manual discounts contribute here.
fn manual_discount_reason(priced: &[PricedLine]) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for line in priced {
        let Some(reason) = line.discount_reason.as_deref() else {
            continue;
        };
        if line.discount_amount <= Decimal::from(0) {
            continue;
        }
        parts.push(format!("{}: {reason}", line.description));
    }
    if parts.is_empty() {
        return None;
    }
    let joined = parts.join("; ");
    // The column is free text; keep it bounded so a long note cannot bloat the row.
    Some(if joined.chars().count() > 1000 {
        joined.chars().take(1000).collect()
    } else {
        joined
    })
}

fn qty_decimal(qty: i32) -> Decimal {
    Decimal::from(qty)
}

/// Resolves each invoice line against its master record. `pharmacy` and `product` lines use the
/// product's current sell price; `treatment` (and consultation) lines use the treatment base price.
/// Unknown sources are rejected instead of trusting a client-supplied price.
async fn resolve_priced_lines(
    company_id: Uuid,
    branch_id: Uuid,
    items: &[PosInvoiceLineInput],
) -> laravel::Result<Vec<PricedLine>> {
    let mut resolved = Vec::with_capacity(items.len());
    // Loaded once per checkout, not per line: a cart of 20 items should not run 20 identical
    // promotion queries.
    let promotions = active_promotion_rules(company_id).await?;

    for line in items {
        if line.qty <= 0 {
            return Err(laravel::abort(422));
        }

        let unit_price = match line.item_type.as_str() {
            "pharmacy" | "product" => {
                let price: Option<Decimal> = db::query!(
                    "SELECT sell_price FROM products
                     WHERE id = {line.source_id}
                       AND company_id = {company_id}
                       AND is_active = TRUE
                       AND deleted_at IS NULL"
                )
                .scalar()
                .await?;
                price.ok_or_else(|| laravel::abort(404))?
            }
            "treatment" => {
                let price: Option<Decimal> = db::query!(
                    "SELECT base_price FROM treatments
                     WHERE id = {line.source_id}
                       AND company_id = {company_id}
                       AND is_active = TRUE
                       AND deleted_at IS NULL"
                )
                .scalar()
                .await?;
                price.ok_or_else(|| laravel::abort(404))?
            }
            _ => return Err(laravel::abort(422)),
        };

        let _ = branch_id;
        let line_total = unit_price.clone() * qty_decimal(line.qty);
        // A discount can never turn a line negative.
        let manual_discount = line
            .discount_amount
            .clone()
            .unwrap_or_else(|| Decimal::from(0))
            .clamp(Decimal::from(0), line_total.clone());

        // The cashier's manual discount and an active promotion are alternatives, not additions:
        // stacking them could discount a line twice for the same reason. The larger one wins.
        let (discount, promotion) = resolve_discount(
            &promotions,
            &line.item_type,
            line.source_id,
            &line_total,
            &manual_discount,
        );

        let net_total = line_total.clone() - discount.clone();
        resolved.push(PricedLine {
            item_type: line.item_type.clone(),
            source_id: line.source_id,
            description: line.description.clone(),
            qty: line.qty,
            unit_price,
            discount_amount: discount,
            line_total,
            net_total,
            discount_reason: if promotion.is_none() {
                line.discount_reason
                    .as_deref()
                    .map(str::trim)
                    .filter(|r| !r.is_empty())
                    .map(str::to_string)
            } else {
                None
            },
            promotion_item_id: promotion.as_ref().map(|p| p.promotion_item_id),
            promotion_name: promotion.map(|p| p.promotion_name),
        });
    }

    Ok(resolved)
}

async fn validate_pos_invoice_stock(items: &[PosInvoiceLineInput]) -> laravel::Result<()> {
    let mut requested_by_product: HashMap<Uuid, i32> = HashMap::new();
    for line in items {
        if line.item_type == "pharmacy" {
            *requested_by_product.entry(line.source_id).or_insert(0) += line.qty;
        }
    }
    if requested_by_product.is_empty() {
        return Ok(());
    }

    let product_ids: Vec<Uuid> = requested_by_product.keys().copied().collect();
    let stocks = ProductStock::query()
        .filter(ProductStock::product_id.is_in(product_ids))
        .get()
        .await?;

    let mut avail_by_product: HashMap<Uuid, i32> = HashMap::new();
    for st in stocks {
        let avail = (st.on_hand_qty - st.reserved_qty - st.quarantined_qty).max(0);
        *avail_by_product.entry(st.product_id).or_insert(0) += avail;
    }

    for (pid, req_qty) in requested_by_product {
        let avail = *avail_by_product.get(&pid).unwrap_or(&0);
        if req_qty > avail {
            return Err(laravel::abort(422));
        }
    }
    Ok(())
}

pub async fn create_pos_invoice(
    branch_id: Uuid,
    cashier_id: Uuid,
    patient_id: Option<Uuid>,
    items: Vec<PosInvoiceLineInput>,
) -> laravel::Result<Invoice> {
    if items.is_empty() {
        return Err(laravel::abort(422));
    }
    validate_pos_invoice_stock(&items).await?;

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let priced = resolve_priced_lines(branch.company_id, branch.id, &items).await?;
    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());

    let invoice_number = next_document_number(
        branch.company_id,
        branch.id,
        &branch.code,
        DocumentType::Invoice,
        period_year,
        period_month,
    )
    .await?;

    // Computed outside the transaction so the same text can go into both the invoice header and
    // the audit entry: a discount with no reason on the audit trail is what the finding was about.
    let invoice_discount_reason = manual_discount_reason(&priced);

    let invoice = db::transaction(async |_tx| {
        let subtotal = priced
            .iter()
            .fold(Decimal::from(0), |acc, line| acc + line.line_total.clone());
        let discount_total = priced
            .iter()
            .fold(Decimal::from(0), |acc, line| acc + line.discount_amount.clone());
        let discount_reason = invoice_discount_reason.clone();

        let inv = create!(Invoice {
            company_id: branch.company_id,
            branch_id: branch.id,
            patient_id,
            visit_id: None,
            invoice_number,
            subtotal: subtotal.clone(),
            discount_total: discount_total.clone(),
            grand_total: subtotal - discount_total,
            status: InvoiceStatus::Issued.as_str().to_string(),
            discount_reason,
            discount_approved_by: None,
            issued_by: Some(cashier_id),
            issued_at: Timestamp::now(),
        })
        .await?;

        for line in priced {
            create!(InvoiceItem {
                invoice_id: inv.id,
                item_type: line.item_type,
                source_id: line.source_id,
                description: line.description,
                qty: line.qty,
                unit_price: line.unit_price,
                discount_amount: line.discount_amount,
                line_total: line.net_total,
                promotion_item_id: line.promotion_item_id,
                promotion_name: line.promotion_name,
            })
            .await?;
        }

        Ok(inv)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(branch.company_id),
        branch_id: Some(branch_id),
        actor_id: Some(cashier_id),
        action: "pos.invoice.created".to_string(),
        resource_type: "invoice".to_string(),
        resource_id: Some(invoice.id),
        request_id: None,
        before_data: None,
        after_data: None,
        ip_address: None,
        user_agent: None,
        reason: invoice_discount_reason,
    })
    .await;

    Ok(invoice)
}

pub async fn update_pos_invoice(
    invoice_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    items: Vec<PosInvoiceLineInput>,
) -> laravel::Result<Invoice> {
    if items.is_empty() {
        return Err(laravel::abort(422));
    }
    validate_pos_invoice_stock(&items).await?;

    let company_id: Option<Uuid> =
        db::query!("SELECT company_id FROM invoices WHERE id = {invoice_id} AND branch_id = {branch_id} LIMIT 1")
            .scalar()
            .await?;
    let company_id = company_id.ok_or_else(|| laravel::abort(404))?;
    let priced = resolve_priced_lines(company_id, branch_id, &items).await?;

    let updated = db::transaction(async |tx| {
        let _locked: Option<Uuid> = db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar()
            .await?;

        let inv = Invoice::query()
            .filter(Invoice::id.eq(invoice_id) & Invoice::branch_id.eq(branch_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        // An invoice may only be repriced while nothing has been collected against it. Stating the
        // allowed statuses positively keeps this correct even if `paid_amount` handling changes
        // later: a refunded or voided invoice can never become editable again.
        let editable = matches!(inv.status.as_str(), "draft" | "issued") && inv.paid_amount == Decimal::from(0);
        if !editable {
            return Err(laravel::abort(409));
        }

        db::query!(tx, "DELETE FROM invoice_items WHERE invoice_id = {invoice_id}")
            .update()
            .await?;

        let mut subtotal = Decimal::from(0);
        let mut discount_total = Decimal::from(0);
        for line in &priced {
            subtotal += line.line_total.clone();
            discount_total += line.discount_amount.clone();
            create!(InvoiceItem {
                invoice_id: inv.id,
                item_type: line.item_type.clone(),
                source_id: line.source_id,
                description: line.description.clone(),
                qty: line.qty,
                unit_price: line.unit_price.clone(),
                discount_amount: line.discount_amount.clone(),
                line_total: line.net_total.clone(),
                promotion_item_id: line.promotion_item_id,
                promotion_name: line.promotion_name.clone(),
            })
            .await?;
        }

        let net = subtotal.clone() - discount_total.clone() + inv.tax_total.clone();
        let grand_total = if net < Decimal::from(0) { Decimal::from(0) } else { net };
        let now = Timestamp::now();
        // Re-derive the reason from the lines that are actually on the invoice now. Leaving the old
        // note would describe a discount the cashier has since changed.
        let discount_reason = manual_discount_reason(&priced);

        db::query!(
            tx,
            "UPDATE invoices
             SET subtotal = {subtotal},
                 discount_total = {discount_total},
                 grand_total = {grand_total},
                 discount_reason = {discount_reason},
                 updated_at = {now}
             WHERE id = {invoice_id}"
        )
        .update()
        .await?;

        Invoice::query()
            .filter(Invoice::id.eq(invoice_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(updated.company_id),
        branch_id: Some(branch_id),
        actor_id: Some(actor_id),
        action: "pos.invoice.updated".to_string(),
        resource_type: "invoice".to_string(),
        resource_id: Some(updated.id),
        request_id: None,
        before_data: None,
        after_data: None,
        ip_address: None,
        user_agent: None,
        // The invoice row keeps only the latest reason, so the audit log is what preserves the
        // justification for each version. Without this, an edited discount erases the original.
        reason: updated.discount_reason.clone(),
    })
    .await;

    Ok(updated)
}

pub async fn void_pos_invoice(invoice_id: Uuid, branch_id: Uuid, actor_id: Uuid) -> laravel::Result<()> {
    let inv = Invoice::query()
        .filter(Invoice::id.eq(invoice_id) & Invoice::branch_id.eq(branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if inv.status == InvoiceStatus::Paid.as_str() || inv.paid_amount > Decimal::from(0) {
        return Err(laravel::abort(409));
    }

    let voided = InvoiceStatus::Voided.as_str();
    let now = Timestamp::now();
    db::transaction(async |tx| {
        db::query!(
            tx,
            "UPDATE invoices SET status = {voided}, updated_at = {now} WHERE id = {invoice_id}"
        )
        .update()
        .await?;
        // Commissions tied to this invoice are reversed, never deleted.
        crate::actions::treatments::reverse_commissions_for_invoice(tx, invoice_id).await?;
        Ok(())
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(inv.company_id),
        branch_id: Some(branch_id),
        actor_id: Some(actor_id),
        action: "pos.invoice.voided".to_string(),
        resource_type: "invoice".to_string(),
        resource_id: Some(inv.id),
        request_id: None,
        before_data: None,
        after_data: None,
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

#[derive(Debug, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PosReportRow {
    pub id: Uuid,
    pub invoice_number: String,
    pub patient_name: String,
    pub issued_at: Timestamp,
    pub grand_total: f64,
    pub discount_total: f64,
    /// Why a manual discount was granted; `None` when the discount came from a promotion.
    pub discount_reason: Option<String>,
    pub tax_total: f64,
    pub paid_amount: f64,
    pub status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosReportPageData {
    pub rows: Vec<PosReportRow>,
    pub page: i64,
    pub per_page: i64,
    pub has_more: bool,
    pub estimated_total: i64,
}

pub(crate) fn pos_report_rows(
    branch_id: Option<Uuid>,
    report_key: &str,
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> laravel::Result<db::Builder> {
    let mut query = db::table("invoices")
        .left_join("patients", db::col("patients.id").eq(db::col("invoices.patient_id")))
        .select([
            "invoices.id",
            "invoices.invoice_number",
            "invoices.issued_at",
            "invoices.status",
        ])
        .add_select([
            db::raw!("COALESCE(patients.name, 'Pelanggan Langsung (Walk-in)')").alias("patient_name"),
            db::raw!("invoices.grand_total::float8").alias("grand_total"),
            db::raw!("invoices.discount_total::float8").alias("discount_total"),
            db::raw!("invoices.discount_reason").alias("discount_reason"),
            db::raw!("invoices.tax_total::float8").alias("tax_total"),
            db::raw!("invoices.paid_amount::float8").alias("paid_amount"),
        ]);
    if let Some(branch_id) = branch_id {
        query = query.filter(db::col("invoices.branch_id").eq(branch_id));
    }
    query = match report_key {
        "report-discount" => query.filter(db::raw!("invoices.discount_total > 0")),
        "report-cancel" => query.filter(db::raw!("invoices.status IN ('voided', 'refunded')")),
        _ => query,
    };

    let midnight = |date: Date| {
        date.in_tz("Asia/Jakarta")
            .map(|zoned| Offset::UTC.to_datetime(zoned.timestamp()))
            .map_err(|_| laravel::abort(422))
    };
    if let Some(start) = start_date.map(str::trim).filter(|value| !value.is_empty()) {
        let date = start.parse::<Date>().map_err(|_| laravel::abort(422))?;
        query = query.filter(db::col("invoices.issued_at").ge(midnight(date)?));
    }
    if let Some(end) = end_date.map(str::trim).filter(|value| !value.is_empty()) {
        let date = end.parse::<Date>().map_err(|_| laravel::abort(422))?;
        let next_day = date.tomorrow().map_err(|_| laravel::abort(422))?;
        query = query.filter(db::col("invoices.issued_at").lt(midnight(next_day)?));
    }
    Ok(query)
}

pub async fn query_pos_report_data(
    branch_id: Option<Uuid>,
    report_key: &str,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: i64,
    per_page: i64,
    dir: Option<&str>,
) -> laravel::Result<PosReportPageData> {
    let page = page.max(1);
    let per_page = per_page.clamp(1, 50_000);
    let is_last_scan = dir == Some("asc");
    let offset = (page - 1).saturating_mul(per_page);

    let query = pos_report_rows(branch_id, report_key, start_date, end_date)?;
    let issued_at = db::col("invoices.issued_at");
    let id = db::col("invoices.id");
    let query = if is_last_scan {
        query.order_by(issued_at.asc()).order_by(id.asc())
    } else {
        query.order_by(issued_at.desc()).order_by(id.desc())
    };
    let mut rows = query
        .limit((per_page + 1) as u64)
        .offset(offset as u64)
        .get::<PosReportRow>()
        .await?;
    let has_more = rows.len() as i64 > per_page;
    rows.truncate(per_page as usize);
    if is_last_scan {
        rows.reverse();
    }

    let estimated_total: i64 =
        db::query!("SELECT GREATEST(COALESCE(reltuples::bigint, 0), 0) FROM pg_class WHERE relname = 'invoices'")
            .scalar()
            .await
            .unwrap_or(Some(0))
            .unwrap_or(0)
            .max(rows.len() as i64);

    Ok(PosReportPageData {
        rows,
        page,
        per_page,
        has_more,
        estimated_total,
    })
}
