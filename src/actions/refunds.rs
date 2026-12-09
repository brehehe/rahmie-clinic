use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::models::{Invoice, InvoiceStatus, Payment, Refund};

pub struct RequestRefundInput {
    pub invoice_id: Uuid,
    pub branch_id: Uuid,
    pub amount: Decimal,
    pub reason: String,
    pub requested_by: Uuid,
}

/// Amount already refunded for an invoice (approved or completed).
async fn already_refunded(invoice_id: Uuid) -> laravel::Result<Decimal> {
    let total: Option<Decimal> = db::query!(
        "SELECT COALESCE(SUM(amount), 0)
         FROM refunds
         WHERE invoice_id = {invoice_id} AND status IN ('approved', 'processing', 'completed')"
    )
    .scalar()
    .await?;
    Ok(total.unwrap_or_else(|| Decimal::from(0)))
}

/// Refundable amount is what has actually been paid minus what was already refunded. The invoice
/// status must be paid or partially refunded; a voided invoice has nothing to refund.
pub async fn refundable_amount(invoice: &Invoice) -> laravel::Result<Decimal> {
    if invoice.status == InvoiceStatus::Voided.as_str() {
        return Ok(Decimal::from(0));
    }
    let refunded = already_refunded(invoice.id).await?;
    let refundable = invoice.paid_amount.clone() - refunded;
    Ok(if refundable < Decimal::from(0) {
        Decimal::from(0)
    } else {
        refundable
    })
}

/// Records a refund request. It does not move money yet; approval is a separate step
/// (maker ≠ checker) so the two actions cannot be performed by the same request.
pub async fn request_refund(input: RequestRefundInput) -> laravel::Result<Refund> {
    let reason = input.reason.trim().to_string();
    if reason.is_empty() || input.amount <= Decimal::from(0) {
        return Err(laravel::abort(422));
    }

    let invoice = Invoice::query()
        .filter(Invoice::id.eq(input.invoice_id) & Invoice::branch_id.eq(input.branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if invoice.status == InvoiceStatus::Voided.as_str() {
        return Err(laravel::abort(409));
    }
    if input.amount > refundable_amount(&invoice).await? {
        return Err(laravel::abort(422));
    }

    // Attach the refund to the most recent successful payment for this invoice.
    let invoice_id = invoice.id;
    let payment_id: Option<Uuid> = db::query!(
        "SELECT p.id
         FROM payments p
         INNER JOIN payment_allocations pa ON pa.payment_id = p.id
         WHERE pa.invoice_id = {invoice_id} AND p.status = 'succeeded'
         ORDER BY p.paid_at DESC
         LIMIT 1"
    )
    .scalar()
    .await?;
    let payment_id = payment_id.ok_or_else(|| laravel::abort(409))?;

    // Money goes back the same way it came in; a cash sale is refunded in cash.
    let payment_method: String = db::query!("SELECT payment_method FROM payments WHERE id = {payment_id} LIMIT 1")
        .scalar()
        .await?
        .unwrap_or_else(|| "cash".to_string());

    let refund_id = laravel::str::uuid7();
    let refund_number = format!("RFD-{:X}", refund_id.simple());
    let refund = create!(Refund {
        id: refund_id,
        branch_id: input.branch_id,
        invoice_id: invoice.id,
        payment_id,
        refund_number,
        amount: input.amount,
        reason,
        status: "requested".to_string(),
        requested_by: input.requested_by,
        approved_by: None,
        completed_at: None,
        payment_method,
        cashier_session_id: None,
        cashier_id: None,
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(input.branch_id),
        actor_id: Some(input.requested_by),
        action: "refund.requested".to_string(),
        resource_type: "refund".to_string(),
        resource_id: Some(refund.id),
        request_id: None,
        before_data: None,
        after_data: Some(serde_json::json!({
            "invoice_id": invoice.id,
            "amount": refund.amount.clone(),
            "status": refund.status,
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(refund)
}

/// Approves a pending refund and records it as money out.
///
/// The `refunds` row itself is the cash-out record: it carries the payment method and, when the
/// approver has a shift open, the shift that handed the money back. Cashier reports and the shift
/// expected-cash calculation both read from it, so a refund can no longer change an invoice status
/// while leaving the drawer and the reports untouched.
pub async fn approve_refund(mut refund: Refund, approver_id: Uuid, branch_id: Uuid) -> laravel::Result<Refund> {
    if refund.branch_id != branch_id {
        return Err(laravel::abort(404));
    }
    if refund.status != "requested" {
        return Err(laravel::abort(409));
    }
    // Maker ≠ checker.
    if refund.requested_by == approver_id {
        return Err(laravel::abort(403));
    }

    // Attribute the payout to the approver's open shift when there is one, so that shift's expected
    // cash reflects the money that left the drawer. Approval is not refused without a shift: a
    // manager may approve from the back office, and inventing a hard requirement here would block
    // refunds on a policy nobody agreed to. The refund is still recorded and still reported.
    let open_session: Option<Uuid> = db::query!(
        "SELECT id FROM cashier_sessions
         WHERE branch_id = {branch_id} AND cashier_id = {approver_id} AND status = 'open'
         ORDER BY opened_at DESC
         LIMIT 1"
    )
    .scalar()
    .await?;

    let approved = db::transaction(async |tx| {
        update!(refund {
            status: "approved".to_string(),
            approved_by: Some(approver_id),
            completed_at: Some(laravel::now()),
            cashier_session_id: open_session,
            cashier_id: Some(approver_id),
        })
        .await?;

        let invoice_id = refund.invoice_id;
        let _locked: Option<Uuid> = db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar()
            .await?;

        let invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        // Mark the invoice refunded when the full paid amount has been returned.
        let refunded = db::query!(
            tx,
            "SELECT COALESCE(SUM(amount), 0)
             FROM refunds
             WHERE invoice_id = {invoice_id} AND status IN ('approved', 'processing', 'completed')"
        )
        .scalar::<Decimal>()
        .await?
        .unwrap_or_else(|| Decimal::from(0));

        let fully_refunded = refunded >= invoice.paid_amount;
        let next_status = if fully_refunded {
            InvoiceStatus::Refunded.as_str()
        } else {
            invoice.status.as_str()
        };
        if next_status != invoice.status {
            db::query!(
                tx,
                "UPDATE invoices SET status = {next_status}, updated_at = NOW() WHERE id = {invoice_id}"
            )
            .update()
            .await?;
        }

        Ok(refund)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(branch_id),
        actor_id: Some(approver_id),
        action: "refund.approved".to_string(),
        resource_type: "refund".to_string(),
        resource_id: Some(approved.id),
        request_id: None,
        before_data: None,
        after_data: Some(serde_json::json!({ "status": approved.status, "amount": approved.amount })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(approved)
}

/// Convenience for the payment record linked to a refund, so callers can audit it.
pub async fn refund_payment(refund: &Refund) -> laravel::Result<Option<Payment>> {
    Payment::query().filter(Payment::id.eq(refund.payment_id)).first().await
}
