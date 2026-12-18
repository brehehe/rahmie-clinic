use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date, tz::Offset};
use serde::{Deserialize, Serialize};

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::clinical::{VisitBillingSummary, list_visit_billing_summaries};
use crate::actions::document_sequences::next_document_number_in_tx;
use crate::models::{Branch, CashierSession, Deposit, Invoice, InvoiceItem, InvoiceStatus, Patient};
use crate::support::document_number::DocumentType;
use crate::support::promotions::{
    active_member_discount_rules, active_promotion_rules, resolve_discount, resolve_member_discount,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosInvoiceItemRow {
    pub id: String,
    pub source_id: Uuid,
    pub compound_quantity_limit: Option<i32>,
    pub prescribed_quantity: Option<i32>,
    pub invoice_number: String,
    pub pharmacy_order_id: Option<Uuid>,
    pub catalog_product_id: Option<Uuid>,
    pub requires_prescription: bool,
    pub item_type: String,
    pub description: String,
    pub qty: i32,
    pub unit_price: f64,
    pub discount_amount: f64,
    pub discount_label: Option<String>,
    pub line_total: f64,
    pub is_compounded: bool,
    pub detail_subtitle: Option<String>,
    pub billing_note: Option<String>,
    pub prescription_item: Option<PosPrescriptionItemSummary>,
    pub ingredient_plan: Option<crate::actions::pharmacy::CompoundIngredientPlan>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosPharmacyOrderEdit {
    pub id: Uuid,
    pub bill_number: String,
    pub sale_type: String,
    pub editable: bool,
    pub prescription_confirmed: bool,
    #[serde(skip)]
    pub customer_name: Option<String>,
    #[serde(skip)]
    pub customer_phone: Option<String>,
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
    pub remaining_qty: i32,
    pub planned_for_visit: bool,
    pub planned_qty: Option<i32>,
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
    pub unit_price: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosRewardOption {
    pub balance: f64,
    pub max_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PosInvoiceRow {
    pub id: String,
    pub poli_name: Option<String>,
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
    pub items_editable: bool,
    pub status: String,
    pub issued_at: String,
    pub items: Vec<PosInvoiceItemRow>,
    pub related_invoice_items: Vec<PosInvoiceItemRow>,
    pub pharmacy_orders: Vec<PosPharmacyOrderEdit>,
    pub visit_billing: Option<VisitBillingSummary>,
    pub payments: Vec<PosPaymentRow>,
    pub deposits: Vec<PosDepositOption>,
    pub reward: Option<PosRewardOption>,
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
    pub cash_refunded: f64,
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
    pub billing_polis: Vec<String>,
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
    branch_id: Uuid,
    poli_name: Option<String>,
    company_id: Uuid,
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

#[laravel::query]
#[derive(Default)]
pub struct PosFilters {
    #[validate(max_length(255))]
    pub search: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    #[validate(max_length(255))]
    pub poli: Option<String>,
    pub source: Option<String>,
    pub page: Option<i64>,
}

fn billing_poli() -> db::Expr {
    use crate::actions::visits_queue::default_poli_for_purpose;

    let doctor = default_poli_for_purpose("doctor");
    let treatment = default_poli_for_purpose("treatment");
    let pharmacy = default_poli_for_purpose("pharmacy");
    let general = default_poli_for_purpose("");
    db::raw!(
        "CASE WHEN visits.id IS NOT NULL THEN COALESCE(NULLIF(BTRIM(visits.poli_name), ''),
            CASE visits.purpose WHEN 'doctor' THEN {doctor} WHEN 'treatment' THEN {treatment}
                WHEN 'pharmacy' THEN {pharmacy} ELSE {general} END)
         END"
    )
    .into()
}

fn pos_utc_midnight(date: Date) -> laravel::Result<laravel::time::civil::DateTime> {
    date.in_tz("Asia/Jakarta")
        .map(|zoned| Offset::UTC.to_datetime(zoned.timestamp()))
        .map_err(|_| laravel::abort(422))
}

pub async fn get_pos_workspace_data(
    branch_id: Option<Uuid>,
    cashier_id: Uuid,
    filters: &PosFilters,
) -> laravel::Result<PosWorkspaceData> {
    let page = filters.page.unwrap_or(1).max(1);
    let per_page: i64 = 25;
    let offset = (page - 1).saturating_mul(per_page);
    let fetch_limit = per_page + 1;

    let (company_id, branch_name) = if let Some(bid) = branch_id {
        let branch = Branch::query()
            .filter(Branch::id.eq(bid) & Branch::deleted_at.is_null())
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        (branch.company_id, format!("{} — {}", branch.code, branch.name))
    } else {
        let company_id = crate::models::User::find_or_fail(cashier_id)
            .await?
            .company_id
            .ok_or_else(|| laravel::abort(403))?;
        (company_id, "Semua Cabang".to_string())
    };

    let mut query = db::table("invoices")
        .left_join(
            "visits",
            db::col("visits.id").eq(db::col("invoices.visit_id"))
                & db::col("visits.company_id").eq(db::col("invoices.company_id"))
                & db::col("visits.branch_id").eq(db::col("invoices.branch_id")),
        )
        .select([
            "invoices.id",
            "invoices.company_id",
            "invoices.branch_id",
            "invoices.invoice_number",
            "invoices.patient_id",
            "invoices.visit_id",
            "invoices.subtotal",
            "invoices.discount_total",
            "invoices.discount_reason",
            "invoices.tax_total",
            "invoices.grand_total",
            "invoices.paid_amount",
            "invoices.status",
            "invoices.issued_at",
        ])
        .add_select([billing_poli().alias("poli_name")])
        .filter(db::col("invoices.company_id").eq(company_id));
    let mut poli_options = db::table("visits").filter(db::col("visits.company_id").eq(company_id));
    if let Some(bid) = branch_id {
        query = query.filter(db::col("invoices.branch_id").eq(bid));
        poli_options = poli_options.filter(db::col("visits.branch_id").eq(bid));
    }

    if let Some(status) = filters
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
    {
        query = query.filter(db::col("invoices.status").eq(status));
    }
    if let Some(start) = filters.start_date {
        query = query.filter(db::col("invoices.issued_at").ge(pos_utc_midnight(start)?));
    }
    if let Some(end) = filters.end_date {
        let following_day = end.tomorrow().map_err(|_| laravel::abort(422))?;
        query = query.filter(db::col("invoices.issued_at").lt(pos_utc_midnight(following_day)?));
    }
    if let Some(poli) = filters.poli.as_deref().map(str::trim).filter(|poli| !poli.is_empty()) {
        query = query.filter(billing_poli().eq(poli));
    }
    query = match filters.source.as_deref() {
        Some("visit") => query.filter(db::col("invoices.visit_id").is_not_null()),
        Some("no_visit") => query.filter(db::col("invoices.visit_id").is_null()),
        _ => query,
    };
    if let Some(search) = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let patients = db::table("patients").select(["id"]).filter(
            Patient::company_id.eq(company_id)
                & Patient::deleted_at.is_null()
                & (db::col("name").contains(search) | db::col("patient_code").contains(search)),
        );
        query = query.filter(
            db::col("invoices.invoice_number").contains(search) | db::col("invoices.patient_id").is_in(patients),
        );
    }

    let (all_invoices, billing_polis) = tokio::try_join!(
        query
            .order_by(db::col("invoices.created_at").desc())
            .order_by(db::col("invoices.id").desc())
            .limit(fetch_limit as u64)
            .offset(offset as u64)
            .get::<PosWorkspaceInvoice>(),
        poli_options
            .select([billing_poli().alias("poli_name")])
            .distinct()
            .order_by(db::col("poli_name").asc())
            .get::<String>(),
    )?;
    let mut all_invoices = all_invoices;
    let has_more = all_invoices.len() as i64 > per_page;
    all_invoices.truncate(per_page as usize);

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
        billing_by_visit_res,
        planned_deposits_by_visit,
    ) = tokio::join!(
        async {
            let mut map: HashMap<Uuid, Patient> = HashMap::new();
            if !patient_ids.is_empty() {
                for p in Patient::query()
                    .filter(Patient::company_id.eq(company_id) & Patient::id.is_in(patient_ids.clone()))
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
            let mut visit_items: HashMap<Uuid, Vec<(Uuid, PosInvoiceItemRow)>> = HashMap::new();
            let mut pharmacy_orders: HashMap<Uuid, Vec<PosPharmacyOrderEdit>> = HashMap::new();
            if !invoice_ids.is_empty() {
                let rows = db::query!(
                    "SELECT ii.id::text AS id, ii.source_id, ii.billing_note,
                            poi.ingredient_plan::text AS ingredient_plan, poi.ingredient_approved_by IS NOT NULL AS ingredient_approved,
                            CASE WHEN poi.prescription_item_id IS NOT NULL THEN pri.qty END AS compound_quantity_limit,
                            CASE WHEN poi.product_id IS NOT NULL THEN pri.qty END AS prescribed_quantity,
                            ii.invoice_id,
                            inv.invoice_number, inv.visit_id, inv.status AS invoice_status,
                            po.id AS pharmacy_order_id, po.bill_number AS pharmacy_bill_number, po.sale_type,
                            (po.prescription_id IS NULL OR po.prescription_verified_by IS NOT NULL) AS prescription_confirmed,
                            COALESCE(poi.product_id, catalog.id) AS catalog_product_id,
                            COALESCE(catalog.requires_prescription, FALSE) AS requires_prescription,
                            COALESCE(po.handover_status = 'waiting_payment' AND inv.status = 'issued'
                                AND inv.paid_amount = 0, FALSE) AS pharmacy_order_editable,
                            ii.item_type,
                            po.customer_name AS pharmacy_customer_name,
                            po.customer_phone AS pharmacy_customer_phone,
                            ii.description,
                            ii.qty,
                            COALESCE(ii.unit_price, 0)::float8 AS unit_price,
                            COALESCE(ii.discount_amount, 0)::float8 AS discount_amount, ii.promotion_name AS discount_label,
                            COALESCE(ii.line_total, 0)::float8 AS line_total,
                            tord.order_number AS trt_order_number,
                            toi.instructions AS trt_instructions,
                            exec_u.name AS trt_executor_name,
                            pri.id::text AS rx_id, pri.product_name_snapshot AS rx_product_name,
                            pri.qty AS rx_qty, pri.notes AS rx_item_notes,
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
                     JOIN invoices inv ON inv.id = ii.invoice_id
                     LEFT JOIN treatment_order_items toi
                            ON ii.item_type = 'treatment' AND toi.id = ii.source_id
                     LEFT JOIN treatment_orders tord
                            ON tord.id = toi.treatment_order_id
                     LEFT JOIN users exec_u
                            ON exec_u.id = toi.assigned_executor_id
                     LEFT JOIN pharmacy_order_items poi
                            ON ii.item_type = 'pharmacy' AND poi.id = ii.source_id
                     LEFT JOIN pharmacy_orders po
                            ON po.id = poi.pharmacy_order_id AND po.branch_id = inv.branch_id
                     LEFT JOIN products catalog ON catalog.id = CASE
                        WHEN poi.id IS NOT NULL THEN poi.product_id
                        WHEN ii.item_type IN ('product', 'pharmacy') THEN ii.source_id
                     END AND catalog.company_id = inv.company_id
                     LEFT JOIN LATERAL (
                         SELECT matched.*
                         FROM (
                             SELECT pi.*, COUNT(*) OVER () AS match_count
                             FROM prescription_items pi
                             WHERE pi.prescription_id = po.prescription_id
                               AND (
                                   pi.id = poi.prescription_item_id
                                   OR (poi.product_id IS NOT NULL AND NOT pi.is_compounded AND pi.product_id = poi.product_id)
                               )
                         ) matched
                         WHERE matched.match_count = 1
                     ) pri ON TRUE
                     WHERE ii.invoice_id IN ({...invoice_ids})
                        OR (
                            inv.status IN ('issued', 'partially_paid', 'paid') AND EXISTS (
                                SELECT 1 FROM invoices current_invoice
                                WHERE current_invoice.id IN ({...invoice_ids})
                                  AND current_invoice.visit_id = inv.visit_id
                                  AND current_invoice.company_id = inv.company_id
                                  AND current_invoice.branch_id = inv.branch_id
                            )
                        )
                     ORDER BY CASE
                                WHEN ii.item_type = 'treatment' THEN 0
                                WHEN ii.item_type = 'pharmacy' AND COALESCE(pri.is_compounded, FALSE) = FALSE THEN 1
                                WHEN ii.item_type = 'pharmacy' AND COALESCE(pri.is_compounded, FALSE) = TRUE THEN 2
                                ELSE 3
                              END ASC,
                              ii.id ASC"
                )
                .select()
                .await?;

                for row in rows {
                    let Ok(inv_id) = row.try_get::<Uuid>("invoice_id") else {
                        continue;
                    };
                    if let Some(id) = row.try_get::<Option<Uuid>>("pharmacy_order_id")? {
                        let orders = pharmacy_orders.entry(inv_id).or_default();
                        if !orders.iter().any(|order| order.id == id) {
                            orders.push(PosPharmacyOrderEdit {
                                id,
                                bill_number: row.try_get("pharmacy_bill_number")?,
                                sale_type: row.try_get("sale_type")?,
                                editable: row.try_get("pharmacy_order_editable")?,
                                prescription_confirmed: row.try_get("prescription_confirmed")?,
                                customer_name: row
                                    .try_get::<Option<String>>("pharmacy_customer_name")
                                    .ok()
                                    .flatten()
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty()),
                                customer_phone: row
                                    .try_get::<Option<String>>("pharmacy_customer_phone")
                                    .ok()
                                    .flatten()
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty()),
                            });
                        }
                    }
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

                    let prescription_item = if let Some(id) = row.try_get::<Option<String>>("rx_id")? {
                        let raw_ingredients: Option<String> = row.try_get("rx_ingredients_json")?;
                        Some(PosPrescriptionItemSummary {
                            id,
                            product_name: row.try_get("rx_product_name")?,
                            qty: row.try_get("rx_qty")?,
                            dosage_instruction: row
                                .try_get::<Option<String>>("rx_dosage_instruction")?
                                .unwrap_or_default(),
                            notes: row.try_get("rx_item_notes")?,
                            is_compounded,
                            racikan_group: row.try_get("rx_racikan_group")?,
                            dosage_form: row.try_get("rx_dosage_form")?,
                            dose_per_unit: row.try_get("rx_dose_per_unit")?,
                            frequency: row.try_get("rx_frequency")?,
                            route: row.try_get("rx_route")?,
                            duration_days: row.try_get("rx_duration_days")?,
                            ingredients: raw_ingredients
                                .as_deref()
                                .and_then(|json| serde_json::from_str(json).ok())
                                .unwrap_or_default(),
                        })
                    } else {
                        None
                    };

                    let ingredient_plan = if let Some(plan) = row.try_get::<Option<String>>("ingredient_plan")? {
                        Some(crate::actions::pharmacy::CompoundIngredientPlan {
                            ingredients: serde_json::from_str(&plan)
                                .map_err(|err| laravel::Error::msg(err.to_string()))?,
                            approved: row.try_get("ingredient_approved")?,
                        })
                    } else {
                        None
                    };
                    let item = PosInvoiceItemRow {
                        id: row.try_get("id").unwrap_or_default(),
                        source_id: row.try_get("source_id")?,
                        compound_quantity_limit: row.try_get("compound_quantity_limit")?,
                        prescribed_quantity: row.try_get("prescribed_quantity")?,
                        invoice_number: row.try_get("invoice_number")?,
                        pharmacy_order_id: row.try_get("pharmacy_order_id")?,
                        catalog_product_id: row.try_get("catalog_product_id")?,
                        requires_prescription: row.try_get("requires_prescription")?,
                        item_type,
                        description: row.try_get("description").unwrap_or_default(),
                        qty: row.try_get("qty").unwrap_or(1),
                        unit_price: row.try_get("unit_price").unwrap_or(0.0),
                        discount_amount: row.try_get("discount_amount").unwrap_or(0.0),
                        discount_label: row.try_get("discount_label").ok().flatten(),
                        line_total: row.try_get("line_total").unwrap_or(0.0),
                        is_compounded,
                        detail_subtitle,
                        billing_note: row.try_get("billing_note")?,
                        prescription_item,
                        ingredient_plan,
                    };
                    let status: String = row.try_get("invoice_status")?;
                    if let Some(visit_id) = row.try_get::<Option<Uuid>>("visit_id")?
                        && matches!(status.as_str(), "issued" | "partially_paid" | "paid")
                    {
                        visit_items.entry(visit_id).or_default().push((inv_id, item.clone()));
                    }
                    map.entry(inv_id).or_default().push(item);
                }
            }
            Ok::<_, laravel::Error>((map, visit_items, pharmacy_orders))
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
            let mut map: HashMap<(Uuid, Uuid), Vec<PosDepositOption>> = HashMap::new();
            if !patient_ids.is_empty() {
                let mut query = Deposit::query().filter(
                    Deposit::company_id.eq(company_id)
                        & Deposit::patient_id.is_in(patient_ids.clone())
                        & Deposit::balance.gt(Decimal::from(0)),
                );
                if let Some(branch_id) = branch_id {
                    query = query.filter(Deposit::branch_id.eq(branch_id));
                }

                for deposit in query
                    .order_by(Deposit::label.asc())
                    .order_by(Deposit::id.asc())
                    .get()
                    .await?
                {
                    map.entry((deposit.branch_id, deposit.patient_id))
                        .or_default()
                        .push(PosDepositOption {
                            id: deposit.id.to_string(),
                            label: deposit.label,
                            service_type: deposit.service_type,
                            balance: d2f(&deposit.balance),
                            remaining_qty: deposit.remaining_qty,
                            planned_for_visit: false,
                            planned_qty: None,
                        });
                }
            }
            Ok::<_, laravel::Error>(map)
        },
        async {
            if let Some(bid) = branch_id
                && let Some(sess) = get_active_cashier_session(bid, cashier_id).await?
            {
                let totals = cashier_session_totals(sess.id).await?;
                return Ok::<_, laravel::Error>(Some(PosSessionInfo {
                    id: sess.id.to_string(),
                    opened_at: sess.opened_at.to_string(),
                    opening_cash: d2f(&sess.opening_cash),
                    cash_collected: d2f(&totals.cash_collected),
                    cash_refunded: d2f(&totals.cash_refunded),
                    non_cash_collected: d2f(&totals.non_cash_collected),
                    expected_cash: d2f(totals.expected_cash(sess.opening_cash)),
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
                     SELECT ps.product_id,
                            SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0))::int4 AS total_stock
                     FROM product_stocks ps
                     JOIN warehouses w ON w.id = ps.warehouse_id
                     LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
                     WHERE w.company_id = {company_id} AND w.is_active AND w.deleted_at IS NULL
                       AND ({branch_id}::uuid IS NULL OR w.branch_id = {branch_id})
                       AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
                     GROUP BY ps.product_id
                 ) ps ON ps.product_id = p.id
                 WHERE p.company_id = {company_id} AND p.is_active = TRUE AND p.deleted_at IS NULL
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
                 WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            Patient::query()
                .filter(Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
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
                     WHERE pr.visit_id IN ({...visit_ids}) AND pr.status NOT IN ('draft', 'cancelled')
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
                            toi.unit_price_snapshot::float8 AS unit_price,
                            COALESCE(toi.subtotal, 0)::float8 AS subtotal
                     FROM treatment_orders tord
                     INNER JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
                     INNER JOIN treatments t ON t.id = toi.treatment_id
                     LEFT JOIN users exec_u ON exec_u.id = toi.assigned_executor_id
                     WHERE tord.visit_id IN ({...visit_ids})
                       AND tord.status NOT IN ('draft', 'cancelled') AND toi.status <> 'cancelled'
                       AND NOT EXISTS (
                           SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
                           WHERE ii.item_type = 'treatment' AND ii.source_id = toi.id
                             AND i.visit_id = tord.visit_id AND i.branch_id = tord.branch_id
                             AND i.company_id = {company_id} AND i.status NOT IN ('draft', 'voided')
                       )
                     ORDER BY tord.created_at ASC, toi.id ASC"
                )
                .select()
                .await?;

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
                        unit_price: row.try_get("unit_price")?,
                    });
                }
            }
            Ok::<_, laravel::Error>(trt_map)
        },
        list_visit_billing_summaries(company_id, branch_id, &visit_ids),
        async {
            let mut map: HashMap<Uuid, HashMap<String, i32>> = HashMap::new();
            if !visit_ids.is_empty() {
                let rows = db::query!(
                    "SELECT visit_id, deposit_id::text AS deposit_id, planned_qty
                     FROM visit_planned_deposits
                     WHERE visit_id IN ({...visit_ids})"
                )
                .select()
                .await
                .unwrap_or_default();
                for row in rows {
                    if let (Ok(vid), Ok(did)) = (row.try_get::<Uuid>("visit_id"), row.try_get::<String>("deposit_id")) {
                        let qty = row.try_get::<i32>("planned_qty").unwrap_or(1).max(1);
                        map.entry(vid).or_default().insert(did, qty);
                    }
                }
            }
            map
        },
    );

    let patient_map = patient_map_res?;
    let (mut items_by_invoice, items_by_visit, mut pharmacy_orders_by_invoice) = items_by_invoice_res?;
    let billing_by_visit = billing_by_visit_res?;
    let treatments_by_visit = treatments_by_visit?;
    let mut payments_by_invoice = payments_by_invoice_res;
    let deposits_by_patient = deposits_by_patient_res?;
    let active_session = active_session_res?;

    let reward_percent = crate::actions::patients::member_reward_redemption_percent();
    let mut reward_used = HashMap::new();
    if reward_percent.is_some() && !invoice_ids.is_empty() {
        let rows = db::query!(
            "SELECT i.id, COALESCE(SUM(a.allocated_amount) FILTER (
                 WHERE p.payment_method = 'reward' AND p.status = 'succeeded'
             ), 0) AS used
             FROM invoices i
             LEFT JOIN payment_allocations a ON a.invoice_id = i.id
             LEFT JOIN payments p ON p.id = a.payment_id
             WHERE i.id IN ({...invoice_ids}) AND i.status IN ('issued', 'partially_paid')
               AND NOT EXISTS (
                   SELECT 1 FROM refunds r WHERE r.invoice_id = i.id AND r.status IN ('approved', 'processing', 'completed')
               )
             GROUP BY i.id"
        )
        .select()
        .await?;
        for row in rows {
            reward_used.insert(row.try_get::<Uuid>("id")?, row.try_get::<Decimal>("used")?);
        }
    }

    let mut invoices = Vec::with_capacity(all_invoices.len());
    for inv in all_invoices {
        let pharmacy_orders = pharmacy_orders_by_invoice.remove(&inv.id).unwrap_or_default();
        let patient = inv.patient_id.and_then(|pid| patient_map.get(&pid));
        let patient_name = patient
            .map(|p| p.name.clone())
            .or_else(|| pharmacy_orders.iter().find_map(|po| po.customer_name.clone()))
            .unwrap_or_else(|| "Pelanggan Langsung (Walk-in)".to_string());
        let patient_code = patient.map(|p| p.patient_code.clone());
        let patient_phone = patient
            .and_then(|p| p.phone.clone())
            .or_else(|| pharmacy_orders.iter().find_map(|po| po.customer_phone.clone()));

        let grand_total = d2f(&inv.grand_total);
        let paid_amount = d2f(&inv.paid_amount);
        let remaining_amount = d2f(&(inv.grand_total.clone() - inv.paid_amount.clone()).max(Decimal::from(0)));
        let reward = reward_percent
            .as_ref()
            .zip(reward_used.remove(&inv.id))
            .zip(patient.filter(|p| p.company_id == inv.company_id && p.deleted_at.is_none()))
            .map(|((percent, used), patient)| PosRewardOption {
                balance: d2f(&patient.reward_balance),
                max_amount: d2f(&crate::actions::patients::reward_redemption_available(
                    &inv.grand_total,
                    &inv.paid_amount,
                    percent,
                    patient.reward_balance.clone(),
                    used,
                )),
            });
        let prescription = inv.visit_id.and_then(|vid| prescriptions_by_visit.get(&vid).cloned());
        let visit_treatments = inv
            .visit_id
            .and_then(|vid| treatments_by_visit.get(&vid).cloned())
            .unwrap_or_default();
        let related_invoice_items = inv
            .visit_id
            .and_then(|vid| items_by_visit.get(&vid))
            .into_iter()
            .flatten()
            .filter(|(invoice_id, _)| *invoice_id != inv.id)
            .map(|(_, item)| item.clone())
            .collect();

        invoices.push(PosInvoiceRow {
            id: inv.id.to_string(),
            invoice_number: inv.invoice_number,
            poli_name: inv.poli_name,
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
            items_editable: inv.visit_id.is_none()
                && pharmacy_orders.is_empty()
                && matches!(inv.status.as_str(), "draft" | "issued")
                && inv.paid_amount == Decimal::from(0),
            status: inv.status,
            issued_at: inv.issued_at.to_string(),
            items: items_by_invoice.remove(&inv.id).unwrap_or_default(),
            related_invoice_items,
            pharmacy_orders,
            visit_billing: inv.visit_id.and_then(|vid| billing_by_visit.get(&vid).cloned()),
            payments: payments_by_invoice.remove(&inv.id).unwrap_or_default(),
            deposits: {
                let planned_ids = inv.visit_id.and_then(|vid| planned_deposits_by_visit.get(&vid));
                let mut list = inv
                    .patient_id
                    .and_then(|pid| deposits_by_patient.get(&(inv.branch_id, pid)).cloned())
                    .unwrap_or_default();
                if let Some(planned_map) = planned_ids {
                    for d in &mut list {
                        if let Some(&qty) = planned_map.get(&d.id) {
                            d.planned_for_visit = true;
                            d.planned_qty = Some(qty);
                        }
                    }
                    list.sort_by_key(|d| !d.planned_for_visit);
                }
                list
            },
            reward,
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
        },
        active_session,
        sessions_history,
        catalog_items,
        patients,
        billing_polis,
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

struct CashierSessionTotals {
    cash_collected: Decimal,
    non_cash_collected: Decimal,
    cash_refunded: Decimal,
}

impl CashierSessionTotals {
    fn expected_cash(&self, opening_cash: Decimal) -> Decimal {
        opening_cash + self.cash_collected.clone() - self.cash_refunded.clone()
    }
}

async fn cashier_session_totals(session_id: Uuid) -> laravel::Result<CashierSessionTotals> {
    let row = db::query!(
        "SELECT
             COALESCE(SUM(amount) FILTER (WHERE payment_method = 'cash'), 0) AS cash_collected,
             COALESCE(SUM(amount) FILTER (WHERE payment_method NOT IN ('cash', 'reward', 'deposit')), 0) AS non_cash_collected,
             (SELECT COALESCE(SUM(amount), 0)
              FROM refunds
              WHERE cashier_session_id = {session_id}
                AND payment_method = 'cash'
                AND status IN ('approved', 'processing', 'completed')) AS cash_refunded
         FROM payments
         WHERE cashier_session_id = {session_id}"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(500))?;

    Ok(CashierSessionTotals {
        cash_collected: row.try_get("cash_collected")?,
        non_cash_collected: row.try_get("non_cash_collected")?,
        cash_refunded: row.try_get("cash_refunded")?,
    })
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

    let totals = cashier_session_totals(session_id).await?;
    let expected_dec = totals.expected_cash(sess.opening_cash);
    let variance_dec = actual_cash.clone() - expected_dec.clone();
    let now = Timestamp::now();
    let clean_reason = variance_reason.filter(|r| !r.trim().is_empty());
    if variance_dec != Decimal::from(0) && clean_reason.is_none() {
        return Err(laravel::abort_with(
            422,
            "Alasan selisih kas wajib diisi saat kas fisik tidak sama dengan kas seharusnya.",
        ));
    }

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
    member_discount_id: Option<Uuid>,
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
    patient_id: Option<Uuid>,
    items: &[PosInvoiceLineInput],
    unit_prices: &[Decimal],
) -> laravel::Result<Vec<PricedLine>> {
    let mut resolved = Vec::with_capacity(items.len());
    // Loaded once per checkout, not per line: a cart of 20 items should not run 20 identical
    // promotion queries.
    let promotions = active_promotion_rules(company_id).await?;

    for (index, line) in items.iter().enumerate() {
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

        let unit_price = unit_prices.get(index).map_or(unit_price, |price| price.round(2));
        if unit_price < Decimal::from(0) {
            return Err(laravel::abort(422));
        }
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
            member_discount_id: None,
            promotion_name: promotion.map(|p| p.promotion_name),
        });
    }

    let subtotal: Decimal = resolved.iter().map(|line| line.line_total.clone()).sum();
    let rules = active_member_discount_rules(company_id, patient_id, &subtotal).await?;
    for line in &mut resolved {
        if let Some((rule, discount)) = resolve_member_discount(
            &rules,
            &line.item_type,
            line.qty,
            &line.line_total,
            &line.discount_amount,
        ) {
            let (id, label) = rule.snapshot();
            line.member_discount_id = Some(id);
            line.promotion_item_id = None;
            line.promotion_name = Some(label);
            line.discount_reason = None;
            line.net_total = line.line_total.clone() - discount.clone();
            line.discount_amount = discount;
        }
    }
    if resolved.iter().any(|line| line.member_discount_id.is_some())
        && resolved.iter().all(|line| line.net_total == Decimal::from(0))
    {
        return Err(laravel::abort(422));
    }

    Ok(resolved)
}

async fn validate_pos_invoice_stock(branch_id: Uuid, items: &[PosInvoiceLineInput]) -> laravel::Result<()> {
    let mut requested_by_product = HashMap::new();
    for line in items {
        if matches!(line.item_type.as_str(), "pharmacy" | "product") && line.qty > 0 {
            *requested_by_product.entry(line.source_id).or_insert(0) += line.qty;
        }
    }
    crate::actions::pharmacy_pos::validate_branch_sale_stock(branch_id, requested_by_product).await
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
    validate_pos_invoice_stock(branch_id, &items).await?;

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if let Some(patient_id) = patient_id {
        crate::actions::patients::require_company_patient(branch.company_id, patient_id).await?;
    }

    let priced = resolve_priced_lines(branch.company_id, patient_id, &items, &[]).await?;
    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());

    // Computed outside the transaction so the same text can go into both the invoice header and
    // the audit entry: a discount with no reason on the audit trail is what the finding was about.
    let invoice_discount_reason = manual_discount_reason(&priced);

    let invoice = db::transaction(async |tx| {
        let invoice_number = next_document_number_in_tx(
            tx,
            branch.company_id,
            branch.id,
            &branch.code,
            DocumentType::Invoice,
            period_year,
            period_month,
        )
        .await?;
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
                member_discount_id: line.member_discount_id,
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

pub async fn include_visit_treatments(invoice: &Invoice, actor_id: Uuid) -> laravel::Result<()> {
    let visit_id = invoice.visit_id.ok_or_else(|| laravel::abort(404))?;
    let invoice_id = invoice.id;
    let branch_id = invoice.branch_id;
    let source_ids = db::transaction(async |tx| {
        crate::actions::clinical::lock_visit(visit_id).await?;
        db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let mut invoice = Invoice::find_or_fail(invoice_id).await?;
        if invoice.status != InvoiceStatus::Issued.as_str() || invoice.paid_amount != Decimal::from(0) {
            return Err(laravel::abort(409));
        }
        let source_ids = db::query!(
            tx,
            "SELECT toi.id FROM treatment_order_items toi
             JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
             WHERE tord.visit_id = {visit_id} AND tord.branch_id = {branch_id}
               AND tord.status NOT IN ('draft', 'cancelled') AND toi.status <> 'cancelled'
               AND NOT EXISTS (
                   SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
                   WHERE ii.item_type = 'treatment' AND ii.source_id = toi.id
                     AND i.visit_id = {visit_id} AND i.branch_id = {branch_id}
                     AND i.status NOT IN ('draft', 'voided')
               ) ORDER BY toi.id"
        )
        .select()
        .await?
        .into_iter()
        .map(|row| row.try_get::<Uuid>("id"))
        .collect::<Result<Vec<_>, _>>()?;
        if !source_ids.is_empty() {
            let items = crate::models::TreatmentOrderItem::query()
                .filter(crate::models::TreatmentOrderItem::id.is_in(source_ids.clone()))
                .get()
                .await?;
            Box::pin(crate::actions::pharmacy_pos::append_visit_treatments(
                &mut invoice,
                items,
                crate::actions::pharmacy_pos::TreatmentBillingPrice::CurrentPromotions,
            ))
            .await?;
        }
        Ok(source_ids)
    })
    .await?;
    if !source_ids.is_empty() {
        let _ = record_audit_log(AuditEntry {
            company_id: Some(invoice.company_id),
            branch_id: Some(branch_id),
            actor_id: Some(actor_id),
            action: "pos.invoice.visit_treatments_included".into(),
            resource_type: "invoice".into(),
            resource_id: Some(invoice_id),
            request_id: None,
            before_data: None,
            after_data: Some(serde_json::json!({ "treatment_item_ids": source_ids })),
            ip_address: None,
            user_agent: None,
            reason: None,
        })
        .await;
    }
    Ok(())
}

pub async fn revise_invoice_line(
    invoice: &Invoice,
    item_id: Option<Uuid>,
    product_id: Option<Uuid>,
    qty: i32,
    unit_price: Decimal,
    description_override: Option<String>,
    billing_detail: Option<Option<String>>,
    preparation: Option<crate::actions::pharmacy::CompoundPreparationChange>,
    actor_id: Uuid,
) -> laravel::Result<()> {
    if qty <= 0 || unit_price < Decimal::from(0) {
        return Err(laravel::abort(422));
    }
    let invoice_id = invoice.id;
    let visit_id = invoice.visit_id;
    let branch_id = invoice.branch_id;
    db::transaction(async |tx| {
        if let Some(visit_id) = visit_id {
            crate::actions::clinical::lock_visit(visit_id).await?;
        }
        db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar::<Uuid>().await?.ok_or_else(|| laravel::abort(404))?;
        let mut invoice = Invoice::find_or_fail(invoice_id).await?;
        if !matches!(invoice.status.as_str(), "issued" | "draft") || invoice.paid_amount != Decimal::from(0) {
            return Err(laravel::abort(409));
        }

        let adding_product = item_id.is_none();
        let existing = if let Some(id) = item_id {
            Some(InvoiceItem::query()
                .filter(InvoiceItem::id.eq(id) & InvoiceItem::invoice_id.eq(invoice_id))
                .first().await?.ok_or_else(|| laravel::abort(404))?)
        } else if let Some(product_id) = product_id {
            InvoiceItem::query()
                .filter(InvoiceItem::invoice_id.eq(invoice_id) & InvoiceItem::source_id.eq(product_id)
                    & InvoiceItem::item_type.eq("product"))
                .first().await?
        } else {
            None
        };
        let qty = if let Some(line) = existing.as_ref().filter(|_| adding_product) {
            if line.unit_price != unit_price {
                return Err(laravel::abort(409));
            }
            line.qty.checked_add(qty).ok_or_else(|| laravel::abort(422))?
        } else {
            qty
        };
        let item_id = existing.as_ref().map(|line| line.id);
        let fixed_pharmacy_item = if let Some(item) = existing.as_ref().filter(|item| item.item_type == "pharmacy") {
            db::query!(
                tx,
                "SELECT pi.id IS NOT NULL AS can_change_qty,
                        poi.ingredient_plan IS NOT NULL AS has_plan, poi.product_id, po.id AS order_id
                 FROM pharmacy_order_items poi
                 JOIN pharmacy_orders po ON po.id = poi.pharmacy_order_id
                 LEFT JOIN prescription_items pi ON pi.id = poi.prescription_item_id
                     AND pi.prescription_id = po.prescription_id AND pi.is_compounded
                 WHERE poi.id = {item.source_id}
                   AND po.branch_id = {branch_id} AND po.handover_status = 'waiting_payment'
                 FOR UPDATE OF po"
            ).select().await?.into_iter().next()
        } else {
            None
        };
        if preparation.is_some() && existing.as_ref().is_none_or(|line| line.unit_price != unit_price) {
            return Err(laravel::abort(409));
        }
        if preparation.is_none() && fixed_pharmacy_item.is_some()
            && existing.as_ref().is_some_and(|line| line.qty != qty) {
            return Err(laravel::abort(403));
        }
        let unit_price = unit_price.clone().round(2);
        let (source_id, item_type, description, treatment_order_id) =
            if let Some(item) = existing.as_ref().filter(|item| item.item_type == "treatment") {
                if product_id.is_some() {
                    return Err(laravel::abort(422));
                }
                let order_item = db::query!(
                    tx,
                    "SELECT toi.treatment_order_id, toi.qty, toi.status, tord.status AS order_status
                     FROM treatment_order_items toi JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                     WHERE toi.id = {item.source_id} AND tord.visit_id = {visit_id}::uuid AND tord.branch_id = {branch_id}"
                ).select().await?.into_iter().next();
                let treatment_order_id = if let Some(row) = order_item {
                    let status: String = row.try_get("status")?;
                    let order_status: String = row.try_get("order_status")?;
                    if matches!(status.as_str(), "ordered" | "pending") && matches!(order_status.as_str(), "ordered" | "pending") {
                        let current_qty: i32 = row.try_get("qty")?;
                        if qty > current_qty && !crate::actions::rbac::user_has_permission(actor_id, "treatments.order").await? {
                            return Err(laravel::abort(403));
                        }
                        let subtotal = unit_price.clone() * Decimal::from(qty);
                        db::query!(
                            tx,
                            "UPDATE treatment_order_items SET qty = {qty}, unit_price_snapshot = {unit_price}, subtotal = {subtotal}
                             WHERE id = {item.source_id}"
                        ).update().await?;
                    } else if status != "completed" && qty != item.qty {
                        return Err(laravel::abort(409));
                    }
                    Some(row.try_get::<Uuid>("treatment_order_id")?)
                } else {
                    None
                };
                (item.source_id, "treatment", item.description.clone(), treatment_order_id)
            } else if let Some(item) = existing.as_ref().filter(|item| {
                fixed_pharmacy_item.is_some() || item.item_type == "consultation"
            }) {
                if product_id.is_some() {
                    return Err(laravel::abort(422));
                }
                (
                    item.source_id,
                    if fixed_pharmacy_item.is_some() { "pharmacy" } else { "consultation" },
                    item.description.clone(),
                    None,
                )
            } else {
                if let Some(item) = &existing {
                    let attached: bool = db::query!(
                        tx,
                        "SELECT EXISTS (SELECT 1 FROM pharmacy_order_items WHERE id = {item.source_id})"
                    ).scalar().await?.unwrap_or(false);
                    if attached || !matches!(item.item_type.as_str(), "product" | "pharmacy") {
                        return Err(laravel::abort(409));
                    }
                }
                let product = crate::models::Product::query()
                    .filter(
                        crate::models::Product::id.eq(product_id.ok_or_else(|| laravel::abort(422))?)
                            & crate::models::Product::company_id.eq(invoice.company_id)
                            & crate::models::Product::requires_prescription.eq(false)
                            & crate::models::Product::is_active.eq(true)
                            & crate::models::Product::deleted_at.is_null()
                    )
                    .first().await?.ok_or_else(|| laravel::abort(422))?;
                let existing_qty: i64 = db::query!(
                    tx,
                    "SELECT COALESCE(SUM(ii.qty), 0)::bigint FROM invoice_items ii
                     LEFT JOIN pharmacy_order_items poi ON ii.item_type = 'pharmacy' AND poi.id = ii.source_id
                     WHERE ii.invoice_id = {invoice_id} AND ii.item_type IN ('product','pharmacy')
                       AND COALESCE(poi.product_id, ii.source_id) = {product.id}
                       AND ({item_id}::uuid IS NULL OR ii.id <> {item_id})"
                ).scalar().await?.unwrap_or(0);
                let requested = i32::try_from(existing_qty + i64::from(qty)).map_err(|_| laravel::abort(422))?;
                crate::actions::pharmacy_pos::validate_branch_sale_stock(branch_id, HashMap::from([(product.id, requested)])).await?;
                let name = existing.as_ref().filter(|line| line.source_id == product.id)
                    .map(|line| line.description.clone()).unwrap_or(product.name);
                (product.id, "product", name, None)
            };

        if let Some(row) = &fixed_pharmacy_item {
            let has_plan: bool = row.try_get("has_plan")?;
            let can_change_qty: bool = row.try_get("can_change_qty")?;
            if !can_change_qty && preparation.is_some() {
                return Err(laravel::abort(422));
            }
            let quantity_changed = existing.as_ref().is_some_and(|item| qty != item.qty);
            let ingredients = preparation.as_ref().and_then(|change| change.ingredients.as_ref());
            if quantity_changed && has_plan && ingredients.is_none() {
                return Err(laravel::abort(422));
            }
            if let Some(plan) = ingredients {
                crate::actions::pharmacy::save_compound_ingredient_plan(tx, source_id, invoice.company_id, plan.clone()).await?;
            }
            let details_changed = if let Some(details) = preparation.as_ref().and_then(|change| change.details.as_ref()) {
                let json = serde_json::to_string(details).map_err(|error| laravel::Error::msg(error.to_string()))?;
                db::query!(
                    tx, "UPDATE pharmacy_order_items SET preparation_details = {json}::jsonb
                         WHERE id = {source_id} AND preparation_details IS DISTINCT FROM {json}::jsonb"
                ).update().await? > 0
            } else {
                false
            };
            if quantity_changed || ingredients.is_some() || details_changed {
                let order_id: Uuid = row.try_get("order_id")?;
                db::query!(
                    tx, "UPDATE pharmacy_orders SET prescription_verified_by = NULL WHERE id = {order_id}"
                ).update().await?;
            }
            if quantity_changed && has_plan {
                db::query!(
                    tx, "UPDATE pharmacy_order_items SET ingredient_approved_by = NULL WHERE id = {source_id}"
                ).update().await?;
            }
        } else if preparation.is_some() {
            return Err(laravel::abort(422));
        }

        let description = description_override.as_deref().map(str::trim)
            .filter(|name| !name.is_empty()).unwrap_or(&description).to_string();
        let gross = unit_price.clone() * Decimal::from(qty);
        let promotions = active_promotion_rules(invoice.company_id).await?;
        let promotion_source = if item_type == "treatment" {
            db::query!(tx, "SELECT treatment_id FROM treatment_order_items WHERE id = {source_id}")
                .scalar::<Uuid>().await?.unwrap_or(source_id)
        } else if let Some(row) = &fixed_pharmacy_item {
            row.try_get::<Option<Uuid>>("product_id")?.unwrap_or(source_id)
        } else {
            source_id
        };
        let manual_discount = if let Some(item) = existing.as_ref().filter(|item| item.source_id == source_id) {
            db::query!(tx, "SELECT COALESCE(base_discount_amount,
                      CASE WHEN member_discount_id IS NULL THEN discount_amount ELSE 0 END)
                    FROM invoice_items WHERE id = {item.id}
                      AND COALESCE(base_promotion_item_id, promotion_item_id) IS NULL")
                .scalar::<Decimal>().await?.unwrap_or_else(|| Decimal::from(0))
        } else {
            Decimal::from(0)
        };
        let (discount, promotion) = resolve_discount(&promotions, item_type, promotion_source, &gross, &manual_discount);
        let line_total = gross - discount.clone();
        let promotion_item_id = promotion.as_ref().map(|rule| rule.promotion_item_id);
        let promotion_name = promotion.map(|rule| rule.promotion_name);
        let id = if let Some(item) = existing {
            let id = item.id;
            db::query!(
                tx,
                "UPDATE invoice_items SET source_id = {source_id}, item_type = {item_type}, description = {description},
                 qty = {qty}, unit_price = {unit_price}, discount_amount = {discount}, line_total = {line_total},
                 promotion_item_id = {promotion_item_id}, promotion_name = {promotion_name}, member_discount_id = NULL
                 WHERE id = {id}"
            ).update().await?;
            id
        } else {
            create!(InvoiceItem {
                invoice_id, source_id, item_type, description, qty, unit_price: unit_price.clone(),
                discount_amount: discount.clone(), line_total,
                promotion_item_id, promotion_name: promotion_name.clone(),
            }).await?.id
        };
        db::query!(
            tx,
            "UPDATE invoice_items SET base_discount_amount = {discount},
             base_promotion_item_id = {promotion_item_id}, base_promotion_name = {promotion_name}
             WHERE id = {id}"
        ).update().await?;
        if let Some(note) = &billing_detail {
            let note = note.as_deref().map(str::trim).filter(|note| !note.is_empty());
            db::query!(tx, "UPDATE invoice_items SET billing_note = {note} WHERE id = {id}").update().await?;
        }
        if fixed_pharmacy_item.is_some() {
            db::query!(
                tx,
                "UPDATE pharmacy_order_items SET qty = {qty}, unit_price_snapshot = {unit_price} WHERE id = {source_id}"
            ).update().await?;
        }
        if let Some(order_id) = treatment_order_id {
            db::query!(
                tx,
                "UPDATE commissions c SET base_amount = totals.base,
                 commission_amount = ROUND(totals.base * c.commission_rate / 100, 2), updated_at = NOW()
                 FROM (
                     SELECT COALESCE(SUM(ii.qty * ii.unit_price), 0) AS base
                     FROM invoice_items ii JOIN treatment_order_items toi ON toi.id = ii.source_id
                     WHERE toi.treatment_order_id = {order_id} AND ii.invoice_id = {invoice_id} AND ii.item_type = 'treatment'
                 ) totals
                 WHERE c.source_type = 'treatment_order' AND c.source_id = {order_id} AND c.status = 'pending'"
            ).update().await?;
        }
        Box::pin(crate::actions::pharmacy_pos::price_visit_invoice(&mut invoice, true)).await?;
        Ok(())
    }).await?;
    let _ = record_audit_log(AuditEntry {
        company_id: Some(invoice.company_id), branch_id: Some(branch_id), actor_id: Some(actor_id),
        action: if preparation.is_some() { "pharmacy.compound_preparation.revised" } else { "pos.invoice_line.revised" }.into(),
        resource_type: "invoice".into(), resource_id: Some(invoice_id),
        request_id: None, before_data: None,
        after_data: Some(serde_json::json!({ "item_id": item_id, "product_id": product_id, "qty": qty, "unit_price": unit_price.to_string(), "description": description_override, "billing_detail_edited": billing_detail.is_some(), "preparation_edited": preparation.is_some() })),
        ip_address: None, user_agent: None, reason: None,
    }).await;
    Ok(())
}

pub async fn revise_pending_visit_treatment(
    invoice: &Invoice,
    treatment_item: Uuid,
    qty: i32,
    unit_price: Decimal,
    can_change_qty: bool,
    actor_id: Uuid,
) -> laravel::Result<()> {
    if qty <= 0 || unit_price < Decimal::from(0) {
        return Err(laravel::abort(422));
    }
    let visit_id = invoice.visit_id.ok_or_else(|| laravel::abort(404))?;
    let invoice_id = invoice.id;
    let branch_id = invoice.branch_id;
    let unit_price = unit_price.round(2);
    let subtotal = unit_price.clone() * Decimal::from(qty);
    let old_qty = db::transaction(async |tx| {
        crate::actions::clinical::lock_visit(visit_id).await?;
        db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let invoice = Invoice::find_or_fail(invoice_id).await?;
        if !matches!(invoice.status.as_str(), "issued" | "draft") || invoice.paid_amount != Decimal::from(0) {
            return Err(laravel::abort(409));
        }
        let old_qty = db::query!(
            tx,
            "SELECT i.qty FROM treatment_order_items i JOIN treatment_orders o ON o.id = i.treatment_order_id
             WHERE i.id = {treatment_item} AND o.visit_id = {visit_id} AND o.branch_id = {branch_id}
               AND o.status IN ('ordered','pending') AND i.status IN ('ordered','pending')
               AND NOT EXISTS (
                   SELECT 1 FROM invoice_items ii JOIN invoices inv ON inv.id = ii.invoice_id
                   WHERE ii.item_type = 'treatment' AND ii.source_id = i.id
                     AND inv.visit_id = {visit_id} AND inv.branch_id = {branch_id}
                     AND inv.status NOT IN ('draft', 'voided')
               )
             FOR UPDATE OF i"
        )
        .scalar::<i32>()
        .await?
        .ok_or_else(|| laravel::abort(409))?;
        if qty > old_qty && !can_change_qty {
            return Err(laravel::abort(403));
        }
        db::query!(
            tx,
            "UPDATE treatment_order_items SET qty = {qty}, unit_price_snapshot = {unit_price},
                   subtotal = {subtotal} WHERE id = {treatment_item}"
        )
        .update()
        .await?;
        Ok(old_qty)
    })
    .await?;
    let _ = record_audit_log(AuditEntry {
        company_id: Some(invoice.company_id),
        branch_id: Some(branch_id),
        actor_id: Some(actor_id),
        action: "pos.pending_treatment.revised".into(),
        resource_type: "treatment_order_item".into(),
        resource_id: Some(treatment_item),
        request_id: None,
        before_data: Some(serde_json::json!({ "qty": old_qty })),
        after_data: Some(serde_json::json!({ "qty": qty, "unit_price": unit_price.to_string() })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;
    Ok(())
}

pub async fn update_pos_invoice(
    invoice_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    items: Vec<PosInvoiceLineInput>,
) -> laravel::Result<Invoice> {
    update_pos_invoice_with_prices(invoice_id, branch_id, actor_id, items, &[]).await
}

pub async fn update_pos_invoice_with_prices(
    invoice_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    items: Vec<PosInvoiceLineInput>,
    unit_prices: &[Decimal],
) -> laravel::Result<Invoice> {
    if items.is_empty() {
        return Err(laravel::abort(422));
    }
    validate_pos_invoice_stock(branch_id, &items).await?;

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
        let editable = inv.visit_id.is_none()
            && matches!(inv.status.as_str(), "draft" | "issued")
            && inv.paid_amount == Decimal::from(0);
        if !editable {
            return Err(laravel::abort(409));
        }

        let has_pharmacy_order: bool = db::query!(
            tx,
            "SELECT EXISTS (
                SELECT 1 FROM invoice_items ii
                JOIN pharmacy_order_items poi ON poi.id = ii.source_id
                WHERE ii.invoice_id = {invoice_id} AND ii.item_type = 'pharmacy'
            )"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if has_pharmacy_order {
            return Err(laravel::abort(409));
        }

        let priced = Box::pin(resolve_priced_lines(
            inv.company_id,
            inv.patient_id,
            &items,
            unit_prices,
        ))
        .await?;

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
                member_discount_id: line.member_discount_id,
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

    let voided = InvoiceStatus::Voided.as_str();
    let now = Timestamp::now();
    db::transaction(async |tx| {
        if let Some(visit_id) = inv.visit_id {
            crate::actions::clinical::lock_visit(visit_id).await?;
        }
        db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let current = Invoice::find_or_fail(invoice_id).await?;
        if current.status == InvoiceStatus::Paid.as_str() || current.paid_amount > Decimal::from(0) {
            return Err(laravel::abort(409));
        }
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

    if let Some(start) = start_date.map(str::trim).filter(|value| !value.is_empty()) {
        let date = start.parse::<Date>().map_err(|_| laravel::abort(422))?;
        query = query.filter(db::col("invoices.issued_at").ge(pos_utc_midnight(date)?));
    }
    if let Some(end) = end_date.map(str::trim).filter(|value| !value.is_empty()) {
        let date = end.parse::<Date>().map_err(|_| laravel::abort(422))?;
        let next_day = date.tomorrow().map_err(|_| laravel::abort(422))?;
        query = query.filter(db::col("invoices.issued_at").lt(pos_utc_midnight(next_day)?));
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
