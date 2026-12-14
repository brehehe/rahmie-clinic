use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::rbac::{require_permission, user_has_branch_access, user_has_permission};
use crate::actions::refunds::{RequestRefundInput, approve_refund, request_refund_from_payment};
use crate::models::{Invoice, Refund, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRefundForm {
    #[validate(required)]
    pub invoice_id: Uuid,
    pub payment_id: Option<Uuid>,
    pub amount: Decimal,
    #[validate(required, max_length(500))]
    pub reason: String,
}

#[laravel::query]
pub struct RefundFilters {
    pub invoice_number: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefundSourceRow {
    invoice_id: Uuid,
    payment_id: Uuid,
    payment_number: String,
    method: String,
    available: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefundRow {
    id: Uuid,
    invoice_number: String,
    payment_number: String,
    method: String,
    amount: String,
    reason: String,
    status: String,
    can_approve: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<RefundFilters>,
) -> laravel::Result<Page> {
    let (can_request, can_approve) = tokio::try_join!(
        user_has_permission(user.id, "payments.refund"),
        user_has_permission(user.id, "payments.approve"),
    )?;
    if !can_request && !can_approve {
        return Err(laravel::abort(403));
    }
    let branch_id = session
        .get::<String>("active_branch_id")
        .and_then(|id| id.parse().ok())
        .or(user.default_branch_id)
        .ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let invoice_number = filters.invoice_number.as_deref().unwrap_or("").trim().to_uppercase();
    let sources = if can_request && !invoice_number.is_empty() {
        db::query!(
            "SELECT i.id AS invoice_id, p.id AS payment_id, p.payment_number, p.payment_method,
                    sum(a.allocated_amount) - COALESCE((
                        SELECT sum(r.amount) FROM refunds r WHERE r.invoice_id = i.id AND r.payment_id = p.id
                        AND r.status IN ('requested', 'approved', 'processing', 'completed')
                    ), 0) AS available
             FROM invoices i JOIN payment_allocations a ON a.invoice_id = i.id
             JOIN payments p ON p.id = a.payment_id
             WHERE i.branch_id = {branch_id} AND p.branch_id = {branch_id} AND i.invoice_number = {invoice_number}
               AND i.status NOT IN ('voided', 'refunded') AND p.status = 'succeeded'
               AND (p.payment_method <> 'deposit' OR EXISTS (
                    SELECT 1 FROM deposit_transactions dt
                    WHERE dt.invoice_id = i.id AND dt.payment_id = p.id AND dt.tx_type = 'usage'
               ))
             GROUP BY i.id, p.id ORDER BY p.paid_at DESC, p.id DESC"
        )
        .select()
        .await?
    } else {
        Vec::new()
    };
    let mut refundable = Vec::new();
    for row in sources {
        let available = row.try_get::<Decimal>("available")?;
        if available > Decimal::from(0) {
            refundable.push(RefundSourceRow {
                invoice_id: row.try_get("invoice_id")?,
                payment_id: row.try_get("payment_id")?,
                payment_number: row.try_get("payment_number")?,
                method: row.try_get("payment_method")?,
                available: available.to_string(),
            });
        }
    }

    let refunds = db::query!(
        "SELECT r.id, i.invoice_number, p.payment_number, r.payment_method, r.amount, r.reason, r.requested_by, r.status
         FROM refunds r JOIN invoices i ON i.id = r.invoice_id JOIN payments p ON p.id = r.payment_id
         WHERE r.branch_id = {branch_id} AND i.branch_id = {branch_id} AND p.branch_id = {branch_id}
           AND (({invoice_number} = '' AND r.status = 'requested') OR i.invoice_number = {invoice_number})
         ORDER BY (r.status = 'requested') DESC, r.created_at ASC, r.id ASC LIMIT 50"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| -> laravel::Result<_> {
        let status: String = row.try_get("status")?;
        Ok(RefundRow {
            id: row.try_get("id")?,
            invoice_number: row.try_get("invoice_number")?,
            payment_number: row.try_get("payment_number")?,
            method: row.try_get("payment_method")?,
            amount: row.try_get::<Decimal>("amount")?.to_string(),
            reason: row.try_get("reason")?,
            can_approve: can_approve && status == "requested" && row.try_get::<Uuid>("requested_by")? != user.id,
            status,
        })
    })
    .collect::<laravel::Result<Vec<_>>>()?;

    Ok(inertia::render(
        "pos/Refunds",
        props! {
            "invoiceNumber" => invoice_number,
            "canRequest" => can_request,
            "refundable" => refundable,
            "refunds" => refunds,
        },
    ))
}

/// Requesting a refund needs `payments.refund`; approving needs `payments.approve` and a different
/// user (maker ≠ checker).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreRefundForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "payments.refund").await?;

    let invoice = Invoice::query()
        .filter(Invoice::id.eq(input.invoice_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if !user_has_branch_access(user.id, invoice.branch_id).await? {
        return Err(laravel::abort(404));
    }

    request_refund_from_payment(
        RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: invoice.branch_id,
            amount: input.amount,
            reason: input.reason,
            requested_by: user.id,
        },
        input.payment_id,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn approve(Authenticated(user): Authenticated<User>, refund: Refund) -> laravel::Result<Redirect> {
    require_permission(user.id, "payments.approve").await?;
    if !user_has_branch_access(user.id, refund.branch_id).await? {
        return Err(laravel::abort(404));
    }
    let branch_id = refund.branch_id;

    approve_refund(refund, user.id, branch_id).await?;

    Ok(Redirect::back())
}
