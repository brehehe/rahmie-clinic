use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::models::{DepositTransaction, Invoice, InvoiceStatus, Payment, Refund};
use crate::support::payment_method::MEMBER_REWARD_METHOD;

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
    request_refund_from_payment(input, None).await
}

pub async fn request_refund_from_payment(
    input: RequestRefundInput,
    payment_id: Option<Uuid>,
) -> laravel::Result<Refund> {
    let reason = input.reason.trim().to_string();
    if reason.is_empty() || input.amount <= Decimal::from(0) || input.amount != input.amount.round(2) {
        return Err(laravel::abort(422));
    }

    let invoice_id = input.invoice_id;
    let branch_id = input.branch_id;
    let refund = db::transaction(async |tx| {
        db::query!(
            tx,
            "SELECT id FROM invoices WHERE id = {invoice_id} AND branch_id = {branch_id} FOR UPDATE"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
        let invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if invoice.status == InvoiceStatus::Voided.as_str() {
            return Err(laravel::abort(409));
        }
        if input.amount > refundable_amount(&invoice).await? {
            return Err(laravel::abort(422));
        }

        let sources = db::query!(
            tx,
            "SELECT p.id, p.payment_method
             FROM payments p JOIN payment_allocations pa ON pa.payment_id = p.id
             WHERE pa.invoice_id = {invoice_id} AND p.branch_id = {branch_id} AND p.status = 'succeeded'
               AND ({payment_id}::uuid IS NULL OR p.id = {payment_id})
             GROUP BY p.id ORDER BY p.paid_at DESC, p.id DESC"
        )
        .select()
        .await?;
        if payment_id.is_none()
            && sources.len() > 1
            && sources.iter().any(|row| {
                row.try_get::<String>("payment_method")
                    .is_ok_and(|method| matches!(method.as_str(), MEMBER_REWARD_METHOD | "deposit"))
            })
        {
            return Err(laravel::abort(422));
        }
        let source = sources
            .first()
            .ok_or_else(|| laravel::abort(if payment_id.is_some() { 404 } else { 409 }))?;
        let payment_id: Uuid = source.try_get("id")?;
        let payment_method: String = source.try_get("payment_method")?;
        if payment_method == "deposit" {
            deposit_payment_account(tx, &invoice, payment_id).await?;
        }
        let available = source_refundable(tx, invoice_id, payment_id, &payment_method, true).await?;
        if input.amount > available {
            return Err(laravel::abort(422));
        }

        let refund_id = laravel::str::uuid7();
        create!(Refund {
            id: refund_id,
            branch_id,
            invoice_id,
            payment_id,
            refund_number: format!("RFD-{:X}", refund_id.simple()),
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
        .await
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
            "invoice_id": invoice_id,
            "payment_id": refund.payment_id,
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

async fn source_refundable(
    tx: &mut db::AnyTransaction<'_>,
    invoice_id: Uuid,
    payment_id: Uuid,
    method: &str,
    reserve_requested: bool,
) -> laravel::Result<Decimal> {
    Ok(db::query!(
        tx,
        "SELECT COALESCE(SUM(a.allocated_amount), 0) - (
            SELECT COALESCE(SUM(r.amount), 0) FROM refunds r
            WHERE r.invoice_id = {invoice_id} AND r.payment_id = {payment_id}
              AND (r.status IN ('approved', 'processing', 'completed') OR ({reserve_requested} AND r.status = 'requested'))
         )
         FROM payment_allocations a JOIN payments p ON p.id = a.payment_id
         WHERE a.invoice_id = {invoice_id} AND p.id = {payment_id} AND p.payment_method = {method}
           AND p.status = 'succeeded'"
    )
    .scalar::<Decimal>()
    .await?
    .unwrap_or_default())
}

async fn deposit_payment_account(
    tx: &mut db::AnyTransaction<'_>,
    invoice: &Invoice,
    payment_id: Uuid,
) -> laravel::Result<Uuid> {
    let invoice_id = invoice.id;
    let company_id = invoice.company_id;
    let branch_id = invoice.branch_id;
    let patient_id = invoice.patient_id.ok_or_else(|| laravel::abort(409))?;
    db::query!(
        tx,
        "SELECT d.id
         FROM deposit_transactions dt JOIN deposits d ON d.id = dt.deposit_id
         WHERE dt.payment_id = {payment_id} AND dt.invoice_id = {invoice_id} AND dt.tx_type = 'usage'
           AND dt.branch_id = {branch_id} AND dt.qty_delta <= 0
           AND d.company_id = {company_id} AND d.branch_id = {branch_id} AND d.patient_id = {patient_id}
           AND NOT EXISTS (
               SELECT 1 FROM refunds r WHERE r.payment_id = {payment_id}
                 AND r.status IN ('approved', 'processing', 'completed')
                 AND NOT EXISTS (SELECT 1 FROM deposit_transactions restored WHERE restored.refund_id = r.id)
           )"
    )
    .scalar::<Uuid>()
    .await?
    .ok_or_else(|| laravel::abort(409))
}

async fn restore_deposit_payment(
    tx: &mut db::AnyTransaction<'_>,
    deposit_id: Uuid,
    refund: &Refund,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let amount = refund.amount.clone();
    let payment_id = refund.payment_id;
    let usage_row = db::query!(
        tx,
        "SELECT qty_delta, amount FROM deposit_transactions
         WHERE payment_id = {payment_id} AND deposit_id = {deposit_id} AND tx_type = 'usage'
         ORDER BY created_at DESC LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next();
    let qty_to_restore: i32 = match usage_row {
        Some(row) => {
            let usage_qty_delta: i32 = row.try_get("qty_delta").unwrap_or(0);
            let usage_amount: Decimal = row.try_get("amount").unwrap_or_else(|_| Decimal::from(0));
            if usage_qty_delta < 0 && amount >= usage_amount {
                -usage_qty_delta
            } else {
                0
            }
        }
        None => 0,
    };

    let balance = db::query!(
        tx,
        "UPDATE deposits SET balance = balance + {amount}, remaining_qty = remaining_qty + {qty_to_restore}, updated_at = NOW()
         WHERE id = {deposit_id} RETURNING balance"
    )
    .update_returning_as::<Decimal>()
    .await?
    .ok_or_else(|| laravel::abort(409))?;

    create!(DepositTransaction {
        deposit_id,
        branch_id: refund.branch_id,
        document_number: refund.refund_number.clone(),
        tx_type: "refund_restore",
        amount,
        qty_delta: qty_to_restore,
        balance_after: balance,
        payment_id: Some(refund.payment_id),
        refund_id: Some(refund.id),
        invoice_id: Some(refund.invoice_id),
        created_by: Some(actor_id),
        created_at: laravel::now(),
    })
    .await?;
    Ok(())
}

/// Approves a pending refund and records it as money out.
///
/// The `refunds` row itself is the cash-out record: it carries the payment method and, when the
/// approver has a shift open, the shift that handed the money back. Cashier reports and the shift
/// expected-cash calculation both read from it, so a refund can no longer change an invoice status
/// while leaving the drawer and the reports untouched.
pub async fn approve_refund(refund: Refund, approver_id: Uuid, branch_id: Uuid) -> laravel::Result<Refund> {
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
        let invoice_id = refund.invoice_id;
        db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let mut refund = Refund::query()
            .filter(Refund::id.eq(refund.id) & Refund::status.eq("requested"))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(409))?;
        if refund.amount > refundable_amount(&invoice).await? {
            return Err(laravel::abort(409));
        }

        let is_reward = refund.payment_method == MEMBER_REWARD_METHOD;
        let deposit_account = if refund.payment_method == "deposit" {
            Some(deposit_payment_account(tx, &invoice, refund.payment_id).await?)
        } else {
            None
        };
        if refund.amount > source_refundable(tx, invoice_id, refund.payment_id, &refund.payment_method, false).await? {
            return Err(laravel::abort(409));
        }

        update!(refund {
            status: "approved".to_string(),
            approved_by: Some(approver_id),
            completed_at: Some(laravel::now()),
            cashier_session_id: if is_reward || deposit_account.is_some() {
                None
            } else {
                open_session
            },
            cashier_id: Some(approver_id),
        })
        .await?;

        if let Some(deposit_id) = deposit_account {
            Box::pin(restore_deposit_payment(tx, deposit_id, &refund, approver_id)).await?;
        }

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

        if is_reward {
            Box::pin(crate::actions::patients::restore_member_reward(
                tx,
                &invoice,
                &refund,
                approver_id,
            ))
            .await?;
        } else {
            let external_refunded = db::query!(
                tx,
                "SELECT COALESCE(SUM(amount), 0) FROM refunds
                 WHERE invoice_id = {invoice_id} AND payment_method <> 'reward'
                   AND status IN ('approved', 'processing', 'completed')"
            )
            .scalar::<Decimal>()
            .await?
            .unwrap_or_default();
            Box::pin(crate::actions::patients::reverse_referral_reward(
                tx,
                &invoice,
                &external_refunded,
                approver_id,
            ))
            .await?;
        }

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
