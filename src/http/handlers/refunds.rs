use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::rbac::{require_permission, user_has_branch_access};
use crate::actions::refunds::{RequestRefundInput, approve_refund, request_refund};
use crate::models::{Invoice, Refund, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRefundForm {
    #[validate(required)]
    pub invoice_id: Uuid,
    pub amount: Decimal,
    #[validate(required, max_length(500))]
    pub reason: String,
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

    request_refund(RequestRefundInput {
        invoice_id: invoice.id,
        branch_id: invoice.branch_id,
        amount: input.amount,
        reason: input.reason,
        requested_by: user.id,
    })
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
