use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::rbac::{user_branches, user_permissions};
use crate::models::{Branch, Promotion, User, Warehouse};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleCountItem {
    pub code: String,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventItem {
    pub id: String,
    pub title: String,
    pub category: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromotionItem {
    pub id: String,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentActivityItem {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub occurred_at: String,
    pub href: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LowStockAlertItem {
    pub id: String,
    pub product_name: String,
    pub warehouse_name: String,
    pub available_qty: i32,
    pub min_stock: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardFilters {
    pub period: String,
    pub branch_id: String,
    pub month: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub active_branches: u64,
    pub active_warehouses: u64,
    pub active_users: u64,
    pub active_branch_name: String,
    pub can_view_finance: bool,
    pub total_revenue: Option<f64>,
    pub revenue_delta_pct: Option<f64>,
    pub total_expenses: Option<f64>,
    pub expenses_delta_pct: Option<f64>,
    pub total_patients: i64,
    pub patients_delta_pct: Option<f64>,
    pub total_treatments: i64,
    pub treatments_delta_pct: Option<f64>,
    pub product_sales: Option<f64>,
    pub product_sales_delta_pct: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationalQueues {
    pub waiting_visits: i64,
    pub in_examination: i64,
    pub pending_treatments: i64,
    pub pending_pharmacy: i64,
    pub unpaid_invoices: i64,
    pub in_transit_transfers: i64,
    pub pending_opnames: i64,
}

pub struct DashboardData {
    pub filters: DashboardFilters,
    pub summary: DashboardSummary,
    pub operational_queues: OperationalQueues,
    pub role_counts: Vec<RoleCountItem>,
    pub calendar_events: Vec<CalendarEventItem>,
    pub upcoming_promotions: Vec<PromotionItem>,
    pub recent_activities: Vec<RecentActivityItem>,
    pub low_stock_alerts: Vec<LowStockAlertItem>,
}

struct BranchScope {
    scoped_ids: Vec<Uuid>,
    selected_value: String,
    active_name: String,
}

pub async fn build_dashboard_data(
    user_id: Uuid,
    session_branch_id: Option<Uuid>,
    period_param: Option<&str>,
    branch_param: Option<&str>,
    month_param: Option<&str>,
) -> laravel::Result<DashboardData> {
    let permissions = user_permissions(user_id).await.unwrap_or_default();
    let allowed_branches = user_branches(user_id).await.unwrap_or_default();

    let can_view_finance = permissions
        .iter()
        .any(|p| p == "reports.view" || p == "payments.collect" || p == "deposits.view" || p == "users.manage");
    let can_view_patients = permissions
        .iter()
        .any(|p| p == "patients.view" || p == "medical_records.view");
    let can_view_stock_alerts = permissions
        .iter()
        .any(|p| p == "inventory.view" || p == "prescriptions.verify" || p == "reports.view");
    let can_view_pharmacy_activity = permissions.iter().any(|p| {
        p == "prescriptions.verify"
            || p == "prescriptions.dispense"
            || p == "payments.collect"
            || p == "reports.view"
            || p == "users.manage"
    });

    let scope = resolve_branch_scope(&allowed_branches, branch_param, session_branch_id);

    let period = match period_param {
        Some("today") => "today".to_string(),
        Some("7d") => "7d".to_string(),
        _ => "month".to_string(),
    };

    let today_str = laravel::time::Timestamp::now()
        .to_string()
        .get(0..10)
        .unwrap_or("2026-12-04")
        .to_string();
    let (cur_start_date, prev_start_date) = match period.as_str() {
        "today" => (today_str.clone(), shift_date_str(&today_str, 1)),
        "7d" => (shift_date_str(&today_str, 6), shift_date_str(&today_str, 13)),
        _ => (shift_date_str(&today_str, 29), shift_date_str(&today_str, 59)),
    };

    let (selected_month, month_start, month_end) = parse_month_bounds(month_param);

    let (
        active_branches,
        active_warehouses,
        active_users,
        kpi,
        (operational_queues, recent_activities),
        low_stock_alerts,
        role_counts,
        (calendar_events, upcoming_promotions),
    ) = tokio::join!(
        async {
            Branch::query()
                .filter(Branch::is_active.eq(true) & Branch::deleted_at.is_null())
                .count()
                .await
                .unwrap_or(0)
        },
        async {
            Warehouse::query()
                .filter(Warehouse::is_active.eq(true) & Warehouse::deleted_at.is_null())
                .count()
                .await
                .unwrap_or(0)
        },
        async {
            User::query()
                .filter(User::is_active.eq(true) & User::deleted_at.is_null())
                .count()
                .await
                .unwrap_or(0)
        },
        compute_kpis(
            &scope.scoped_ids,
            can_view_finance,
            &cur_start_date,
            &prev_start_date,
            &today_str,
        ),
        compute_queues_and_activities(
            &scope.scoped_ids,
            &today_str,
            can_view_patients,
            can_view_pharmacy_activity,
        ),
        async {
            if can_view_stock_alerts {
                fetch_low_stock_alerts(&scope.scoped_ids).await
            } else {
                Vec::new()
            }
        },
        fetch_role_counts(),
        fetch_calendar_and_promotions(&scope.scoped_ids, &month_start, &month_end),
    );

    Ok(DashboardData {
        filters: DashboardFilters {
            period,
            branch_id: scope.selected_value,
            month: selected_month,
        },
        summary: DashboardSummary {
            active_branches,
            active_warehouses,
            active_users,
            active_branch_name: scope.active_name,
            can_view_finance,
            total_revenue: kpi.total_revenue,
            revenue_delta_pct: kpi.revenue_delta_pct,
            total_expenses: kpi.total_expenses,
            expenses_delta_pct: kpi.expenses_delta_pct,
            total_patients: kpi.total_patients,
            patients_delta_pct: kpi.patients_delta_pct,
            total_treatments: kpi.total_treatments,
            treatments_delta_pct: kpi.treatments_delta_pct,
            product_sales: kpi.product_sales,
            product_sales_delta_pct: kpi.product_sales_delta_pct,
        },
        operational_queues,
        role_counts,
        calendar_events,
        upcoming_promotions,
        recent_activities,
        low_stock_alerts,
    })
}

fn resolve_branch_scope(
    allowed_branches: &[Branch],
    requested_branch: Option<&str>,
    session_branch: Option<Uuid>,
) -> BranchScope {
    let allowed_ids: Vec<Uuid> = allowed_branches.iter().map(|b| b.id).collect();
    let pick_single = |id: Uuid| -> BranchScope {
        let label = allowed_branches
            .iter()
            .find(|b| b.id == id)
            .map(|b| format!("{} — {}", b.code, b.name))
            .unwrap_or_else(|| "Cabang Aktif".to_string());
        BranchScope {
            scoped_ids: vec![id],
            selected_value: id.to_string(),
            active_name: label,
        }
    };

    match requested_branch.map(str::trim) {
        Some("all") => BranchScope {
            scoped_ids: allowed_ids,
            selected_value: "all".to_string(),
            active_name: "Semua Cabang".to_string(),
        },
        Some(raw) => match raw.parse::<Uuid>() {
            Ok(id) if allowed_ids.contains(&id) => pick_single(id),
            _ => BranchScope {
                scoped_ids: allowed_ids,
                selected_value: "all".to_string(),
                active_name: "Semua Cabang".to_string(),
            },
        },
        None => match session_branch {
            Some(id) if allowed_ids.contains(&id) => pick_single(id),
            _ => BranchScope {
                scoped_ids: allowed_ids,
                selected_value: "all".to_string(),
                active_name: "Semua Cabang".to_string(),
            },
        },
    }
}

struct KpiMetrics {
    total_revenue: Option<f64>,
    revenue_delta_pct: Option<f64>,
    total_expenses: Option<f64>,
    expenses_delta_pct: Option<f64>,
    product_sales: Option<f64>,
    product_sales_delta_pct: Option<f64>,
    total_patients: i64,
    patients_delta_pct: Option<f64>,
    total_treatments: i64,
    treatments_delta_pct: Option<f64>,
}

async fn compute_kpis(
    scoped_ids: &[Uuid],
    can_view_finance: bool,
    cur_start_date: &str,
    prev_start_date: &str,
    today_date: &str,
) -> KpiMetrics {
    let mut out = KpiMetrics {
        total_revenue: can_view_finance.then_some(0.0),
        revenue_delta_pct: None,
        total_expenses: can_view_finance.then_some(0.0),
        expenses_delta_pct: None,
        product_sales: can_view_finance.then_some(0.0),
        product_sales_delta_pct: None,
        total_patients: 0,
        patients_delta_pct: None,
        total_treatments: 0,
        treatments_delta_pct: None,
    };

    if scoped_ids.is_empty() {
        return out;
    }

    let branch_ids = scoped_ids.to_vec();

    let (rev_row, exp_row, prod_row, pat_row, tr_row) = tokio::join!(
        async {
            if !can_view_finance {
                return None;
            }
            db::query!(
                "SELECT
                    COALESCE(SUM(CASE WHEN paid_at >= {cur_start_date}::date::timestamp THEN amount ELSE 0 END), 0)::float8 AS cur_rev,
                    COALESCE(SUM(CASE WHEN paid_at < {cur_start_date}::date::timestamp THEN amount ELSE 0 END), 0)::float8 AS prev_rev
                 FROM payments
                 WHERE branch_id IN ({...branch_ids})
                   AND status NOT IN ('voided', 'refunded')
                   AND NOT is_deposit_topup
                   AND payment_method <> 'reward'
                   AND paid_at >= {prev_start_date}::date::timestamp
                   AND paid_at < ({today_date}::date + INTERVAL '1 day')::timestamp"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            if !can_view_finance {
                return None;
            }
            db::query!(
                "SELECT
                    COALESCE(SUM(CASE WHEN recorded_on >= {cur_start_date}::date THEN amount ELSE 0 END), 0)::float8 AS cur_exp,
                    COALESCE(SUM(CASE WHEN recorded_on < {cur_start_date}::date THEN amount ELSE 0 END), 0)::float8 AS prev_exp
                 FROM expenses
                 WHERE branch_id IN ({...branch_ids})
                   AND status = 'approved'
                   AND recorded_on >= {prev_start_date}::date
                   AND recorded_on <= {today_date}::date"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            if !can_view_finance {
                return None;
            }
            db::query!(
                "SELECT
                    COALESCE(SUM(CASE WHEN created_at >= {cur_start_date}::date::timestamp THEN grand_total ELSE 0 END), 0)::float8 AS cur_prod,
                    COALESCE(SUM(CASE WHEN created_at < {cur_start_date}::date::timestamp THEN grand_total ELSE 0 END), 0)::float8 AS prev_prod
                 FROM pharmacy_orders
                 WHERE branch_id IN ({...branch_ids})
                   AND handover_status IN ('ready_for_pickup', 'handed_over')
                   AND created_at >= {prev_start_date}::date::timestamp"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT
                    COUNT(DISTINCT CASE WHEN checked_in_at >= {cur_start_date}::date::timestamp THEN patient_id END)::bigint AS cur_patients,
                    COUNT(DISTINCT CASE WHEN checked_in_at < {cur_start_date}::date::timestamp THEN patient_id END)::bigint AS prev_patients
                 FROM visits
                 WHERE branch_id IN ({...branch_ids})
                   AND status <> 'cancelled'
                   AND checked_in_at >= {prev_start_date}::date::timestamp"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT
                    COUNT(*) FILTER (WHERE created_at >= {cur_start_date}::date::timestamp)::bigint AS cur_tr,
                    COUNT(*) FILTER (WHERE created_at < {cur_start_date}::date::timestamp)::bigint AS prev_tr
                 FROM treatment_orders o
                 WHERE branch_id IN ({...branch_ids})
                   AND o.status NOT IN ('draft', 'cancelled')
                   AND NOT (
                       o.status IN ('ordered', 'pending') AND EXISTS (
                           SELECT 1 FROM medical_records mr WHERE mr.visit_id = o.visit_id AND mr.status = 'draft'
                       )
                   )
                   AND created_at >= {prev_start_date}::date::timestamp"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
    );

    if let Some(row) = rev_row {
        let cur_rev: f64 = row.try_get("cur_rev").unwrap_or(0.0);
        let prev_rev: f64 = row.try_get("prev_rev").unwrap_or(0.0);
        out.total_revenue = Some(cur_rev);
        out.revenue_delta_pct = calc_delta(cur_rev, prev_rev);
    }
    if let Some(row) = exp_row {
        let cur_exp: f64 = row.try_get("cur_exp").unwrap_or(0.0);
        let prev_exp: f64 = row.try_get("prev_exp").unwrap_or(0.0);
        out.total_expenses = Some(cur_exp);
        out.expenses_delta_pct = calc_delta(cur_exp, prev_exp);
    }
    if let Some(row) = prod_row {
        let cur_prod: f64 = row.try_get("cur_prod").unwrap_or(0.0);
        let prev_prod: f64 = row.try_get("prev_prod").unwrap_or(0.0);
        out.product_sales = Some(cur_prod);
        out.product_sales_delta_pct = calc_delta(cur_prod, prev_prod);
    }
    if let Some(row) = pat_row {
        let cur_patients: i64 = row.try_get("cur_patients").unwrap_or(0);
        let prev_patients: i64 = row.try_get("prev_patients").unwrap_or(0);
        out.total_patients = cur_patients;
        out.patients_delta_pct = calc_delta(cur_patients as f64, prev_patients as f64);
    }
    if let Some(row) = tr_row {
        let cur_tr: i64 = row.try_get("cur_tr").unwrap_or(0);
        let prev_tr: i64 = row.try_get("prev_tr").unwrap_or(0);
        out.total_treatments = cur_tr;
        out.treatments_delta_pct = calc_delta(cur_tr as f64, prev_tr as f64);
    }

    out
}

async fn compute_queues_and_activities(
    scoped_ids: &[Uuid],
    today_str: &str,
    can_view_patients: bool,
    can_view_pharmacy_activity: bool,
) -> (OperationalQueues, Vec<RecentActivityItem>) {
    let mut queues = OperationalQueues {
        waiting_visits: 0,
        in_examination: 0,
        pending_treatments: 0,
        pending_pharmacy: 0,
        unpaid_invoices: 0,
        in_transit_transfers: 0,
        pending_opnames: 0,
    };
    let mut activities = Vec::new();

    if scoped_ids.is_empty() {
        return (queues, activities);
    }

    let branch_ids = scoped_ids.to_vec();

    queues.pending_pharmacy = db::query!(
        "SELECT COUNT(*)::bigint
         FROM pharmacy_orders
         WHERE branch_id IN ({...branch_ids})
           AND handover_status IN ('waiting_payment', 'ready_for_pickup')"
    )
    .scalar::<i64>()
    .await
    .ok()
    .flatten()
    .unwrap_or(0);

    if can_view_pharmacy_activity {
        let recent_pharmacy = db::query!(
            "SELECT id::text AS id, bill_number, customer_name, created_at::text AS occurred_at
             FROM pharmacy_orders
             WHERE branch_id IN ({...branch_ids})
             ORDER BY created_at DESC
             LIMIT 3"
        )
        .select()
        .await
        .unwrap_or_default();

        for row in recent_pharmacy {
            let customer_name: String = row.try_get("customer_name").unwrap_or_default();
            let bill_number: String = row.try_get("bill_number").unwrap_or_default();
            let name = if can_view_patients {
                customer_name
            } else {
                mask_name(&customer_name)
            };
            activities.push(RecentActivityItem {
                id: row.try_get("id").unwrap_or_default(),
                kind: "pharmacy".to_string(),
                title: format!("Penjualan apotek #{} — {}", bill_number, name),
                occurred_at: row.try_get("occurred_at").unwrap_or_default(),
                href: "/pharmacy/orders".to_string(),
            });
        }
    }

    if let Some(row) = db::query!(
        "SELECT
            COUNT(*) FILTER (WHERE status IN ('registered', 'waiting'))::bigint AS waiting_visits,
            COUNT(*) FILTER (WHERE status = 'in_examination')::bigint AS in_examination
         FROM visits
         WHERE branch_id IN ({...branch_ids})
           AND checked_in_at >= {today_str}::date::timestamptz
           AND checked_in_at < ({today_str}::date + INTERVAL '1 day')::timestamptz"
    )
    .select()
    .await
    .ok()
    .and_then(|rows| rows.into_iter().next())
    {
        queues.waiting_visits = row.try_get("waiting_visits").unwrap_or(0);
        queues.in_examination = row.try_get("in_examination").unwrap_or(0);
    }

    let recent_visits = db::query!(
        "SELECT v.id::text AS id, v.visit_number, v.created_at::text AS occurred_at,
                COALESCE(p.name, 'Pasien') AS patient_name
         FROM visits v
         LEFT JOIN patients p ON p.id = v.patient_id
         WHERE v.branch_id IN ({...branch_ids})
         ORDER BY v.created_at DESC
         LIMIT 2"
    )
    .select()
    .await
    .unwrap_or_default();

    for row in recent_visits {
        let visit_number: String = row.try_get("visit_number").unwrap_or_default();
        let patient_label = if can_view_patients {
            row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string())
        } else {
            "Pasien".to_string()
        };
        activities.push(RecentActivityItem {
            id: row.try_get("id").unwrap_or_default(),
            kind: "visit".to_string(),
            title: format!("Pendaftaran kunjungan {} — {}", visit_number, patient_label),
            occurred_at: row.try_get("occurred_at").unwrap_or_default(),
            href: "/registrations".to_string(),
        });
    }

    queues.pending_treatments = db::query!(
        "SELECT COUNT(*)::bigint
         FROM treatment_orders o
         WHERE branch_id IN ({...branch_ids})
           AND o.status IN ('ordered', 'pending', 'in_progress')
           AND NOT (
               o.status IN ('ordered', 'pending') AND EXISTS (
                   SELECT 1 FROM medical_records mr WHERE mr.visit_id = o.visit_id AND mr.status = 'draft'
               )
           )"
    )
    .scalar::<i64>()
    .await
    .ok()
    .flatten()
    .unwrap_or(0);

    queues.unpaid_invoices = db::query!(
        "SELECT COUNT(*)::bigint
         FROM invoices
         WHERE branch_id IN ({...branch_ids})
           AND status IN ('issued', 'partially_paid')"
    )
    .scalar::<i64>()
    .await
    .ok()
    .flatten()
    .unwrap_or(0);

    let warehouses = Warehouse::query()
        .filter(Warehouse::branch_id.is_in(branch_ids))
        .get()
        .await
        .unwrap_or_default();
    let wh_ids: Vec<Uuid> = warehouses.into_iter().map(|w| w.id).collect();
    if !wh_ids.is_empty() {
        queues.in_transit_transfers = db::query!(
            "SELECT COUNT(*)::bigint
             FROM stock_transfers
             WHERE destination_warehouse_id IN ({...wh_ids})
               AND status = 'in_transit'"
        )
        .scalar::<i64>()
        .await
        .ok()
        .flatten()
        .unwrap_or(0);

        let recent_transfers = db::query!(
            "SELECT id::text AS id, document_number, status, created_at::text AS occurred_at
             FROM stock_transfers
             WHERE destination_warehouse_id IN ({...wh_ids})
             ORDER BY created_at DESC
             LIMIT 2"
        )
        .select()
        .await
        .unwrap_or_default();

        for row in recent_transfers {
            let doc_no: String = row.try_get("document_number").unwrap_or_default();
            let status: String = row.try_get("status").unwrap_or_default();
            activities.push(RecentActivityItem {
                id: row.try_get("id").unwrap_or_default(),
                kind: "mutation".to_string(),
                title: format!("Mutasi produk #{} ({})", doc_no, status),
                occurred_at: row.try_get("occurred_at").unwrap_or_default(),
                href: "/inventory/mutations".to_string(),
            });
        }

        queues.pending_opnames = db::query!(
            "SELECT COUNT(*)::bigint
             FROM stock_opnames
             WHERE warehouse_id IN ({...wh_ids})
               AND status = 'submitted'"
        )
        .scalar::<i64>()
        .await
        .ok()
        .flatten()
        .unwrap_or(0);
    }

    activities.sort_by(|a, b| b.occurred_at.cmp(&a.occurred_at));
    activities.truncate(6);

    (queues, activities)
}

async fn fetch_low_stock_alerts(scoped_ids: &[Uuid]) -> Vec<LowStockAlertItem> {
    if scoped_ids.is_empty() {
        return Vec::new();
    }

    let branch_ids = scoped_ids.to_vec();
    let rows = db::query!(
        "SELECT ps.id::text AS id, p.name AS product_name, w.name AS warehouse_name,
                (ps.qty_on_hand - ps.qty_reserved)::int4 AS available_qty,
                p.min_stock::int4 AS min_stock
         FROM product_stocks ps
         JOIN products p ON p.id = ps.product_id AND p.is_active = TRUE AND p.deleted_at IS NULL
         JOIN warehouses w ON w.id = ps.warehouse_id AND w.is_active = TRUE AND w.branch_id IN ({...branch_ids})
         WHERE (ps.qty_on_hand - ps.qty_reserved) <= p.min_stock
         ORDER BY ((ps.qty_on_hand - ps.qty_reserved) - p.min_stock) ASC
         LIMIT 5"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|row| LowStockAlertItem {
            id: row.try_get("id").unwrap_or_default(),
            product_name: row.try_get("product_name").unwrap_or_default(),
            warehouse_name: row.try_get("warehouse_name").unwrap_or_else(|_| "Gudang".to_string()),
            available_qty: row.try_get("available_qty").unwrap_or(0),
            min_stock: row.try_get("min_stock").unwrap_or(0),
        })
        .collect()
}

async fn fetch_role_counts() -> Vec<RoleCountItem> {
    let role_rows = db::query!(
        "SELECT r.code, r.name, COUNT(DISTINCT u.id)::bigint AS user_count
         FROM roles r
         LEFT JOIN user_roles ur ON ur.role_id = r.id
         LEFT JOIN users u ON u.id = ur.user_id AND u.is_active = TRUE AND u.deleted_at IS NULL
         GROUP BY r.id, r.code, r.name
         ORDER BY user_count DESC, r.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    role_rows
        .into_iter()
        .map(|row| RoleCountItem {
            code: row.try_get("code").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            count: row.try_get("user_count").unwrap_or(0),
        })
        .collect()
}

async fn fetch_calendar_and_promotions(
    scoped_ids: &[Uuid],
    month_start: &str,
    month_end: &str,
) -> (Vec<CalendarEventItem>, Vec<PromotionItem>) {
    let mut calendar_events = Vec::new();
    let mut upcoming_promotions = Vec::new();

    if !scoped_ids.is_empty() {
        let branch_ids = scoped_ids.to_vec();
        let appointments = db::query!(
            "SELECT id::text AS id, purpose, to_char(scheduled_at, 'YYYY-MM-DD') AS scheduled_date
             FROM appointments
             WHERE branch_id IN ({...branch_ids})
               AND status <> 'cancelled'
               AND scheduled_at >= {month_start}::date::timestamptz
               AND scheduled_at < {month_end}::date::timestamptz
             ORDER BY scheduled_at ASC"
        )
        .select()
        .await
        .unwrap_or_default();
        for row in appointments {
            let d_str: String = row.try_get("scheduled_date").unwrap_or_default();
            calendar_events.push(CalendarEventItem {
                id: row.try_get("id").unwrap_or_default(),
                title: row.try_get("purpose").unwrap_or_default(),
                category: "treatment".to_string(),
                start_date: d_str.clone(),
                end_date: d_str,
            });
        }
    }

    let promotions = Promotion::query()
        .filter(Promotion::is_active.eq(true))
        .order_by(Promotion::start_at.asc())
        .get()
        .await
        .unwrap_or_default();

    for promo in promotions {
        let s = promo.start_at.to_string();
        let e = promo.end_at.to_string();
        let start_date = s.get(0..10).unwrap_or("").to_string();
        let end_date = e.get(0..10).unwrap_or("").to_string();
        if start_date.as_str() < month_end && end_date.as_str() >= month_start {
            calendar_events.push(CalendarEventItem {
                id: promo.id.to_string(),
                title: promo.name.clone(),
                category: "promo".to_string(),
                start_date: start_date.clone(),
                end_date: end_date.clone(),
            });
        }
        if upcoming_promotions.len() < 5 {
            upcoming_promotions.push(PromotionItem {
                id: promo.id.to_string(),
                name: promo.name,
                start_date,
                end_date,
            });
        }
    }

    (calendar_events, upcoming_promotions)
}

fn calc_delta(current: f64, previous: f64) -> Option<f64> {
    if previous <= 0.0 {
        return None;
    }
    let pct = ((current - previous) / previous) * 100.0;
    Some((pct * 10.0).round() / 10.0)
}

fn mask_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "Pasien".to_string();
    }
    trimmed
        .split_whitespace()
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{first}***"),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_month_bounds(month: Option<&str>) -> (String, String, String) {
    if let Some(m) = month
        && m.len() == 7
        && m.as_bytes()[4] == b'-'
        && let (Ok(y), Ok(mo)) = (m[0..4].parse::<i32>(), m[5..7].parse::<u32>())
        && (1..=12).contains(&mo)
    {
        let start = format!("{y:04}-{mo:02}-01");
        let (ny, nmo) = if mo == 12 { (y + 1, 1) } else { (y, mo + 1) };
        let end = format!("{ny:04}-{nmo:02}-01");
        return (format!("{y:04}-{mo:02}"), start, end);
    }

    let now = laravel::time::Timestamp::now().to_string();
    let ym = now.get(0..7).unwrap_or("2026-12").to_string();
    let y = ym[0..4].parse::<i32>().unwrap_or(2026);
    let mo = ym[5..7].parse::<u32>().unwrap_or(12);
    let start = format!("{y:04}-{mo:02}-01");
    let (ny, nmo) = if mo == 12 { (y + 1, 1) } else { (y, mo + 1) };
    let end = format!("{ny:04}-{nmo:02}-01");
    (ym, start, end)
}

fn shift_date_str(base_date: &str, days_back: i64) -> String {
    let y = base_date.get(0..4).and_then(|s| s.parse::<i32>().ok()).unwrap_or(2026);
    let m = base_date.get(5..7).and_then(|s| s.parse::<i32>().ok()).unwrap_or(12);
    let d = base_date.get(8..10).and_then(|s| s.parse::<i32>().ok()).unwrap_or(1);

    let a = (14 - m) / 12;
    let y2 = y + 4800 - a;
    let m2 = m + 12 * a - 3;
    let jdn = d + (153 * m2 + 2) / 5 + 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 - 32045 - days_back as i32;

    let f = jdn + 1401 + (((4 * jdn + 274277) / 146097) * 3) / 4 - 38;
    let e = 4 * f + 3;
    let g = (e % 1461) / 4;
    let h = 5 * g + 2;
    let out_d = (h % 153) / 5 + 1;
    let out_m = (h / 153 + 2) % 12 + 1;
    let out_y = e / 1461 - 4716 + (14 - out_m) / 12;

    format!("{out_y:04}-{out_m:02}-{out_d:02}")
}
