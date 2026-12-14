use std::collections::HashMap;

use laravel::{db, str::Uuid, time::civil::Date};
use serde::Serialize;

use crate::support::payment_method::CASH_DRAWER_METHODS;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyCashierReport {
    date: String,
    methods: Vec<MethodTotals>,
    shifts: Vec<ShiftReport>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MethodTotals {
    method: String,
    received: f64,
    refunded: f64,
    topups: f64,
    payment_count: i64,
    money_movement: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShiftReport {
    id: Uuid,
    cashier_name: String,
    status: String,
    opened_at: String,
    closed_at: Option<String>,
    opening_cash: f64,
    expected_cash: f64,
    actual_cash: Option<f64>,
    variance_amount: Option<f64>,
    variance_reason: Option<String>,
    methods: Vec<MethodTotals>,
}

pub async fn daily_cashier_report(branch_id: Uuid, date: Date) -> laravel::Result<DailyCashierReport> {
    let date = date.to_string();
    let shift_rows = db::query!(
        "SELECT cs.id, COALESCE(u.name, 'Kasir') AS cashier_name, cs.status,
                to_char(cs.opened_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'DD/MM/YYYY HH24:MI') AS opened_at,
                to_char(cs.closed_at AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Jakarta', 'DD/MM/YYYY HH24:MI') AS closed_at,
                cs.opening_cash::float8 AS opening_cash, cs.expected_cash::float8 AS expected_cash,
                cs.actual_cash::float8 AS actual_cash, cs.variance_amount::float8 AS variance_amount,
                cs.variance_reason
         FROM cashier_sessions cs
         LEFT JOIN users u ON u.id = cs.cashier_id
         WHERE cs.branch_id = {branch_id}
           AND cs.opened_at < (({date}::date + 1)::timestamp AT TIME ZONE 'Asia/Jakarta' AT TIME ZONE 'UTC')
           AND (cs.closed_at IS NULL OR cs.closed_at >= ({date}::date::timestamp AT TIME ZONE 'Asia/Jakarta' AT TIME ZONE 'UTC'))
         ORDER BY cs.opened_at DESC, cs.id"
    )
    .select()
    .await?;
    let shift_ids = shift_rows
        .iter()
        .map(|row| row.try_get::<Uuid>("id"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut totals_by_shift: HashMap<Option<Uuid>, Vec<MethodTotals>> = HashMap::new();

    let rows = db::query!(
        "WITH bounds AS (
             SELECT {date}::date::timestamp AT TIME ZONE 'Asia/Jakarta' AT TIME ZONE 'UTC' AS day_start,
                    ({date}::date + 1)::timestamp AT TIME ZONE 'Asia/Jakarta' AT TIME ZONE 'UTC' AS day_end
         ),
         scoped_shifts AS (
             SELECT shift_id::uuid AS id FROM jsonb_array_elements_text({shift_ids}::jsonb) AS ids(shift_id)
         ),
         movements AS (
             SELECT scope.shift_id, p.payment_method AS method, p.amount AS received,
                    0::numeric AS refunded, CASE WHEN p.is_deposit_topup THEN p.amount ELSE 0 END AS topups,
                    1 AS payment_count
             FROM payments p CROSS JOIN bounds b
             CROSS JOIN LATERAL (
                 SELECT NULL::uuid AS shift_id WHERE p.paid_at >= b.day_start AND p.paid_at < b.day_end
                 UNION ALL
                 SELECT p.cashier_session_id WHERE p.cashier_session_id IN (SELECT id FROM scoped_shifts)
             ) scope
             WHERE p.branch_id = {branch_id} AND p.status = 'succeeded'
               AND (p.cashier_session_id IN (SELECT id FROM scoped_shifts) OR (p.paid_at >= b.day_start AND p.paid_at < b.day_end))
             UNION ALL
             SELECT scope.shift_id, r.payment_method, 0, r.amount, 0, 0
             FROM refunds r CROSS JOIN bounds b
             CROSS JOIN LATERAL (
                 SELECT NULL::uuid AS shift_id WHERE r.completed_at >= b.day_start AND r.completed_at < b.day_end
                 UNION ALL
                 SELECT r.cashier_session_id WHERE r.cashier_session_id IN (SELECT id FROM scoped_shifts)
             ) scope
             WHERE r.branch_id = {branch_id} AND r.status IN ('approved', 'processing', 'completed')
               AND r.completed_at IS NOT NULL
               AND (r.cashier_session_id IN (SELECT id FROM scoped_shifts) OR (r.completed_at >= b.day_start AND r.completed_at < b.day_end))
         )
         SELECT shift_id, method, SUM(received)::float8 AS received, SUM(refunded)::float8 AS refunded,
                SUM(topups)::float8 AS topups, SUM(payment_count)::bigint AS payment_count
         FROM movements GROUP BY shift_id, method ORDER BY method"
    )
    .select()
    .await?;
    for row in rows {
        let method: String = row.try_get("method")?;
        totals_by_shift
            .entry(row.try_get("shift_id")?)
            .or_default()
            .push(MethodTotals {
                money_movement: CASH_DRAWER_METHODS.contains(&method.as_str()),
                method,
                received: row.try_get("received")?,
                refunded: row.try_get("refunded")?,
                topups: row.try_get("topups")?,
                payment_count: row.try_get("payment_count")?,
            });
    }
    let shifts = shift_rows
        .into_iter()
        .map(|row| {
            let id = row.try_get("id")?;
            let opening_cash: f64 = row.try_get("opening_cash")?;
            let methods = totals_by_shift.remove(&Some(id)).unwrap_or_default();
            let expected_cash = row.try_get::<Option<f64>>("expected_cash")?.unwrap_or_else(|| {
                opening_cash
                    + methods
                        .iter()
                        .filter(|line| line.method == "cash")
                        .map(|line| line.received - line.refunded)
                        .sum::<f64>()
            });
            Ok(ShiftReport {
                id,
                cashier_name: row.try_get("cashier_name")?,
                status: row.try_get("status")?,
                opened_at: row.try_get("opened_at")?,
                closed_at: row.try_get("closed_at")?,
                opening_cash,
                expected_cash,
                actual_cash: row.try_get("actual_cash")?,
                variance_amount: row.try_get("variance_amount")?,
                variance_reason: row.try_get("variance_reason")?,
                methods,
            })
        })
        .collect::<laravel::Result<_>>()?;

    Ok(DailyCashierReport {
        date,
        methods: totals_by_shift.remove(&None).unwrap_or_default(),
        shifts,
    })
}
