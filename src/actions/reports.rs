use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::visits_queue::queue_code;

const REPORT_PER_PAGE: i64 = 10;
const REPORT_MIN_PER_PAGE: i64 = 10;
const REPORT_MAX_PER_PAGE: i64 = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportOption {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct ReportDetailFilter {
    pub search: Option<String>,
    pub status: Option<String>,
    pub category: Option<String>,
    pub method: Option<String>,
}

impl ReportDetailFilter {
    fn clean(raw: Option<&str>) -> Option<String> {
        raw.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
    }

    pub fn from_opts(
        search: Option<String>,
        status: Option<String>,
        category: Option<String>,
        method: Option<String>,
    ) -> Self {
        Self {
            search: Self::clean(search.as_deref()),
            status: Self::clean(status.as_deref()),
            category: Self::clean(category.as_deref()),
            method: Self::clean(method.as_deref()),
        }
    }

    fn search_like(&self) -> Option<String> {
        self.search.as_deref().map(|s| format!("%{s}%"))
    }

    fn is_empty(&self) -> bool {
        self.search.is_none() && self.status.is_none() && self.category.is_none() && self.method.is_none()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportPagination {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
    pub from: i64,
    pub to: i64,
    pub has_more: bool,
}

fn normalize_page(page: Option<i64>, per_page: Option<i64>) -> (i64, i64, i64, i64) {
    let per = per_page
        .unwrap_or(REPORT_PER_PAGE)
        .clamp(REPORT_MIN_PER_PAGE, REPORT_MAX_PER_PAGE);
    let p = page.unwrap_or(1).max(1);
    let offset = (p - 1).saturating_mul(per);
    (p, per, per + 1, offset)
}

fn finish_page<T>(mut rows: Vec<T>, page: i64, per_page: i64, total: i64) -> (Vec<T>, ReportPagination) {
    let has_more_rows = rows.len() as i64 > per_page;
    if has_more_rows {
        rows.truncate(per_page as usize);
    }
    let count = rows.len() as i64;
    let offset = (page - 1).saturating_mul(per_page);
    let from = if count == 0 { 0 } else { offset.saturating_add(1) };
    let to = if count == 0 { 0 } else { offset.saturating_add(count) };
    let safe_total = total.max(to);
    let total_pages = (safe_total / per_page + i64::from(safe_total % per_page != 0)).max(1);
    let has_more = has_more_rows || page < total_pages;
    (
        rows,
        ReportPagination {
            page,
            per_page,
            total: safe_total,
            total_pages,
            from,
            to,
            has_more,
        },
    )
}

fn date_bounds(start_date: Option<&str>, end_date: Option<&str>) -> (Option<String>, Option<String>) {
    let start_ts = start_date
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s} 00:00:00+07"));
    let end_ts = end_date
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s} 23:59:59.999999+07"));
    (start_ts, end_ts)
}

fn date_bounds_naive(start_date: Option<&str>, end_date: Option<&str>) -> (String, String) {
    let start_ts = start_date
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s} 00:00:00"))
        .unwrap_or_else(|| "1900-01-01 00:00:00".to_string());
    let end_ts = end_date
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s} 23:59:59.999999"))
        .unwrap_or_else(|| "2999-12-31 23:59:59.999999".to_string());
    (start_ts, end_ts)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyReportRow {
    pub id: String,
    pub bill_number: String,
    pub sale_type: String,
    pub customer_name: String,
    pub branch_name: String,
    pub handover_status: String,
    pub grand_total: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyReportSummary {
    pub total_orders: i64,
    pub total_revenue: f64,
    pub direct_count: i64,
    pub prescription_count: i64,
}

pub struct PharmacyReportData {
    pub rows: Vec<PharmacyReportRow>,
    pub pagination: ReportPagination,
    pub summary: PharmacyReportSummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentCommissionRow {
    pub id: String,
    pub reference_number: String,
    pub employee_name: String,
    pub source_type: String,
    pub base_amount: f64,
    pub commission_rate: f64,
    pub commission_amount: f64,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentReportSummary {
    pub total_orders: i64,
    pub completed_orders: i64,
    pub total_base_amount: f64,
    pub total_commission_amount: f64,
}

pub struct TreatmentReportData {
    pub rows: Vec<TreatmentCommissionRow>,
    pub pagination: ReportPagination,
    pub summary: TreatmentReportSummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CashierSessionReportRow {
    pub id: String,
    pub cashier_name: String,
    pub branch_name: String,
    pub opened_at: String,
    pub closed_at: Option<String>,
    pub opening_cash: f64,
    pub expected_cash: f64,
    pub actual_cash: f64,
    pub variance_amount: f64,
    pub status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethodSummaryRow {
    pub payment_method: String,
    pub tx_count: i64,
    pub total_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CashierReportSummary {
    pub total_sessions: i64,
    pub total_payments: i64,
    /// Money collected. Refunds are not subtracted here; see `total_refunded`.
    pub total_collected: f64,
    /// Money handed back to customers in the same period.
    pub total_refunded: f64,
    pub total_variance: f64,
}

pub struct CashierReportData {
    pub sessions: Vec<CashierSessionReportRow>,
    pub pagination: ReportPagination,
    pub methods: Vec<PaymentMethodSummaryRow>,
    pub summary: CashierReportSummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceLedgerRow {
    pub id: String,
    pub entry_type: String,
    pub document_number: String,
    pub category: String,
    pub description: String,
    pub amount: f64,
    pub status: String,
    pub tx_date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceChartPoint {
    pub date: String,
    pub income: f64,
    pub expense: f64,
    pub net: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceReportSummary {
    /// Cash physically received for invoice payments (cash/qris/transfer/card). Excludes deposit
    /// redemption, which settles a liability instead of collecting money.
    pub invoice_revenue: f64,
    /// Money collected from deposit top-ups; a liability, not revenue.
    pub deposit_topup_collected: f64,
    pub other_income: f64,
    pub approved_expense: f64,
    pub net_cashflow: f64,
}

pub struct FinanceReportData {
    pub rows: Vec<FinanceLedgerRow>,
    pub pagination: ReportPagination,
    pub summary: FinanceReportSummary,
    pub chart_series: Vec<FinanceChartPoint>,
    pub method_breakdown: Vec<PaymentMethodSummaryRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryReportRow {
    pub id: String,
    pub sku: String,
    pub product_name: String,
    pub warehouse_name: String,
    pub on_hand_qty: i32,
    pub reserved_qty: i32,
    pub min_stock: i32,
    pub stock_value: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryReportSummary {
    pub total_skus: i64,
    pub total_units: i64,
    pub total_asset_value: f64,
    pub low_stock_count: i64,
}

pub struct InventoryReportData {
    pub rows: Vec<InventoryReportRow>,
    pub pagination: ReportPagination,
    pub summary: InventoryReportSummary,
    pub warehouses: Vec<ReportOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitReportRow {
    pub id: String,
    pub queue_number: String,
    pub patient_name: String,
    pub patient_code: String,
    pub branch_name: String,
    pub visit_type: String,
    pub poli_name: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitReportSummary {
    pub total_visits: i64,
    pub completed_visits: i64,
    pub active_visits: i64,
    pub total_patients: i64,
}

pub struct VisitReportData {
    pub rows: Vec<VisitReportRow>,
    pub pagination: ReportPagination,
    pub summary: VisitReportSummary,
}

pub async fn get_pharmacy_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<PharmacyReportData> {
    get_pharmacy_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_pharmacy_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<PharmacyReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();
    let cat_filter = detail.category.as_deref();

    let (rows, total_count, sum_row) = tokio::join!(
        async {
            db::query!(
                "SELECT po.id::text AS id, po.bill_number, po.sale_type, po.customer_name,
                        COALESCE(b.name, '-') AS branch_name,
                        po.handover_status,
                        COALESCE(po.grand_total, 0)::float8 AS grand_total,
                        to_char(po.created_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS created_at
                 FROM pharmacy_orders po
                 LEFT JOIN branches b ON b.id = po.branch_id
                 WHERE ({branch_id}::uuid IS NULL OR po.branch_id = {branch_id})
                   AND po.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND po.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR po.bill_number ILIKE {search_like} OR po.customer_name ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR po.handover_status = {status_filter})
                   AND ({cat_filter}::text IS NULL
                        OR ({cat_filter} = 'direct' AND po.sale_type IN ('direct', 'direct_sale'))
                        OR ({cat_filter} = 'prescription' AND po.sale_type NOT IN ('direct', 'direct_sale'))
                        OR ({cat_filter} NOT IN ('direct', 'prescription') AND po.sale_type = {cat_filter}))
                 ORDER BY po.created_at DESC, po.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint FROM pharmacy_orders po
                 WHERE ({branch_id}::uuid IS NULL OR po.branch_id = {branch_id})
                   AND po.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND po.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR po.bill_number ILIKE {search_like} OR po.customer_name ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR po.handover_status = {status_filter})
                   AND ({cat_filter}::text IS NULL
                        OR ({cat_filter} = 'direct' AND po.sale_type IN ('direct', 'direct_sale'))
                        OR ({cat_filter} = 'prescription' AND po.sale_type NOT IN ('direct', 'direct_sale'))
                        OR ({cat_filter} NOT IN ('direct', 'prescription') AND po.sale_type = {cat_filter}))"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_orders,
                        COALESCE(SUM(grand_total) FILTER (WHERE handover_status IN ('ready_for_pickup', 'handed_over')), 0)::float8 AS total_revenue,
                        COUNT(*) FILTER (WHERE sale_type IN ('direct', 'direct_sale'))::bigint AS direct_count,
                        COUNT(*) FILTER (WHERE sale_type NOT IN ('direct', 'direct_sale'))::bigint AS prescription_count
                 FROM pharmacy_orders po
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND created_at >= COALESCE({start_ts}::timestamptz, NOW() - INTERVAL '30 days')
                   AND created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR po.bill_number ILIKE {search_like} OR po.customer_name ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR po.handover_status = {status_filter})
                   AND ({cat_filter}::text IS NULL
                        OR ({cat_filter} = 'direct' AND po.sale_type IN ('direct', 'direct_sale'))
                        OR ({cat_filter} = 'prescription' AND po.sale_type NOT IN ('direct', 'direct_sale'))
                        OR ({cat_filter} NOT IN ('direct', 'prescription') AND po.sale_type = {cat_filter}))"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
    );

    let mapped: Vec<PharmacyReportRow> = rows
        .into_iter()
        .map(|r| PharmacyReportRow {
            id: r.try_get("id").unwrap_or_default(),
            bill_number: r.try_get("bill_number").unwrap_or_default(),
            sale_type: r.try_get("sale_type").unwrap_or_default(),
            customer_name: r.try_get("customer_name").unwrap_or_default(),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            handover_status: r.try_get("handover_status").unwrap_or_default(),
            grand_total: r.try_get("grand_total").unwrap_or(0.0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    let summary = match sum_row {
        Some(r) => PharmacyReportSummary {
            total_orders: r.try_get("total_orders").unwrap_or(0),
            total_revenue: r.try_get("total_revenue").unwrap_or(0.0),
            direct_count: r.try_get("direct_count").unwrap_or(0),
            prescription_count: r.try_get("prescription_count").unwrap_or(0),
        },
        None => PharmacyReportSummary {
            total_orders: 0,
            total_revenue: 0.0,
            direct_count: 0,
            prescription_count: 0,
        },
    };

    Ok(PharmacyReportData {
        rows,
        pagination,
        summary,
    })
}

pub async fn get_treatments_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<TreatmentReportData> {
    get_treatments_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_treatments_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<TreatmentReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();
    let cat_filter = detail.category.as_deref();

    let (rows, total_count, sum_row, ord_row) = tokio::join!(
        async {
            db::query!(
                "SELECT c.id::text AS id, c.reference_number,
                        COALESCE(u.name, '-') AS employee_name,
                        c.source_type,
                        COALESCE(c.base_amount, 0)::float8 AS base_amount,
                        COALESCE(c.commission_rate, 0)::float8 AS commission_rate,
                        COALESCE(c.commission_amount, 0)::float8 AS commission_amount,
                        c.status,
                        to_char(c.created_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS created_at
                 FROM commissions c
                 LEFT JOIN users u ON u.id = c.employee_user_id
                 WHERE ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                   AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR c.reference_number ILIKE {search_like} OR COALESCE(u.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR c.status = {status_filter})
                   AND ({cat_filter}::text IS NULL OR c.source_type = {cat_filter})
                 ORDER BY c.created_at DESC, c.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM commissions c
                 LEFT JOIN users u ON u.id = c.employee_user_id
                 WHERE ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                   AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR c.reference_number ILIKE {search_like} OR COALESCE(u.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR c.status = {status_filter})
                   AND ({cat_filter}::text IS NULL OR c.source_type = {cat_filter})"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
        async {
            db::query!(
                "SELECT COALESCE(SUM(c.base_amount), 0)::float8 AS total_base_amount,
                        COALESCE(SUM(c.commission_amount), 0)::float8 AS total_commission_amount
                 FROM commissions c
                 LEFT JOIN users u ON u.id = c.employee_user_id
                 WHERE ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                   AND c.created_at >= COALESCE({start_ts}::timestamptz, NOW() - INTERVAL '30 days')
                   AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR c.reference_number ILIKE {search_like} OR COALESCE(u.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR c.status = {status_filter})
                   AND ({cat_filter}::text IS NULL OR c.source_type = {cat_filter})"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_orders,
                        COUNT(*) FILTER (WHERE status = 'completed')::bigint AS completed_orders
                 FROM treatment_orders o
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND o.status NOT IN ('draft', 'cancelled')
                   AND NOT (
                       o.status IN ('ordered', 'pending') AND EXISTS (
                           SELECT 1 FROM medical_records mr WHERE mr.visit_id = o.visit_id AND mr.status = 'draft'
                       )
                   )
                   AND created_at >= COALESCE({start_ts}::timestamptz, NOW() - INTERVAL '30 days')
                   AND created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
    );

    let mapped: Vec<TreatmentCommissionRow> = rows
        .into_iter()
        .map(|r| TreatmentCommissionRow {
            id: r.try_get("id").unwrap_or_default(),
            reference_number: r.try_get("reference_number").unwrap_or_default(),
            employee_name: r.try_get("employee_name").unwrap_or_else(|_| "-".to_string()),
            source_type: r.try_get("source_type").unwrap_or_default(),
            base_amount: r.try_get("base_amount").unwrap_or(0.0),
            commission_rate: r.try_get("commission_rate").unwrap_or(0.0),
            commission_amount: r.try_get("commission_amount").unwrap_or(0.0),
            status: r.try_get("status").unwrap_or_default(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    let summary = TreatmentReportSummary {
        total_orders: ord_row
            .as_ref()
            .and_then(|r| r.try_get("total_orders").ok())
            .unwrap_or(0),
        completed_orders: ord_row
            .as_ref()
            .and_then(|r| r.try_get("completed_orders").ok())
            .unwrap_or(0),
        total_base_amount: sum_row
            .as_ref()
            .and_then(|r| r.try_get("total_base_amount").ok())
            .unwrap_or(0.0),
        total_commission_amount: sum_row
            .as_ref()
            .and_then(|r| r.try_get("total_commission_amount").ok())
            .unwrap_or(0.0),
    };

    Ok(TreatmentReportData {
        rows,
        pagination,
        summary,
    })
}

pub async fn get_cashier_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<CashierReportData> {
    get_cashier_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_cashier_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<CashierReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let (pay_start, pay_end) = date_bounds_naive(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();

    let (sess_rows, total_count, method_rows, sum_row) = tokio::join!(
        async {
            db::query!(
                "SELECT cs.id::text AS id,
                        COALESCE(u.name, '-') AS cashier_name,
                        COALESCE(b.name, '-') AS branch_name,
                        to_char(cs.opened_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS opened_at,
                        to_char(cs.closed_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS closed_at,
                        COALESCE(cs.opening_cash, 0)::float8 AS opening_cash,
                        COALESCE(cs.expected_cash, 0)::float8 AS expected_cash,
                        COALESCE(cs.actual_cash, 0)::float8 AS actual_cash,
                        COALESCE(cs.variance_amount, 0)::float8 AS variance_amount,
                        cs.status
                 FROM cashier_sessions cs
                 LEFT JOIN users u ON u.id = cs.cashier_id
                 LEFT JOIN branches b ON b.id = cs.branch_id
                 WHERE ({branch_id}::uuid IS NULL OR cs.branch_id = {branch_id})
                   AND cs.opened_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND cs.opened_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR COALESCE(u.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR cs.status = {status_filter})
                 ORDER BY cs.opened_at DESC, cs.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM cashier_sessions cs
                 LEFT JOIN users u ON u.id = cs.cashier_id
                 WHERE ({branch_id}::uuid IS NULL OR cs.branch_id = {branch_id})
                   AND cs.opened_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND cs.opened_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL OR COALESCE(u.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR cs.status = {status_filter})"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
        db::query!(
            "SELECT payment_method, SUM(tx_count)::bigint AS tx_count,
                    SUM(amount)::float8 AS total_amount
             FROM report_daily_payments
             WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
               AND report_day BETWEEN {pay_start}::timestamp::date AND {pay_end}::timestamp::date
               AND tx_count > 0
             GROUP BY payment_method
             ORDER BY total_amount DESC"
        )
        .select(),
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_sessions,
                        COALESCE(SUM(variance_amount), 0)::float8 AS total_variance
                 FROM cashier_sessions
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND opened_at >= COALESCE({start_ts}::timestamptz, NOW() - INTERVAL '30 days')
                   AND opened_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
    );

    let mapped_sessions: Vec<CashierSessionReportRow> = sess_rows
        .into_iter()
        .map(|r| CashierSessionReportRow {
            id: r.try_get("id").unwrap_or_default(),
            cashier_name: r.try_get("cashier_name").unwrap_or_else(|_| "-".to_string()),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            opened_at: r.try_get("opened_at").unwrap_or_default(),
            closed_at: r.try_get::<Option<String>>("closed_at").ok().flatten(),
            opening_cash: r.try_get("opening_cash").unwrap_or(0.0),
            expected_cash: r.try_get("expected_cash").unwrap_or(0.0),
            actual_cash: r.try_get("actual_cash").unwrap_or(0.0),
            variance_amount: r.try_get("variance_amount").unwrap_or(0.0),
            status: r.try_get("status").unwrap_or_default(),
        })
        .collect();
    let (sessions, pagination) = finish_page(mapped_sessions, p, per, total_count);

    let mut total_payments = 0_i64;
    let mut total_collected = 0.0_f64;
    let mut methods: Vec<PaymentMethodSummaryRow> = method_rows?
        .into_iter()
        .map(|r| {
            let cnt: i64 = r.try_get("tx_count").unwrap_or(0);
            let amt: f64 = r.try_get("total_amount").unwrap_or(0.0);
            let method: String = r.try_get("payment_method").unwrap_or_default();
            total_payments += cnt;
            if !matches!(
                method.as_str(),
                crate::support::payment_method::MEMBER_REWARD_METHOD | "deposit"
            ) {
                total_collected += amt;
            }
            PaymentMethodSummaryRow {
                payment_method: method,
                tx_count: cnt,
                total_amount: amt,
            }
        })
        .collect();

    // Refunds are money leaving the drawer. They are listed as their own line (negative) so the
    // cashier report stops overstating what was actually kept.
    let refund_rows = db::query!(
        "SELECT payment_method, COUNT(*)::bigint AS tx_count, COALESCE(SUM(amount), 0)::float8 AS total_amount
         FROM refunds
         WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
           AND status IN ('approved', 'processing', 'completed')
           AND completed_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
           AND completed_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
         GROUP BY payment_method"
    )
    .select()
    .await
    .unwrap_or_default();

    let mut total_refunded = 0.0_f64;
    for row in refund_rows {
        let cnt: i64 = row.try_get("tx_count").unwrap_or(0);
        let amt: f64 = row.try_get("total_amount").unwrap_or(0.0);
        let method: String = row.try_get("payment_method").unwrap_or_default();
        if !matches!(
            method.as_str(),
            crate::support::payment_method::MEMBER_REWARD_METHOD | "deposit"
        ) {
            total_refunded += amt;
        }
        methods.push(PaymentMethodSummaryRow {
            payment_method: format!("REFUND · {}", method.to_uppercase()),
            tx_count: cnt,
            total_amount: -amt,
        });
    }
    methods.sort_by(|a, b| b.total_amount.total_cmp(&a.total_amount));

    let summary = CashierReportSummary {
        total_sessions: sum_row
            .as_ref()
            .and_then(|r| r.try_get("total_sessions").ok())
            .unwrap_or(0),
        total_payments,
        // Money that came in. Refunds are reported separately instead of being netted off here:
        // the per-method rows show them as negative lines, and subtracting them twice would make
        // the headline figure disagree with the table underneath it.
        total_collected,
        total_refunded,
        total_variance: sum_row
            .as_ref()
            .and_then(|r| r.try_get("total_variance").ok())
            .unwrap_or(0.0),
    };

    Ok(CashierReportData {
        sessions,
        pagination,
        methods,
        summary,
    })
}

pub async fn get_finance_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<FinanceReportData> {
    get_finance_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_finance_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<FinanceReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let branch_limit = offset.saturating_add(limit);
    let sd = start_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let ed = end_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let (pay_start, pay_end) = date_bounds_naive(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();
    let cat_filter = detail.category.as_deref();
    let has_detail_filter = !detail.is_empty();

    let (ledger_rows, filtered_count_res, other_entry_count, payment_totals, ie_sum_row, ie_daily_rows) = tokio::join!(
        async {
            if has_detail_filter {
                db::query!(
                    "SELECT id, entry_type, document_number, category, description, amount, status, tx_date
                     FROM (
                         SELECT p.id::text AS id,
                                CASE WHEN p.is_deposit_topup THEN 'Deposit'
                                     WHEN p.payment_method = 'reward' THEN 'Saldo Anggota'
                                     ELSE 'Pemasukan' END AS entry_type,
                                p.payment_number AS document_number,
                                (CASE WHEN p.is_deposit_topup THEN 'Deposit · ' ELSE 'Kasir · ' END || UPPER(p.payment_method)) AS category,
                                COALESCE(pat.name, 'Pelanggan Walk-in') AS description,
                                COALESCE(p.amount, 0)::float8 AS amount, p.status,
                                to_char(p.paid_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS tx_date
                         FROM payments p
                         LEFT JOIN patients pat ON pat.id = p.patient_id
                         WHERE ({branch_id}::uuid IS NULL OR p.branch_id = {branch_id})
                           AND p.status = 'succeeded'
                           AND p.paid_at >= {pay_start}::timestamp
                           AND p.paid_at <= {pay_end}::timestamp
                         UNION ALL
                         SELECT i.id::text AS id, 'Pemasukan' AS entry_type, i.invoice_number AS document_number,
                                COALESCE(ic.name, 'Umum') AS category, i.title AS description,
                                COALESCE(i.amount, 0)::float8 AS amount, 'posted' AS status, i.recorded_on::text AS tx_date
                         FROM incomes i
                         LEFT JOIN income_categories ic ON ic.id = i.category_id
                         WHERE ({branch_id}::uuid IS NULL OR i.branch_id = {branch_id})
                           AND i.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                           AND i.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                         UNION ALL
                         SELECT e.id::text AS id, 'Pengeluaran' AS entry_type, e.invoice_number AS document_number,
                                COALESCE(ec.name, 'Umum') AS category, e.title AS description,
                                COALESCE(e.amount, 0)::float8 AS amount, e.status, e.recorded_on::text AS tx_date
                         FROM expenses e
                         LEFT JOIN expense_categories ec ON ec.id = e.category_id
                         WHERE ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                           AND e.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                           AND e.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                         UNION ALL
                         SELECT oo.id::text AS id, 'Pemasukan' AS entry_type, oo.order_number AS document_number,
                                'E-Commerce · Online' AS category, oo.customer_name AS description,
                                COALESCE(oo.grand_total, 0)::float8 AS amount, oo.payment_status AS status,
                                to_char(COALESCE(oo.updated_at, oo.created_at) AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS tx_date
                         FROM online_orders oo
                         WHERE oo.payment_status = 'paid'
                           AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                           AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                           AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                     ) ledger
                     WHERE ({cat_filter}::text IS NULL OR entry_type = {cat_filter})
                       AND ({status_filter}::text IS NULL OR status = {status_filter})
                       AND ({search_like}::text IS NULL
                            OR document_number ILIKE {search_like}
                            OR description ILIKE {search_like}
                            OR category ILIKE {search_like})
                     ORDER BY tx_date DESC
                     LIMIT {limit} OFFSET {offset}"
                )
                .select()
                .await
                .unwrap_or_default()
            } else if let Some(bid) = branch_id {
                db::query!(
                    "(SELECT p.id::text AS id,
                             CASE WHEN p.is_deposit_topup THEN 'Deposit'
                                  WHEN p.payment_method = 'reward' THEN 'Saldo Anggota'
                                  ELSE 'Pemasukan' END AS entry_type,
                             p.payment_number AS document_number,
                             (CASE WHEN p.is_deposit_topup THEN 'Deposit · ' ELSE 'Kasir · ' END || UPPER(p.payment_method)) AS category,
                             COALESCE(pat.name, 'Pelanggan Walk-in') AS description,
                             COALESCE(p.amount, 0)::float8 AS amount, p.status,
                             to_char(p.paid_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS tx_date
                      FROM payments p
                      LEFT JOIN patients pat ON pat.id = p.patient_id
                      WHERE p.branch_id = {bid}
                        AND p.status = 'succeeded'
                        AND p.paid_at >= {pay_start}::timestamp
                        AND p.paid_at <= {pay_end}::timestamp
                      ORDER BY p.paid_at DESC
                      LIMIT {branch_limit})
                     UNION ALL
                     (SELECT i.id::text AS id, 'Pemasukan' AS entry_type, i.invoice_number AS document_number,
                             COALESCE(ic.name, 'Umum') AS category, i.title AS description,
                             COALESCE(i.amount, 0)::float8 AS amount, 'posted' AS status, i.recorded_on::text AS tx_date
                      FROM incomes i
                      LEFT JOIN income_categories ic ON ic.id = i.category_id
                      WHERE i.branch_id = {bid}
                        AND i.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                        AND i.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                      ORDER BY i.recorded_on DESC
                      LIMIT {branch_limit})
                     UNION ALL
                     (SELECT e.id::text AS id, 'Pengeluaran' AS entry_type, e.invoice_number AS document_number,
                             COALESCE(ec.name, 'Umum') AS category, e.title AS description,
                             COALESCE(e.amount, 0)::float8 AS amount, e.status, e.recorded_on::text AS tx_date
                      FROM expenses e
                      LEFT JOIN expense_categories ec ON ec.id = e.category_id
                      WHERE e.branch_id = {bid}
                        AND e.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                        AND e.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                      ORDER BY e.recorded_on DESC
                      LIMIT {branch_limit})
                     UNION ALL
                     (SELECT oo.id::text AS id, 'Pemasukan' AS entry_type, oo.order_number AS document_number,
                             'E-Commerce · Online' AS category, oo.customer_name AS description,
                             COALESCE(oo.grand_total, 0)::float8 AS amount, oo.payment_status AS status,
                             to_char(COALESCE(oo.updated_at, oo.created_at) AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS tx_date
                      FROM online_orders oo
                      WHERE oo.payment_status = 'paid'
                        AND oo.company_id = (SELECT company_id FROM branches WHERE id = {bid})
                        AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                        AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                      ORDER BY COALESCE(oo.updated_at, oo.created_at) DESC
                      LIMIT {branch_limit})
                     ORDER BY tx_date DESC
                     LIMIT {limit} OFFSET {offset}"
                )
                .select()
                .await
                .unwrap_or_default()
            } else {
                db::query!(
                    "(SELECT p.id::text AS id,
                             CASE WHEN p.is_deposit_topup THEN 'Deposit'
                                  WHEN p.payment_method = 'reward' THEN 'Saldo Anggota'
                                  ELSE 'Pemasukan' END AS entry_type,
                             p.payment_number AS document_number,
                             (CASE WHEN p.is_deposit_topup THEN 'Deposit · ' ELSE 'Kasir · ' END || UPPER(p.payment_method)) AS category,
                             COALESCE(pat.name, 'Pelanggan Walk-in') AS description,
                             COALESCE(p.amount, 0)::float8 AS amount, p.status,
                             to_char(p.paid_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS tx_date
                      FROM payments p
                      LEFT JOIN patients pat ON pat.id = p.patient_id
                      WHERE p.status = 'succeeded'
                        AND p.paid_at >= {pay_start}::timestamp
                        AND p.paid_at <= {pay_end}::timestamp
                      ORDER BY p.paid_at DESC
                      LIMIT {branch_limit})
                     UNION ALL
                     (SELECT i.id::text AS id, 'Pemasukan' AS entry_type, i.invoice_number AS document_number,
                             COALESCE(ic.name, 'Umum') AS category, i.title AS description,
                             COALESCE(i.amount, 0)::float8 AS amount, 'posted' AS status, i.recorded_on::text AS tx_date
                      FROM incomes i
                      LEFT JOIN income_categories ic ON ic.id = i.category_id
                      WHERE i.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                        AND i.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                      ORDER BY i.recorded_on DESC
                      LIMIT {branch_limit})
                     UNION ALL
                     (SELECT e.id::text AS id, 'Pengeluaran' AS entry_type, e.invoice_number AS document_number,
                             COALESCE(ec.name, 'Umum') AS category, e.title AS description,
                             COALESCE(e.amount, 0)::float8 AS amount, e.status, e.recorded_on::text AS tx_date
                      FROM expenses e
                      LEFT JOIN expense_categories ec ON ec.id = e.category_id
                      WHERE e.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                        AND e.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                      ORDER BY e.recorded_on DESC
                      LIMIT {branch_limit})
                     UNION ALL
                     (SELECT oo.id::text AS id, 'Pemasukan' AS entry_type, oo.order_number AS document_number,
                             'E-Commerce · Online' AS category, oo.customer_name AS description,
                             COALESCE(oo.grand_total, 0)::float8 AS amount, oo.payment_status AS status,
                             to_char(COALESCE(oo.updated_at, oo.created_at) AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS tx_date
                      FROM online_orders oo
                      WHERE oo.payment_status = 'paid'
                        AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                        AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                      ORDER BY COALESCE(oo.updated_at, oo.created_at) DESC
                      LIMIT {branch_limit})
                     ORDER BY tx_date DESC
                     LIMIT {limit} OFFSET {offset}"
                )
                .select()
                .await
                .unwrap_or_default()
            }
        },
        async {
            if !has_detail_filter {
                return Ok(None);
            }
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM (
                     SELECT CASE WHEN p.is_deposit_topup THEN 'Deposit'
                                 WHEN p.payment_method = 'reward' THEN 'Saldo Anggota'
                                 ELSE 'Pemasukan' END AS entry_type,
                            p.payment_number AS document_number,
                            (CASE WHEN p.is_deposit_topup THEN 'Deposit · ' ELSE 'Kasir · ' END || UPPER(p.payment_method)) AS category,
                            COALESCE(pat.name, 'Pelanggan Walk-in') AS description,
                            p.status
                     FROM payments p
                     LEFT JOIN patients pat ON pat.id = p.patient_id
                     WHERE ({branch_id}::uuid IS NULL OR p.branch_id = {branch_id})
                       AND p.status = 'succeeded'
                       AND p.paid_at >= {pay_start}::timestamp
                       AND p.paid_at <= {pay_end}::timestamp
                     UNION ALL
                     SELECT 'Pemasukan' AS entry_type, i.invoice_number AS document_number,
                            COALESCE(ic.name, 'Umum') AS category, i.title AS description, 'posted' AS status
                     FROM incomes i
                     LEFT JOIN income_categories ic ON ic.id = i.category_id
                     WHERE ({branch_id}::uuid IS NULL OR i.branch_id = {branch_id})
                       AND i.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                       AND i.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                     UNION ALL
                     SELECT 'Pengeluaran' AS entry_type, e.invoice_number AS document_number,
                            COALESCE(ec.name, 'Umum') AS category, e.title AS description, e.status
                     FROM expenses e
                     LEFT JOIN expense_categories ec ON ec.id = e.category_id
                     WHERE ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                       AND e.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                       AND e.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                     UNION ALL
                     SELECT 'Pemasukan' AS entry_type, oo.order_number AS document_number,
                            'E-Commerce · Online' AS category, oo.customer_name AS description, oo.payment_status AS status
                     FROM online_orders oo
                     WHERE oo.payment_status = 'paid'
                       AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                       AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                       AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                 ) ledger
                 WHERE ({cat_filter}::text IS NULL OR entry_type = {cat_filter})
                   AND ({status_filter}::text IS NULL OR status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR document_number ILIKE {search_like}
                        OR description ILIKE {search_like}
                        OR category ILIKE {search_like})"
            )
            .scalar::<i64>()
            .await
        },
        db::query!(
            "SELECT
                (SELECT COUNT(*) FROM incomes
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                   AND recorded_on <= COALESCE({ed}::date, '2999-12-31'::date))
                +
                (SELECT COUNT(*) FROM expenses
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                   AND recorded_on <= COALESCE({ed}::date, '2999-12-31'::date))
                +
                (SELECT COUNT(*) FROM online_orders oo
                 WHERE oo.payment_status = 'paid'
                   AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                   AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                   AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp)"
        )
        .scalar::<i64>(),
        // In UTC, a Jakarta payment date maps to that date or the preceding date.
        // Up to two payment dates can share a UTC date; read the preceding day for its contributions.
        db::query!(
            "WITH daily_methods AS MATERIALIZED (
                 SELECT report_day, payment_method, tx_count, amount
                 FROM report_daily_payments
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND report_day BETWEEN {pay_start}::timestamp::date AND {pay_end}::timestamp::date
                   AND tx_count > 0
             ), utc_chart_start AS (
                 SELECT MIN(report_day) - 1 AS day
                 FROM (
                     SELECT DISTINCT report_day FROM daily_methods
                     ORDER BY report_day DESC LIMIT 62
                 ) recent_days
                 WHERE current_setting('TimeZone') = 'UTC'
                   AND current_setting('DateStyle') LIKE 'ISO,%'
             ), chart_days AS (
                 SELECT report_day AS tx_day, amount
                 FROM daily_methods
                 WHERE current_setting('TimeZone') = 'Asia/Jakarta'
                   AND payment_method NOT IN ('reward', 'DEPOSIT_TOPUP')
                 UNION ALL
                 SELECT bucket.*
                 FROM branches b
                 CROSS JOIN utc_chart_start
                 CROSS JOIN generate_series(
                     GREATEST({pay_start}::timestamp, utc_chart_start.day::timestamp),
                     {pay_end}::timestamp, interval '31 days'
                 ) AS ranges(range_start)
                 CROSS JOIN LATERAL (
                     SELECT (p.paid_at AT TIME ZONE 'Asia/Jakarta')::date AS tx_day,
                            SUM(p.amount) AS amount
                     FROM payments p
                     WHERE p.branch_id = b.id AND p.status = 'succeeded'
                       AND NOT p.is_deposit_topup
                       AND p.payment_method <> 'reward'
                       AND p.paid_at >= ranges.range_start
                       AND p.paid_at < ranges.range_start + interval '31 days'
                       AND p.paid_at <= {pay_end}::timestamp
                     GROUP BY tx_day
                 ) AS bucket
                 WHERE current_setting('TimeZone') <> 'Asia/Jakarta'
                   AND ({branch_id}::uuid IS NULL OR b.id = {branch_id})
                   AND EXISTS (SELECT 1 FROM daily_methods)
             )
             SELECT NULL::text AS tx_day, UPPER(payment_method) AS payment_method,
                    SUM(tx_count)::bigint AS tx_count, COALESCE(SUM(amount), 0)::float8 AS total_amount
             FROM daily_methods
             GROUP BY payment_method
             UNION ALL
             (SELECT tx_day::text AS tx_day, NULL, 0, COALESCE(SUM(amount), 0)::float8
              FROM chart_days
              GROUP BY tx_day
              ORDER BY tx_day DESC
              LIMIT 31)
             ORDER BY tx_day NULLS FIRST, total_amount DESC"
        )
        .select(),
        async {
            db::query!(
                "SELECT (
                            COALESCE((
                                SELECT SUM(amount)::float8 FROM incomes
                                WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                                  AND recorded_on >= COALESCE({sd}::date, CURRENT_DATE - 30)
                                  AND recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                            ), 0)
                            +
                            COALESCE((
                                SELECT SUM(oo.grand_total)::float8 FROM online_orders oo
                                WHERE oo.payment_status = 'paid'
                                  AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                                  AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                                  AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                            ), 0)
                        ) AS other_income,
                        COALESCE((
                            SELECT SUM(amount)::float8 FROM expenses
                            WHERE status = 'approved'
                              AND ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                              AND recorded_on >= COALESCE({sd}::date, CURRENT_DATE - 30)
                              AND recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                        ), 0) AS approved_expense"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
        async {
            db::query!(
                "SELECT tx_day,
                        COALESCE(SUM(inc_amt), 0)::float8 AS inc_amt,
                        COALESCE(SUM(exp_amt), 0)::float8 AS exp_amt
                 FROM (
                     SELECT recorded_on::text AS tx_day, amount::float8 AS inc_amt, 0::float8 AS exp_amt
                     FROM incomes
                     WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                       AND recorded_on >= COALESCE({sd}::date, CURRENT_DATE - 30)
                       AND recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                     UNION ALL
                     SELECT (COALESCE(oo.updated_at, oo.created_at) AT TIME ZONE 'Asia/Jakarta')::date::text AS tx_day,
                            COALESCE(oo.grand_total, 0)::float8 AS inc_amt,
                            0::float8 AS exp_amt
                     FROM online_orders oo
                     WHERE oo.payment_status = 'paid'
                       AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                       AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                       AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                     UNION ALL
                     SELECT recorded_on::text AS tx_day, 0::float8 AS inc_amt, amount::float8 AS exp_amt
                     FROM expenses
                     WHERE status = 'approved'
                       AND ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                       AND recorded_on >= COALESCE({sd}::date, CURRENT_DATE - 30)
                       AND recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                 ) t
                 GROUP BY tx_day
                 ORDER BY tx_day DESC
                 LIMIT 31"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let mapped: Vec<FinanceLedgerRow> = ledger_rows
        .into_iter()
        .map(|r| FinanceLedgerRow {
            id: r.try_get("id").unwrap_or_default(),
            entry_type: r.try_get("entry_type").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            category: r.try_get("category").unwrap_or_default(),
            description: r.try_get("description").unwrap_or_default(),
            amount: r.try_get("amount").unwrap_or(0.0),
            status: r.try_get("status").unwrap_or_default(),
            tx_date: r.try_get("tx_date").unwrap_or_default(),
        })
        .collect();
    let filtered_total = filtered_count_res?;
    let mut total_count = if has_detail_filter {
        filtered_total.unwrap_or(0)
    } else {
        other_entry_count?.unwrap_or(0)
    };
    let mut inv_rev = 0.0_f64;
    let mut deposit_topup_collected = 0.0_f64;
    let mut method_breakdown = Vec::new();
    let mut day_map: std::collections::BTreeMap<String, (f64, f64)> = std::collections::BTreeMap::new();

    for row in payment_totals? {
        let amount: f64 = row.try_get("total_amount")?;
        if let Some(day) = row.try_get::<Option<String>>("tx_day")? {
            day_map.entry(day).or_insert((0.0, 0.0)).0 += amount;
        } else {
            let tx_count: i64 = row.try_get("tx_count")?;
            let method: String = row.try_get("payment_method")?;
            if !has_detail_filter {
                total_count += tx_count;
            }
            if method.eq_ignore_ascii_case(crate::support::payment_method::DEPOSIT_TOPUP_METHOD) {
                // Kept out of invoice revenue; it is a liability and shown separately.
                deposit_topup_collected += amount;
                continue;
            }
            if !method.eq_ignore_ascii_case(crate::support::payment_method::MEMBER_REWARD_METHOD) {
                inv_rev += amount;
            }
            method_breakdown.push(PaymentMethodSummaryRow {
                payment_method: method,
                tx_count,
                total_amount: amount,
            });
        }
    }
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    let other_inc = ie_sum_row
        .as_ref()
        .and_then(|r| r.try_get::<f64>("other_income").ok())
        .unwrap_or(0.0);
    let exp = ie_sum_row
        .as_ref()
        .and_then(|r| r.try_get::<f64>("approved_expense").ok())
        .unwrap_or(0.0);

    for r in ie_daily_rows {
        let day: String = r.try_get("tx_day").unwrap_or_default();
        let inc: f64 = r.try_get("inc_amt").unwrap_or(0.0);
        let e: f64 = r.try_get("exp_amt").unwrap_or(0.0);
        if !day.is_empty() {
            let entry = day_map.entry(day).or_insert((0.0, 0.0));
            entry.0 += inc;
            entry.1 += e;
        }
    }
    let chart_series: Vec<FinanceChartPoint> = day_map
        .into_iter()
        .map(|(date, (income, expense))| FinanceChartPoint {
            date,
            income,
            expense,
            net: income - expense,
        })
        .collect();

    Ok(FinanceReportData {
        rows,
        pagination,
        summary: FinanceReportSummary {
            invoice_revenue: inv_rev,
            deposit_topup_collected,
            other_income: other_inc,
            approved_expense: exp,
            net_cashflow: inv_rev + other_inc - exp,
        },
        chart_series,
        method_breakdown,
    })
}

pub async fn get_inventory_report(
    warehouse_id: Option<Uuid>,
    warehouse_ids: &[Uuid],
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<InventoryReportData> {
    get_inventory_report_filtered(
        warehouse_id,
        warehouse_ids,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_inventory_report_filtered(
    warehouse_id: Option<Uuid>,
    warehouse_ids: &[Uuid],
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<InventoryReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();

    let (rows, sum_row, wh_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT ps.id::text AS id, COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(w.name, '-') AS warehouse_name,
                        ps.on_hand_qty, ps.reserved_qty,
                        COALESCE(p.min_stock, 0) AS min_stock,
                        (ps.on_hand_qty * COALESCE(p.purchase_price, 0))::float8 AS stock_value
                 FROM product_stocks ps
                 LEFT JOIN products p ON p.id = ps.product_id
                 LEFT JOIN warehouses w ON w.id = ps.warehouse_id
                 WHERE ps.warehouse_id IN (SELECT value::uuid FROM jsonb_array_elements_text({warehouse_ids}::jsonb) AS allowed(value))
                   AND ({warehouse_id}::uuid IS NULL OR ps.warehouse_id = {warehouse_id})
                   AND ({search_like}::text IS NULL OR COALESCE(p.sku, '') ILIKE {search_like} OR COALESCE(p.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL
                        OR ({status_filter} = 'low' AND ps.on_hand_qty <= COALESCE(p.min_stock, 0))
                        OR ({status_filter} = 'empty' AND ps.on_hand_qty <= 0)
                        OR ({status_filter} = 'available' AND ps.on_hand_qty > COALESCE(p.min_stock, 0)))
                 ORDER BY p.name ASC, w.name ASC, ps.id ASC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_skus,
                        COALESCE(SUM(ps.on_hand_qty), 0)::bigint AS total_units,
                        COALESCE(SUM(ps.on_hand_qty * COALESCE(p.purchase_price, 0)), 0)::float8 AS total_asset_value,
                        COUNT(*) FILTER (WHERE ps.on_hand_qty <= COALESCE(p.min_stock, 0))::bigint AS low_stock_count
                 FROM product_stocks ps
                 LEFT JOIN products p ON p.id = ps.product_id
                 WHERE ps.warehouse_id IN (SELECT value::uuid FROM jsonb_array_elements_text({warehouse_ids}::jsonb) AS allowed(value))
                   AND ({warehouse_id}::uuid IS NULL OR ps.warehouse_id = {warehouse_id})
                   AND ({search_like}::text IS NULL OR COALESCE(p.sku, '') ILIKE {search_like} OR COALESCE(p.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL
                        OR ({status_filter} = 'low' AND ps.on_hand_qty <= COALESCE(p.min_stock, 0))
                        OR ({status_filter} = 'empty' AND ps.on_hand_qty <= 0)
                        OR ({status_filter} = 'available' AND ps.on_hand_qty > COALESCE(p.min_stock, 0)))"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
        async {
            db::query!(
                "SELECT id::text AS id, name FROM warehouses WHERE is_active = TRUE AND deleted_at IS NULL
                 AND id IN (SELECT value::uuid FROM jsonb_array_elements_text({warehouse_ids}::jsonb) AS allowed(value)) ORDER BY name ASC, id ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let mapped: Vec<InventoryReportRow> = rows
        .into_iter()
        .map(|r| InventoryReportRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_else(|_| "-".to_string()),
            on_hand_qty: r.try_get("on_hand_qty").unwrap_or(0),
            reserved_qty: r.try_get("reserved_qty").unwrap_or(0),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            stock_value: r.try_get("stock_value").unwrap_or(0.0),
        })
        .collect();
    let total_count = sum_row
        .as_ref()
        .and_then(|r| r.try_get::<i64>("total_skus").ok())
        .unwrap_or(0);
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    let summary = match sum_row {
        Some(r) => InventoryReportSummary {
            total_skus: r.try_get("total_skus").unwrap_or(0),
            total_units: r.try_get("total_units").unwrap_or(0),
            total_asset_value: r.try_get("total_asset_value").unwrap_or(0.0),
            low_stock_count: r.try_get("low_stock_count").unwrap_or(0),
        },
        None => InventoryReportSummary {
            total_skus: 0,
            total_units: 0,
            total_asset_value: 0.0,
            low_stock_count: 0,
        },
    };

    let warehouses = wh_rows
        .into_iter()
        .map(|r| ReportOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
        })
        .collect();

    Ok(InventoryReportData {
        rows,
        pagination,
        summary,
        warehouses,
    })
}

pub async fn get_visits_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<VisitReportData> {
    get_visits_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_visits_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<VisitReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();
    let cat_filter = detail.category.as_deref();

    let (rows, sum_row, pat_count) = tokio::join!(
        async {
            db::query!(
                "SELECT v.id::text AS id, v.queue_number,
                        COALESCE(p.name, '-') AS patient_name,
                        COALESCE(p.patient_code, '-') AS patient_code,
                        COALESCE(b.name, '-') AS branch_name,
                        v.purpose AS visit_type, v.poli_name, v.status,
                        to_char(v.created_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS created_at
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 LEFT JOIN branches b ON b.id = v.branch_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND v.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND v.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL
                        OR COALESCE(p.name, '') ILIKE {search_like}
                        OR COALESCE(p.patient_code, '') ILIKE {search_like}
                        OR COALESCE(v.poli_name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR v.status = {status_filter})
                   AND ({cat_filter}::text IS NULL OR v.purpose = {cat_filter})
                 ORDER BY v.created_at DESC, v.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_visits,
                        COUNT(*) FILTER (WHERE v.status = 'completed')::bigint AS completed_visits,
                        COUNT(*) FILTER (WHERE v.status IN ('registered', 'waiting', 'in_examination', 'examined', 'in_treatment'))::bigint AS active_visits
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND v.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND v.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL
                        OR COALESCE(p.name, '') ILIKE {search_like}
                        OR COALESCE(p.patient_code, '') ILIKE {search_like}
                        OR COALESCE(v.poli_name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL OR v.status = {status_filter})
                   AND ({cat_filter}::text IS NULL OR v.purpose = {cat_filter})"
            )
            .select()
            .await
        },
        async {
            db::query!(
                "SELECT COUNT(*) FROM patients
                 WHERE deleted_at IS NULL
                   AND ({branch_id}::uuid IS NULL OR origin_branch_id = {branch_id})"
            )
            .scalar::<i64>()
            .await
        },
    );

    let mapped: Vec<VisitReportRow> = rows?
        .into_iter()
        .map(|r| VisitReportRow {
            id: r.try_get("id").unwrap_or_default(),
            queue_number: queue_code(
                r.try_get::<Option<String>>("poli_name").ok().flatten().as_deref(),
                r.try_get("queue_number").unwrap_or(0),
            ),
            patient_name: r.try_get("patient_name").unwrap_or_else(|_| "-".to_string()),
            patient_code: r.try_get("patient_code").unwrap_or_else(|_| "-".to_string()),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            visit_type: r.try_get("visit_type").unwrap_or_default(),
            poli_name: r.try_get::<Option<String>>("poli_name").ok().flatten(),
            status: r.try_get("status").unwrap_or_default(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();
    let sum_row = sum_row?.into_iter().next();
    let total_count = sum_row
        .as_ref()
        .and_then(|r| r.try_get("total_visits").ok())
        .unwrap_or(0);
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    let summary = VisitReportSummary {
        total_visits: total_count,
        completed_visits: sum_row
            .as_ref()
            .and_then(|r| r.try_get("completed_visits").ok())
            .unwrap_or(0),
        active_visits: sum_row
            .as_ref()
            .and_then(|r| r.try_get("active_visits").ok())
            .unwrap_or(0),
        total_patients: pat_count?.unwrap_or(0),
    };

    Ok(VisitReportData {
        rows,
        pagination,
        summary,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyDetailRow {
    pub id: String,
    pub bill_number: String,
    pub sale_type: String,
    pub customer_name: String,
    pub product_name: String,
    pub qty: i32,
    pub unit_price: f64,
    pub subtotal: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatmentDetailRow {
    pub id: String,
    pub order_number: String,
    pub patient_name: String,
    pub treatment_name: String,
    pub executor_name: String,
    pub price: f64,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationDetailRow {
    pub id: String,
    pub document_number: String,
    pub warehouse_name: String,
    pub sku: String,
    pub product_name: String,
    pub movement_type: String,
    pub qty_delta: i32,
    pub balance_after: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PayrollReportRow {
    pub id: String,
    pub employee_code: String,
    pub name: String,
    pub branch_name: String,
    pub department_name: String,
    pub commission_count: i64,
    pub earned_commission: f64,
    pub paid_commission: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceReportRow {
    pub id: String,
    pub employee_code: String,
    pub name: String,
    pub branch_name: String,
    pub department_name: String,
    pub shift_count: i64,
    pub duty_count: i64,
    pub last_activity: Option<String>,
    pub is_active: bool,
}

#[derive(db::FromRow, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomeReportRow {
    pub id: String,
    pub source_label: String,
    pub document_number: String,
    pub category: String,
    pub description: String,
    pub amount: f64,
    pub tx_date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionReportRow {
    pub id: String,
    pub invoice_number: String,
    pub patient_name: String,
    pub branch_name: String,
    pub status: String,
    pub subtotal: f64,
    pub discount_amount: f64,
    /// Why a manual discount was granted. `None` when the discount came from a promotion, which
    /// names itself on the invoice line instead.
    pub discount_reason: Option<String>,
    pub grand_total: f64,
    pub paid_amount: f64,
    pub balance_due: f64,
    pub issued_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionChartPoint {
    pub date: String,
    pub tx_count: i64,
    pub grand_total: f64,
    pub paid_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionReportSummary {
    pub total_invoices: i64,
    pub total_grand: f64,
    pub total_paid: f64,
    pub total_outstanding: f64,
    pub paid_count: i64,
    pub unpaid_count: i64,
}

pub struct TransactionReportData {
    pub rows: Vec<TransactionReportRow>,
    pub pagination: ReportPagination,
    pub summary: TransactionReportSummary,
    pub chart_series: Vec<TransactionChartPoint>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseReportRow {
    pub id: String,
    pub document_number: String,
    pub branch_name: String,
    pub category: String,
    pub description: String,
    pub amount: f64,
    pub status: String,
    pub expense_date: String,
}

pub async fn get_pharmacy_detail_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<PharmacyDetailRow>, ReportPagination)> {
    get_pharmacy_detail_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_pharmacy_detail_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<PharmacyDetailRow>, ReportPagination)> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let cat_filter = detail.category.as_deref();

    let (rows, total_count) = tokio::join!(
        async {
            db::query!(
                "SELECT poi.id::text AS id, po.bill_number, po.sale_type, po.customer_name,
                        poi.product_name_snapshot AS product_name,
                        poi.qty,
                        COALESCE(poi.unit_price_snapshot, 0)::float8 AS unit_price,
                        COALESCE(poi.subtotal, 0)::float8 AS subtotal,
                        to_char(po.created_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS created_at
                 FROM pharmacy_order_items poi
                 INNER JOIN pharmacy_orders po ON po.id = poi.pharmacy_order_id
                 WHERE ({branch_id}::uuid IS NULL OR po.branch_id = {branch_id})
                   AND po.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND po.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL
                        OR po.bill_number ILIKE {search_like}
                        OR po.customer_name ILIKE {search_like}
                        OR poi.product_name_snapshot ILIKE {search_like})
                   AND ({cat_filter}::text IS NULL
                        OR ({cat_filter} = 'direct' AND po.sale_type IN ('direct', 'direct_sale'))
                        OR ({cat_filter} = 'prescription' AND po.sale_type NOT IN ('direct', 'direct_sale'))
                        OR ({cat_filter} NOT IN ('direct', 'prescription') AND po.sale_type = {cat_filter}))
                 ORDER BY po.created_at DESC, poi.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM pharmacy_order_items poi
                 INNER JOIN pharmacy_orders po ON po.id = poi.pharmacy_order_id
                 WHERE ({branch_id}::uuid IS NULL OR po.branch_id = {branch_id})
                   AND po.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND po.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({search_like}::text IS NULL
                        OR po.bill_number ILIKE {search_like}
                        OR po.customer_name ILIKE {search_like}
                        OR poi.product_name_snapshot ILIKE {search_like})
                   AND ({cat_filter}::text IS NULL
                        OR ({cat_filter} = 'direct' AND po.sale_type IN ('direct', 'direct_sale'))
                        OR ({cat_filter} = 'prescription' AND po.sale_type NOT IN ('direct', 'direct_sale'))
                        OR ({cat_filter} NOT IN ('direct', 'prescription') AND po.sale_type = {cat_filter}))"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
    );

    let mapped: Vec<PharmacyDetailRow> = rows
        .into_iter()
        .map(|r| PharmacyDetailRow {
            id: r.try_get("id").unwrap_or_default(),
            bill_number: r.try_get("bill_number").unwrap_or_default(),
            sale_type: r.try_get("sale_type").unwrap_or_default(),
            customer_name: r.try_get("customer_name").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            qty: r.try_get("qty").unwrap_or(0),
            unit_price: r.try_get("unit_price").unwrap_or(0.0),
            subtotal: r.try_get("subtotal").unwrap_or(0.0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    Ok((rows, pagination))
}

pub async fn get_treatments_detail_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<TreatmentDetailRow>, ReportPagination)> {
    get_treatments_detail_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_treatments_detail_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<TreatmentDetailRow>, ReportPagination)> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();

    let (rows, total_count) = tokio::join!(
        async {
            db::query!(
                "SELECT toi.id::text AS id, tord.order_number,
                        COALESCE(p.name, '-') AS patient_name,
                        COALESCE(t.name, '-') AS treatment_name,
                        COALESCE(ex.name, doc.name, '-') AS executor_name,
                        COALESCE(toi.subtotal, 0)::float8 AS price,
                        toi.status,
                        to_char(tord.created_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS created_at
                 FROM treatment_order_items toi
                 INNER JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 LEFT JOIN patients p ON p.id = tord.patient_id
                 LEFT JOIN treatments t ON t.id = toi.treatment_id
                 LEFT JOIN users ex ON ex.id = toi.assigned_executor_id
                 LEFT JOIN users doc ON doc.id = tord.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR tord.branch_id = {branch_id})
                   AND tord.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND tord.status NOT IN ('draft', 'cancelled')
                   AND NOT (
                       tord.status IN ('ordered', 'pending') AND EXISTS (
                           SELECT 1 FROM medical_records mr
                           WHERE mr.visit_id = tord.visit_id AND mr.status = 'draft'
                       )
                   )
                   AND tord.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({status_filter}::text IS NULL OR toi.status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR tord.order_number ILIKE {search_like}
                        OR COALESCE(p.name, '') ILIKE {search_like}
                        OR COALESCE(t.name, '') ILIKE {search_like}
                        OR COALESCE(ex.name, doc.name, '') ILIKE {search_like})
                 ORDER BY tord.created_at DESC, toi.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM treatment_order_items toi
                 INNER JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 LEFT JOIN patients p ON p.id = tord.patient_id
                 LEFT JOIN treatments t ON t.id = toi.treatment_id
                 LEFT JOIN users ex ON ex.id = toi.assigned_executor_id
                 LEFT JOIN users doc ON doc.id = tord.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR tord.branch_id = {branch_id})
                   AND tord.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND tord.status NOT IN ('draft', 'cancelled')
                   AND NOT (
                       tord.status IN ('ordered', 'pending') AND EXISTS (
                           SELECT 1 FROM medical_records mr
                           WHERE mr.visit_id = tord.visit_id AND mr.status = 'draft'
                       )
                   )
                   AND tord.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({status_filter}::text IS NULL OR toi.status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR tord.order_number ILIKE {search_like}
                        OR COALESCE(p.name, '') ILIKE {search_like}
                        OR COALESCE(t.name, '') ILIKE {search_like}
                        OR COALESCE(ex.name, doc.name, '') ILIKE {search_like})"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
    );

    let mapped: Vec<TreatmentDetailRow> = rows?
        .into_iter()
        .map(|r| TreatmentDetailRow {
            id: r.try_get("id").unwrap_or_default(),
            order_number: r.try_get("order_number").unwrap_or_default(),
            patient_name: r.try_get("patient_name").unwrap_or_else(|_| "-".to_string()),
            treatment_name: r.try_get("treatment_name").unwrap_or_else(|_| "-".to_string()),
            executor_name: r.try_get("executor_name").unwrap_or_else(|_| "-".to_string()),
            price: r.try_get("price").unwrap_or(0.0),
            status: r.try_get("status").unwrap_or_default(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    Ok((rows, pagination))
}

pub async fn get_mutations_detail_report(
    warehouse_id: Option<Uuid>,
    warehouse_ids: &[Uuid],
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<MutationDetailRow>, ReportPagination, Vec<ReportOption>)> {
    get_mutations_detail_report_filtered(
        warehouse_id,
        warehouse_ids,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_mutations_detail_report_filtered(
    warehouse_id: Option<Uuid>,
    warehouse_ids: &[Uuid],
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<MutationDetailRow>, ReportPagination, Vec<ReportOption>)> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let cat_filter = detail.category.as_deref();

    let (rows, total_count, wh_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT sm.id::text AS id, sm.document_number,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        sm.movement_type, sm.qty_delta, sm.balance_after,
                        to_char(sm.created_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS created_at
                 FROM stock_movements sm
                 LEFT JOIN warehouses w ON w.id = sm.warehouse_id
                 LEFT JOIN products p ON p.id = sm.product_id
                 WHERE ({warehouse_id}::uuid IS NULL OR sm.warehouse_id = {warehouse_id})
                   AND sm.warehouse_id IN (SELECT value::uuid FROM jsonb_array_elements_text({warehouse_ids}::jsonb) AS allowed(value))
                   AND sm.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND sm.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({cat_filter}::text IS NULL OR sm.movement_type = {cat_filter})
                   AND ({search_like}::text IS NULL
                        OR sm.document_number ILIKE {search_like}
                        OR COALESCE(p.sku, '') ILIKE {search_like}
                        OR COALESCE(p.name, '') ILIKE {search_like})
                 ORDER BY sm.created_at DESC, sm.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM stock_movements sm
                 LEFT JOIN products p ON p.id = sm.product_id
                 WHERE ({warehouse_id}::uuid IS NULL OR sm.warehouse_id = {warehouse_id})
                   AND sm.warehouse_id IN (SELECT value::uuid FROM jsonb_array_elements_text({warehouse_ids}::jsonb) AS allowed(value))
                   AND sm.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                   AND sm.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                   AND ({cat_filter}::text IS NULL OR sm.movement_type = {cat_filter})
                   AND ({search_like}::text IS NULL
                        OR sm.document_number ILIKE {search_like}
                        OR COALESCE(p.sku, '') ILIKE {search_like}
                        OR COALESCE(p.name, '') ILIKE {search_like})"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
        async {
            db::query!("SELECT id::text AS id, name FROM warehouses WHERE is_active = TRUE AND deleted_at IS NULL
                 AND id IN (SELECT value::uuid FROM jsonb_array_elements_text({warehouse_ids}::jsonb) AS allowed(value)) ORDER BY name ASC, id ASC")
                .select()
                .await
                .unwrap_or_default()
        },
    );

    let mapped: Vec<MutationDetailRow> = rows
        .into_iter()
        .map(|r| MutationDetailRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_else(|_| "-".to_string()),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            movement_type: r.try_get("movement_type").unwrap_or_default(),
            qty_delta: r.try_get("qty_delta").unwrap_or(0),
            balance_after: r.try_get("balance_after").unwrap_or(0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    let warehouses = wh_rows
        .into_iter()
        .map(|r| ReportOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
        })
        .collect();

    Ok((rows, pagination, warehouses))
}

pub async fn get_payroll_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<PayrollReportRow>, ReportPagination)> {
    get_payroll_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_payroll_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<PayrollReportRow>, ReportPagination)> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();

    let (rows, total_count) = tokio::join!(
        async {
            db::query!(
                "WITH roster AS (
                     SELECT e.id, e.employee_code, e.name, e.branch_id, e.department_id, e.user_id
                     FROM employees e
                     WHERE e.deleted_at IS NULL
                       AND ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                     UNION ALL
                     SELECT u.id,
                            COALESCE(NULLIF(u.username, ''), 'USR') AS employee_code,
                            u.name,
                            COALESCE(u.default_branch_id, (
                                SELECT c2.branch_id FROM commissions c2
                                WHERE c2.employee_user_id = u.id
                                ORDER BY c2.created_at DESC LIMIT 1
                            )) AS branch_id,
                            NULL::uuid AS department_id,
                            u.id AS user_id
                     FROM users u
                     WHERE u.deleted_at IS NULL
                       AND NOT EXISTS (
                           SELECT 1 FROM employees e2
                           WHERE e2.user_id = u.id AND e2.deleted_at IS NULL
                       )
                       AND EXISTS (
                           SELECT 1 FROM commissions c
                           WHERE c.employee_user_id = u.id
                             AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                             AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                             AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                       )
                 ),
                 enriched AS (
                     SELECT r.id, r.employee_code, r.name, r.branch_id, r.department_id, r.user_id,
                            COALESCE(b.name, '-') AS branch_name,
                            COALESCE(d.name, 'Dokter / Staf') AS department_name
                     FROM roster r
                     LEFT JOIN branches b ON b.id = r.branch_id
                     LEFT JOIN departments d ON d.id = r.department_id
                     WHERE ({search_like}::text IS NULL
                            OR r.employee_code ILIKE {search_like}
                            OR r.name ILIKE {search_like}
                            OR COALESCE(d.name, 'Dokter / Staf') ILIKE {search_like})
                       AND ({status_filter}::text IS NULL
                            OR ({status_filter} = 'has_commission' AND r.user_id IS NOT NULL AND EXISTS (
                                SELECT 1 FROM commissions c
                                WHERE c.employee_user_id = r.user_id
                                  AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                                  AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                                  AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                            ))
                            OR ({status_filter} = 'no_commission' AND (r.user_id IS NULL OR NOT EXISTS (
                                SELECT 1 FROM commissions c
                                WHERE c.employee_user_id = r.user_id
                                  AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                                  AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                                  AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                            ))))
                 ),
                 paged_emp AS (
                     SELECT id, employee_code, name, branch_name, department_name, user_id
                     FROM enriched
                     ORDER BY name ASC, id ASC
                     LIMIT {limit} OFFSET {offset}
                 ),
                 comm_agg AS (
                     SELECT c.employee_user_id,
                            COUNT(*)::bigint AS commission_count,
                            COALESCE(SUM(c.commission_amount) FILTER (WHERE c.status = 'earned'), 0)::float8 AS earned_commission,
                            COALESCE(SUM(c.commission_amount) FILTER (WHERE c.status = 'paid'), 0)::float8 AS paid_commission
                     FROM commissions c
                     WHERE c.employee_user_id IN (SELECT user_id FROM paged_emp WHERE user_id IS NOT NULL)
                       AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                       AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                       AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                     GROUP BY c.employee_user_id
                 )
                 SELECT pe.id::text AS id, pe.employee_code, pe.name,
                        pe.branch_name, pe.department_name,
                        COALESCE(ca.commission_count, 0)::bigint AS commission_count,
                        COALESCE(ca.earned_commission, 0)::float8 AS earned_commission,
                        COALESCE(ca.paid_commission, 0)::float8 AS paid_commission
                 FROM paged_emp pe
                 LEFT JOIN comm_agg ca ON ca.employee_user_id = pe.user_id
                 ORDER BY pe.name ASC, pe.id ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "WITH roster AS (
                     SELECT e.id, e.employee_code, e.name, e.department_id, e.user_id
                     FROM employees e
                     WHERE e.deleted_at IS NULL
                       AND ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                     UNION ALL
                     SELECT u.id,
                            COALESCE(NULLIF(u.username, ''), 'USR') AS employee_code,
                            u.name,
                            NULL::uuid AS department_id,
                            u.id AS user_id
                     FROM users u
                     WHERE u.deleted_at IS NULL
                       AND NOT EXISTS (
                           SELECT 1 FROM employees e2
                           WHERE e2.user_id = u.id AND e2.deleted_at IS NULL
                       )
                       AND EXISTS (
                           SELECT 1 FROM commissions c
                           WHERE c.employee_user_id = u.id
                             AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                             AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                             AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                       )
                 )
                 SELECT COUNT(*)::bigint
                 FROM roster r
                 LEFT JOIN departments d ON d.id = r.department_id
                 WHERE ({search_like}::text IS NULL
                        OR r.employee_code ILIKE {search_like}
                        OR r.name ILIKE {search_like}
                        OR COALESCE(d.name, 'Dokter / Staf') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL
                        OR ({status_filter} = 'has_commission' AND r.user_id IS NOT NULL AND EXISTS (
                            SELECT 1 FROM commissions c
                            WHERE c.employee_user_id = r.user_id
                              AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                              AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                              AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                        ))
                        OR ({status_filter} = 'no_commission' AND (r.user_id IS NULL OR NOT EXISTS (
                            SELECT 1 FROM commissions c
                            WHERE c.employee_user_id = r.user_id
                              AND ({branch_id}::uuid IS NULL OR c.branch_id = {branch_id})
                              AND c.created_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                              AND c.created_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                        ))))"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
    );

    let mapped: Vec<PayrollReportRow> = rows
        .into_iter()
        .map(|r| PayrollReportRow {
            id: r.try_get("id").unwrap_or_default(),
            employee_code: r.try_get("employee_code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            department_name: r.try_get("department_name").unwrap_or_else(|_| "-".to_string()),
            commission_count: r.try_get("commission_count").unwrap_or(0),
            earned_commission: r.try_get("earned_commission").unwrap_or(0.0),
            paid_commission: r.try_get("paid_commission").unwrap_or(0.0),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    Ok((rows, pagination))
}

pub async fn get_attendance_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<AttendanceReportRow>, ReportPagination)> {
    get_attendance_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_attendance_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<AttendanceReportRow>, ReportPagination)> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let sd = start_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let ed = end_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let (start_ts, end_ts) = date_bounds(start_date, end_date);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();

    let (rows, total_count) = tokio::join!(
        async {
            db::query!(
                "WITH paged_emp AS (
                     SELECT e.id, e.employee_code, e.name, e.branch_id, e.department_id, e.user_id, e.is_active
                     FROM employees e
                     LEFT JOIN departments d ON d.id = e.department_id
                     WHERE e.deleted_at IS NULL
                       AND ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                       AND ({search_like}::text IS NULL
                            OR e.employee_code ILIKE {search_like}
                            OR e.name ILIKE {search_like}
                            OR COALESCE(d.name, '') ILIKE {search_like})
                       AND ({status_filter}::text IS NULL
                            OR ({status_filter} = 'active' AND e.is_active = TRUE)
                            OR ({status_filter} = 'inactive' AND e.is_active = FALSE))
                     ORDER BY e.name ASC, e.id ASC
                     LIMIT {limit} OFFSET {offset}
                 ),
                 shift_agg AS (
                     SELECT cs.cashier_id, COUNT(*)::bigint AS shift_count
                     FROM cashier_sessions cs
                     WHERE cs.cashier_id IN (SELECT user_id FROM paged_emp WHERE user_id IS NOT NULL)
                       AND ({branch_id}::uuid IS NULL OR cs.branch_id = {branch_id})
                       AND cs.opened_at >= COALESCE({start_ts}::timestamptz, '-infinity'::timestamptz)
                       AND cs.opened_at <= COALESCE({end_ts}::timestamptz, 'infinity'::timestamptz)
                     GROUP BY cs.cashier_id
                 ),
                 duty_agg AS (
                     SELECT dd.doctor_id, COUNT(*)::bigint AS duty_count
                     FROM doctor_duty_sessions dd
                     WHERE dd.doctor_id IN (SELECT user_id FROM paged_emp WHERE user_id IS NOT NULL)
                       AND ({branch_id}::uuid IS NULL OR dd.branch_id = {branch_id})
                       AND dd.duty_date >= COALESCE({sd}::date, '1900-01-01'::date)
                       AND dd.duty_date <= COALESCE({ed}::date, '2999-12-31'::date)
                     GROUP BY dd.doctor_id
                 )
                 SELECT pe.id::text AS id, pe.employee_code, pe.name,
                        COALESCE(b.name, '-') AS branch_name,
                        COALESCE(d.name, '-') AS department_name,
                        COALESCE(sa.shift_count, 0)::bigint AS shift_count,
                        COALESCE(da.duty_count, 0)::bigint AS duty_count,
                        u.last_login_at::text AS last_activity,
                        pe.is_active
                 FROM paged_emp pe
                 LEFT JOIN branches b ON b.id = pe.branch_id
                 LEFT JOIN departments d ON d.id = pe.department_id
                 LEFT JOIN users u ON u.id = pe.user_id
                 LEFT JOIN shift_agg sa ON sa.cashier_id = pe.user_id
                 LEFT JOIN duty_agg da ON da.doctor_id = pe.user_id
                 ORDER BY pe.name ASC, pe.id ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint FROM employees e
                 LEFT JOIN departments d ON d.id = e.department_id
                 WHERE e.deleted_at IS NULL
                   AND ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                   AND ({search_like}::text IS NULL
                        OR e.employee_code ILIKE {search_like}
                        OR e.name ILIKE {search_like}
                        OR COALESCE(d.name, '') ILIKE {search_like})
                   AND ({status_filter}::text IS NULL
                        OR ({status_filter} = 'active' AND e.is_active = TRUE)
                        OR ({status_filter} = 'inactive' AND e.is_active = FALSE))"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
    );

    let mapped: Vec<AttendanceReportRow> = rows
        .into_iter()
        .map(|r| AttendanceReportRow {
            id: r.try_get("id").unwrap_or_default(),
            employee_code: r.try_get("employee_code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            department_name: r.try_get("department_name").unwrap_or_else(|_| "-".to_string()),
            shift_count: r.try_get("shift_count").unwrap_or(0),
            duty_count: r.try_get("duty_count").unwrap_or(0),
            last_activity: r.try_get::<Option<String>>("last_activity").ok().flatten(),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    Ok((rows, pagination))
}

pub async fn get_incomes_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<IncomeReportRow>, ReportPagination)> {
    get_incomes_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_incomes_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<IncomeReportRow>, ReportPagination)> {
    let (_, per, limit, _) = normalize_page(None, per_page);
    let page = page.unwrap_or(1).max(1);
    let offset = (page - 1).saturating_mul(per);
    let sd = start_date.map(str::trim).filter(|s| !s.is_empty());
    let ed = end_date.map(str::trim).filter(|s| !s.is_empty());
    let (pay_start, pay_end) = date_bounds_naive(start_date, end_date);
    let search_like = detail.search_like();
    let cat_filter = detail.category.as_deref();

    let total_count = db::query!(
        "SELECT
                (SELECT COUNT(*) FROM payments p
                 LEFT JOIN patients pat ON pat.id = p.patient_id
                 WHERE ({branch_id}::uuid IS NULL OR p.branch_id = {branch_id})
                   AND p.status = 'succeeded'
                   AND p.paid_at >= {pay_start}::timestamp
                   AND p.paid_at <= {pay_end}::timestamp
                   AND ({cat_filter}::text IS NULL OR {cat_filter} = 'cashier')
                   AND ({search_like}::text IS NULL
                        OR p.payment_number ILIKE {search_like}
                        OR UPPER(p.payment_method) ILIKE {search_like}
                        OR COALESCE(pat.name, 'Walk-in') ILIKE {search_like}))
                +
                (SELECT COUNT(*) FROM incomes i
                 LEFT JOIN income_categories ic ON ic.id = i.category_id
                 WHERE ({branch_id}::uuid IS NULL OR i.branch_id = {branch_id})
                   AND i.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                   AND i.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                   AND ({cat_filter}::text IS NULL OR {cat_filter} = 'other')
                   AND ({search_like}::text IS NULL
                        OR i.invoice_number ILIKE {search_like}
                        OR COALESCE(ic.name, 'Umum') ILIKE {search_like}
                        OR i.title ILIKE {search_like}))
                +
                (SELECT COUNT(*) FROM online_orders oo
                 WHERE oo.payment_status = 'paid'
                   AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                   AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                   AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                   AND ({cat_filter}::text IS NULL OR {cat_filter} = 'ecommerce')
                   AND ({search_like}::text IS NULL
                        OR oo.order_number ILIKE {search_like}
                        OR 'E-Commerce · Online' ILIKE {search_like}
                        OR oo.customer_name ILIKE {search_like}))"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let rows = if offset < total_count {
        db::query!(
            "WITH page_keys AS MATERIALIZED (
                (SELECT p.id, p.paid_at AS sort_date, 1 AS src_kind
                FROM payments p
                LEFT JOIN patients pat ON pat.id = p.patient_id
                WHERE ({branch_id}::uuid IS NULL OR p.branch_id = {branch_id})
                  AND p.status = 'succeeded'
                  AND p.paid_at >= {pay_start}::timestamp
                  AND p.paid_at <= {pay_end}::timestamp
                  AND ({cat_filter}::text IS NULL OR {cat_filter} = 'cashier')
                  AND ({search_like}::text IS NULL
                       OR p.payment_number ILIKE {search_like}
                       OR UPPER(p.payment_method) ILIKE {search_like}
                       OR COALESCE(pat.name, 'Walk-in') ILIKE {search_like})
                ORDER BY p.paid_at DESC, p.id DESC)
                UNION ALL
                (SELECT i.id, i.recorded_on::timestamp AS sort_date, 2 AS src_kind
                FROM incomes i
                LEFT JOIN income_categories ic ON ic.id = i.category_id
                WHERE ({branch_id}::uuid IS NULL OR i.branch_id = {branch_id})
                  AND i.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                  AND i.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                  AND ({cat_filter}::text IS NULL OR {cat_filter} = 'other')
                  AND ({search_like}::text IS NULL
                       OR i.invoice_number ILIKE {search_like}
                       OR COALESCE(ic.name, 'Umum') ILIKE {search_like}
                       OR i.title ILIKE {search_like})
                ORDER BY sort_date DESC, i.id DESC)
                UNION ALL
                (SELECT oo.id, COALESCE(oo.updated_at, oo.created_at) AS sort_date, 3 AS src_kind
                FROM online_orders oo
                WHERE oo.payment_status = 'paid'
                  AND ({branch_id}::uuid IS NULL OR oo.company_id = (SELECT company_id FROM branches WHERE id = {branch_id}))
                  AND COALESCE(oo.updated_at, oo.created_at) >= {pay_start}::timestamp
                  AND COALESCE(oo.updated_at, oo.created_at) <= {pay_end}::timestamp
                  AND ({cat_filter}::text IS NULL OR {cat_filter} = 'ecommerce')
                  AND ({search_like}::text IS NULL
                       OR oo.order_number ILIKE {search_like}
                       OR 'E-Commerce · Online' ILIKE {search_like}
                       OR oo.customer_name ILIKE {search_like})
                ORDER BY sort_date DESC, oo.id DESC)
                ORDER BY sort_date DESC, id DESC, src_kind ASC
                LIMIT {limit} OFFSET {offset}
            )
            SELECT k.id::text AS id,
                   CASE k.src_kind
                       WHEN 1 THEN 'Pembayaran Kasir'
                       WHEN 3 THEN 'E-Commerce'
                       ELSE 'Pemasukan Lain'
                   END AS source_label,
                   COALESCE(p.payment_number, oo.order_number, i.invoice_number) AS document_number,
                   CASE k.src_kind
                       WHEN 1 THEN UPPER(p.payment_method)
                       WHEN 3 THEN 'E-Commerce · Online'
                       ELSE COALESCE(ic.name, 'Umum')
                   END AS category,
                   CASE k.src_kind
                       WHEN 1 THEN COALESCE(pat.name, 'Walk-in')
                       WHEN 3 THEN oo.customer_name
                       ELSE i.title
                   END AS description,
                   COALESCE(p.amount, oo.grand_total, i.amount, 0)::float8 AS amount,
                   COALESCE(
                       to_char(p.paid_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00'),
                       to_char(COALESCE(oo.updated_at, oo.created_at) AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00'),
                       i.recorded_on::text
                   ) AS tx_date
            FROM page_keys k
            LEFT JOIN payments p ON k.src_kind = 1 AND p.id = k.id
            LEFT JOIN incomes i ON k.src_kind = 2 AND i.id = k.id
            LEFT JOIN online_orders oo ON k.src_kind = 3 AND oo.id = k.id
            LEFT JOIN patients pat ON pat.id = p.patient_id
            LEFT JOIN income_categories ic ON ic.id = i.category_id
            ORDER BY k.sort_date DESC, k.id DESC, k.src_kind ASC"
        )
        .select_as::<IncomeReportRow>()
        .await?
    } else {
        Vec::new()
    };
    let (rows, pagination) = finish_page(rows, page, per, total_count);

    Ok((rows, pagination))
}

pub async fn get_transactions_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<TransactionReportData> {
    get_transactions_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_transactions_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<TransactionReportData> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let (start_ts_owned, end_ts_owned) = date_bounds_naive(start_date, end_date);
    let start_ts = start_ts_owned.as_str();
    let end_ts = end_ts_owned.as_str();
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();
    let method_filter = detail.method.as_deref();
    let has_detail_filter = !detail.is_empty();

    if has_detail_filter {
        let (rows, sum_row) = tokio::join!(
            db::query!(
                "SELECT inv.id::text AS id, inv.invoice_number,
                        COALESCE(p.name, 'Pelanggan Walk-in') AS patient_name,
                        COALESCE(b.name, '-') AS branch_name,
                        inv.status,
                        COALESCE(inv.subtotal, 0)::float8 AS subtotal,
                        COALESCE(inv.discount_total, 0)::float8 AS discount_amount,
                        inv.discount_reason,
                        COALESCE(inv.grand_total, 0)::float8 AS grand_total,
                        COALESCE(inv.paid_amount, 0)::float8 AS paid_amount,
                        GREATEST(COALESCE(inv.grand_total, 0) - COALESCE(inv.paid_amount, 0), 0)::float8 AS balance_due,
                        to_char(inv.issued_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS issued_at
                 FROM invoices inv
                 LEFT JOIN patients p ON p.id = inv.patient_id
                 LEFT JOIN branches b ON b.id = inv.branch_id
                 WHERE ({branch_id}::uuid IS NULL OR inv.branch_id = {branch_id})
                   AND inv.issued_at >= {start_ts}::timestamp
                   AND inv.issued_at <= {end_ts}::timestamp
                   AND ({status_filter}::text IS NULL OR inv.status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR inv.invoice_number ILIKE {search_like}
                        OR COALESCE(p.name, 'Pelanggan Walk-in') ILIKE {search_like})
                   AND ({method_filter}::text IS NULL OR EXISTS (
                        SELECT 1 FROM payment_allocations pa
                        INNER JOIN payments pm ON pm.id = pa.payment_id
                        WHERE pa.invoice_id = inv.id
                          AND pm.status = 'succeeded'
                          AND pm.payment_method = {method_filter}
                   ))
                 ORDER BY inv.issued_at DESC, inv.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select(),
            db::query!(
                "SELECT COUNT(*)::bigint AS total_invoices,
                        COALESCE(SUM(inv.grand_total), 0)::float8 AS total_grand,
                        COALESCE(SUM(inv.paid_amount), 0)::float8 AS total_paid,
                        COALESCE(SUM(GREATEST(COALESCE(inv.grand_total, 0) - COALESCE(inv.paid_amount, 0), 0)), 0)::float8 AS total_outstanding,
                        COUNT(*) FILTER (WHERE inv.status = 'paid')::bigint AS paid_count,
                        COUNT(*) FILTER (WHERE inv.status IN ('unpaid', 'partial'))::bigint AS unpaid_count
                 FROM invoices inv
                 LEFT JOIN patients p ON p.id = inv.patient_id
                 WHERE ({branch_id}::uuid IS NULL OR inv.branch_id = {branch_id})
                   AND inv.issued_at >= {start_ts}::timestamp
                   AND inv.issued_at <= {end_ts}::timestamp
                   AND ({status_filter}::text IS NULL OR inv.status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR inv.invoice_number ILIKE {search_like}
                        OR COALESCE(p.name, 'Pelanggan Walk-in') ILIKE {search_like})
                   AND ({method_filter}::text IS NULL OR EXISTS (
                        SELECT 1 FROM payment_allocations pa
                        INNER JOIN payments pm ON pm.id = pa.payment_id
                        WHERE pa.invoice_id = inv.id
                          AND pm.status = 'succeeded'
                          AND pm.payment_method = {method_filter}
                   ))"
            )
            .select(),
        );
        let mapped: Vec<TransactionReportRow> = rows
            .unwrap_or_default()
            .into_iter()
            .map(|r| TransactionReportRow {
                id: r.try_get("id").unwrap_or_default(),
                invoice_number: r.try_get("invoice_number").unwrap_or_default(),
                patient_name: r.try_get("patient_name").unwrap_or_else(|_| "Walk-in".to_string()),
                branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
                status: r.try_get("status").unwrap_or_default(),
                subtotal: r.try_get("subtotal").unwrap_or(0.0),
                discount_amount: r.try_get("discount_amount").unwrap_or(0.0),
                discount_reason: r.try_get("discount_reason").ok().flatten(),
                grand_total: r.try_get("grand_total").unwrap_or(0.0),
                paid_amount: r.try_get("paid_amount").unwrap_or(0.0),
                balance_due: r.try_get("balance_due").unwrap_or(0.0),
                issued_at: r.try_get("issued_at").unwrap_or_default(),
            })
            .collect();
        let sum = sum_row.unwrap_or_default().into_iter().next();
        let total_invoices = sum
            .as_ref()
            .and_then(|r| r.try_get::<i64>("total_invoices").ok())
            .unwrap_or(0);
        let (rows, pagination) = finish_page(mapped, p, per, total_invoices);
        let summary = TransactionReportSummary {
            total_invoices,
            total_grand: sum.as_ref().and_then(|r| r.try_get("total_grand").ok()).unwrap_or(0.0),
            total_paid: sum.as_ref().and_then(|r| r.try_get("total_paid").ok()).unwrap_or(0.0),
            total_outstanding: sum
                .as_ref()
                .and_then(|r| r.try_get("total_outstanding").ok())
                .unwrap_or(0.0),
            paid_count: sum.as_ref().and_then(|r| r.try_get("paid_count").ok()).unwrap_or(0),
            unpaid_count: sum.as_ref().and_then(|r| r.try_get("unpaid_count").ok()).unwrap_or(0),
        };
        return Ok(TransactionReportData {
            rows,
            pagination,
            summary,
            chart_series: Vec::new(),
        });
    }

    let fetch_daily = || {
        db::query!(
            "SELECT report_day::text AS tx_day, SUM(tx_count)::bigint AS tx_count,
                    SUM(grand_total)::float8 AS grand_total, SUM(paid_amount)::float8 AS paid_amount,
                    SUM(outstanding)::float8 AS total_outstanding,
                    SUM(paid_count)::bigint AS paid_count, SUM(unpaid_count)::bigint AS unpaid_count
             FROM report_daily_invoices
             WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
               AND report_day BETWEEN {start_ts}::timestamp::date AND {end_ts}::timestamp::date
               AND tx_count > 0
             GROUP BY report_day
             ORDER BY tx_day DESC"
        )
        .select()
    };

    let fetch_rows_desc = |lim: i64, off: i64| async move {
        if let Some(bid) = branch_id {
            db::query!(
                "SELECT inv.id::text AS id, inv.invoice_number,
                        COALESCE(p.name, 'Pelanggan Walk-in') AS patient_name,
                        COALESCE(b.name, '-') AS branch_name,
                        inv.status,
                        COALESCE(inv.subtotal, 0)::float8 AS subtotal,
                        COALESCE(inv.discount_total, 0)::float8 AS discount_amount,
                        inv.discount_reason,
                        COALESCE(inv.grand_total, 0)::float8 AS grand_total,
                        COALESCE(inv.paid_amount, 0)::float8 AS paid_amount,
                        GREATEST(COALESCE(inv.grand_total, 0) - COALESCE(inv.paid_amount, 0), 0)::float8 AS balance_due,
                        to_char(inv.issued_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS issued_at
                 FROM invoices inv
                 LEFT JOIN patients p ON p.id = inv.patient_id
                 LEFT JOIN branches b ON b.id = inv.branch_id
                 WHERE inv.branch_id = {bid}
                   AND inv.issued_at >= {start_ts}::timestamp
                   AND inv.issued_at <= {end_ts}::timestamp
                 ORDER BY inv.issued_at DESC, inv.id DESC
                 LIMIT {lim} OFFSET {off}"
            )
            .select()
            .await
            .unwrap_or_default()
        } else {
            db::query!(
                "SELECT inv.id::text AS id, inv.invoice_number,
                        COALESCE(p.name, 'Pelanggan Walk-in') AS patient_name,
                        COALESCE(b.name, '-') AS branch_name,
                        inv.status,
                        COALESCE(inv.subtotal, 0)::float8 AS subtotal,
                        COALESCE(inv.discount_total, 0)::float8 AS discount_amount,
                        inv.discount_reason,
                        COALESCE(inv.grand_total, 0)::float8 AS grand_total,
                        COALESCE(inv.paid_amount, 0)::float8 AS paid_amount,
                        GREATEST(COALESCE(inv.grand_total, 0) - COALESCE(inv.paid_amount, 0), 0)::float8 AS balance_due,
                        to_char(inv.issued_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS issued_at
                 FROM invoices inv
                 LEFT JOIN patients p ON p.id = inv.patient_id
                 LEFT JOIN branches b ON b.id = inv.branch_id
                 WHERE inv.issued_at >= {start_ts}::timestamp
                   AND inv.issued_at <= {end_ts}::timestamp
                 ORDER BY inv.issued_at DESC, inv.id DESC
                 LIMIT {lim} OFFSET {off}"
            )
            .select()
            .await
            .unwrap_or_default()
        }
    };

    let fetch_rows_asc = |lim: i64, off: i64| async move {
        if let Some(bid) = branch_id {
            db::query!(
                "SELECT inv.id::text AS id, inv.invoice_number,
                        COALESCE(p.name, 'Pelanggan Walk-in') AS patient_name,
                        COALESCE(b.name, '-') AS branch_name,
                        inv.status,
                        COALESCE(inv.subtotal, 0)::float8 AS subtotal,
                        COALESCE(inv.discount_total, 0)::float8 AS discount_amount,
                        inv.discount_reason,
                        COALESCE(inv.grand_total, 0)::float8 AS grand_total,
                        COALESCE(inv.paid_amount, 0)::float8 AS paid_amount,
                        GREATEST(COALESCE(inv.grand_total, 0) - COALESCE(inv.paid_amount, 0), 0)::float8 AS balance_due,
                        to_char(inv.issued_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS issued_at
                 FROM invoices inv
                 LEFT JOIN patients p ON p.id = inv.patient_id
                 LEFT JOIN branches b ON b.id = inv.branch_id
                 WHERE inv.branch_id = {bid}
                   AND inv.issued_at >= {start_ts}::timestamp
                   AND inv.issued_at <= {end_ts}::timestamp
                 ORDER BY inv.issued_at ASC, inv.id ASC
                 LIMIT {lim} OFFSET {off}"
            )
            .select()
            .await
            .unwrap_or_default()
        } else {
            db::query!(
                "SELECT inv.id::text AS id, inv.invoice_number,
                        COALESCE(p.name, 'Pelanggan Walk-in') AS patient_name,
                        COALESCE(b.name, '-') AS branch_name,
                        inv.status,
                        COALESCE(inv.subtotal, 0)::float8 AS subtotal,
                        COALESCE(inv.discount_total, 0)::float8 AS discount_amount,
                        inv.discount_reason,
                        COALESCE(inv.grand_total, 0)::float8 AS grand_total,
                        COALESCE(inv.paid_amount, 0)::float8 AS paid_amount,
                        GREATEST(COALESCE(inv.grand_total, 0) - COALESCE(inv.paid_amount, 0), 0)::float8 AS balance_due,
                        to_char(inv.issued_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'YYYY-MM-DD HH24:MI:SS+07:00') AS issued_at
                 FROM invoices inv
                 LEFT JOIN patients p ON p.id = inv.patient_id
                 LEFT JOIN branches b ON b.id = inv.branch_id
                 WHERE inv.issued_at >= {start_ts}::timestamp
                   AND inv.issued_at <= {end_ts}::timestamp
                 ORDER BY inv.issued_at ASC, inv.id ASC
                 LIMIT {lim} OFFSET {off}"
            )
            .select()
            .await
            .unwrap_or_default()
        }
    };

    let (rows, daily_rows) = if offset <= 1000 {
        let (rows, daily_rows) = tokio::join!(fetch_rows_desc(limit, offset), fetch_daily());
        (rows, daily_rows?)
    } else {
        let daily_rows = fetch_daily().await?;
        let total_est: i64 = daily_rows
            .iter()
            .map(|r| r.try_get::<i64>("tx_count").unwrap_or(0))
            .sum();
        let rows = if offset >= total_est {
            Vec::new()
        } else if offset > total_est / 2 {
            let end_asc = (total_est - offset).max(0);
            let start_asc = (total_est - offset - per).max(0);
            let take_asc = end_asc - start_asc;
            let mut rev = fetch_rows_asc(take_asc, start_asc).await;
            rev.reverse();
            rev
        } else {
            fetch_rows_desc(limit, offset).await
        };
        (rows, daily_rows)
    };

    let mut total_invoices = 0_i64;
    let mut total_grand = 0.0_f64;
    let mut total_paid = 0.0_f64;
    let mut total_outstanding = 0.0_f64;
    let mut paid_count = 0_i64;
    let mut unpaid_count = 0_i64;
    let mut chart_series: Vec<TransactionChartPoint> = Vec::with_capacity(31);

    for r in daily_rows {
        let tx_count: i64 = r.try_get("tx_count").unwrap_or(0);
        let grand: f64 = r.try_get("grand_total").unwrap_or(0.0);
        let paid: f64 = r.try_get("paid_amount").unwrap_or(0.0);
        total_invoices += tx_count;
        total_grand += grand;
        total_paid += paid;
        total_outstanding += r.try_get::<f64>("total_outstanding").unwrap_or(0.0);
        paid_count += r.try_get::<i64>("paid_count").unwrap_or(0);
        unpaid_count += r.try_get::<i64>("unpaid_count").unwrap_or(0);

        if chart_series.len() < 31 {
            chart_series.push(TransactionChartPoint {
                date: r.try_get("tx_day").unwrap_or_default(),
                tx_count,
                grand_total: grand,
                paid_amount: paid,
            });
        }
    }
    chart_series.reverse();

    let mapped: Vec<TransactionReportRow> = rows
        .into_iter()
        .map(|r| TransactionReportRow {
            id: r.try_get("id").unwrap_or_default(),
            invoice_number: r.try_get("invoice_number").unwrap_or_default(),
            patient_name: r.try_get("patient_name").unwrap_or_else(|_| "Walk-in".to_string()),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            status: r.try_get("status").unwrap_or_default(),
            subtotal: r.try_get("subtotal").unwrap_or(0.0),
            discount_amount: r.try_get("discount_amount").unwrap_or(0.0),
            discount_reason: r.try_get("discount_reason").ok().flatten(),
            grand_total: r.try_get("grand_total").unwrap_or(0.0),
            paid_amount: r.try_get("paid_amount").unwrap_or(0.0),
            balance_due: r.try_get("balance_due").unwrap_or(0.0),
            issued_at: r.try_get("issued_at").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_invoices);

    let summary = TransactionReportSummary {
        total_invoices,
        total_grand,
        total_paid,
        total_outstanding,
        paid_count,
        unpaid_count,
    };

    Ok(TransactionReportData {
        rows,
        pagination,
        summary,
        chart_series,
    })
}

pub async fn get_expenses_report(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
) -> laravel::Result<(Vec<ExpenseReportRow>, ReportPagination)> {
    get_expenses_report_filtered(
        branch_id,
        start_date,
        end_date,
        page,
        per_page,
        &ReportDetailFilter::default(),
    )
    .await
}

pub async fn get_expenses_report_filtered(
    branch_id: Option<Uuid>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    page: Option<i64>,
    per_page: Option<i64>,
    detail: &ReportDetailFilter,
) -> laravel::Result<(Vec<ExpenseReportRow>, ReportPagination)> {
    let (p, per, limit, offset) = normalize_page(page, per_page);
    let sd = start_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let ed = end_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let search_like = detail.search_like();
    let status_filter = detail.status.as_deref();

    let (rows, total_count) = tokio::join!(
        async {
            db::query!(
                "SELECT ex.id::text AS id, ex.invoice_number AS document_number,
                        COALESCE(b.name, '-') AS branch_name,
                        COALESCE(ec.name, 'Umum') AS category, ex.title AS description,
                        COALESCE(ex.amount, 0)::float8 AS amount,
                        ex.status, ex.recorded_on::text AS expense_date
                 FROM expenses ex
                 LEFT JOIN branches b ON b.id = ex.branch_id
                 LEFT JOIN expense_categories ec ON ec.id = ex.category_id
                 WHERE ({branch_id}::uuid IS NULL OR ex.branch_id = {branch_id})
                   AND ex.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                   AND ex.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                   AND ({status_filter}::text IS NULL OR ex.status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR ex.invoice_number ILIKE {search_like}
                        OR COALESCE(ec.name, 'Umum') ILIKE {search_like}
                        OR ex.title ILIKE {search_like})
                 ORDER BY ex.recorded_on DESC, ex.id DESC
                 LIMIT {limit} OFFSET {offset}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM expenses ex
                 LEFT JOIN expense_categories ec ON ec.id = ex.category_id
                 WHERE ({branch_id}::uuid IS NULL OR ex.branch_id = {branch_id})
                   AND ex.recorded_on >= COALESCE({sd}::date, '1900-01-01'::date)
                   AND ex.recorded_on <= COALESCE({ed}::date, '2999-12-31'::date)
                   AND ({status_filter}::text IS NULL OR ex.status = {status_filter})
                   AND ({search_like}::text IS NULL
                        OR ex.invoice_number ILIKE {search_like}
                        OR COALESCE(ec.name, 'Umum') ILIKE {search_like}
                        OR ex.title ILIKE {search_like})"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
    );

    let mapped: Vec<ExpenseReportRow> = rows
        .into_iter()
        .map(|r| ExpenseReportRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            category: r.try_get("category").unwrap_or_default(),
            description: r.try_get("description").unwrap_or_default(),
            amount: r.try_get("amount").unwrap_or(0.0),
            status: r.try_get("status").unwrap_or_default(),
            expense_date: r.try_get("expense_date").unwrap_or_default(),
        })
        .collect();
    let (rows, pagination) = finish_page(mapped, p, per, total_count);

    Ok((rows, pagination))
}
