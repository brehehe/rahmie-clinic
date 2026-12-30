use std::collections::HashMap;
use std::str::FromStr;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::{next_document_number, next_document_number_in_tx};
use crate::events::pharmacy::{InvoiceCreated, PaymentConfirmed, ProductsHandedOver};
use crate::models::{
    Branch, Deposit, DepositTransaction, Handover, HandoverStatus, Invoice, InvoiceItem, InvoiceStatus, Patient,
    Payment, PaymentAllocation, PharmacyOrder, PharmacyOrderItem, Product, ProductStock, StockMovement, Treatment,
    TreatmentOrder, TreatmentOrderItem,
};
use crate::support::document_number::DocumentType;
use crate::support::payment_method::MEMBER_REWARD_METHOD;
use crate::support::promotions::{
    active_member_discount_rules, active_promotion_rules, resolve_discount, resolve_member_discount,
};

pub struct DirectSaleLine {
    pub product_id: Option<Uuid>,
    pub product_name: String,
    pub qty: i32,
}

/// Rejects a sale that asks for more of a product than this branch actually holds.
///
/// Only the branch's own warehouses count: stock in another branch is not available to sell, even
/// when the company owns it. The same definition of "available" is used here and in
/// `deduct_single_product_stock`, which rechecks availability at handover.
async fn ensure_branch_stock(branch_id: Uuid, items: &[DirectSaleLine]) -> laravel::Result<()> {
    let mut requested: std::collections::HashMap<Uuid, i32> = std::collections::HashMap::new();
    for item in items {
        if let Some(pid) = item.product_id
            && item.qty > 0
        {
            *requested.entry(pid).or_insert(0) += item.qty;
        }
    }
    validate_branch_sale_stock(branch_id, requested).await
}

pub(crate) async fn validate_branch_sale_stock(
    branch_id: Uuid,
    requested: std::collections::HashMap<Uuid, i32>,
) -> laravel::Result<()> {
    if requested.is_empty() {
        return Ok(());
    }

    let product_ids: Vec<Uuid> = requested.keys().copied().collect();
    let available = branch_available_stock(branch_id, &product_ids).await?;
    let products = Product::query()
        .filter(Product::id.is_in(product_ids))
        .get()
        .await?;
    let name_by_id: HashMap<Uuid, String> = products.into_iter().map(|p| (p.id, p.name)).collect();

    for (pid, wanted) in requested {
        let have = available.get(&pid).copied().unwrap_or(0);
        if wanted > have {
            let name = name_by_id.get(&pid).map(String::as_str).unwrap_or("Produk");
            invalid!(items => format!("Stok {name} tidak mencukupi (tersedia {have}, diminta {wanted})."));
        }
    }

    Ok(())
}

pub(crate) async fn branch_available_stock(
    branch_id: Uuid,
    product_ids: &[Uuid],
) -> laravel::Result<std::collections::HashMap<Uuid, i32>> {
    if product_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows = db::query!(
        "SELECT ps.product_id, COALESCE(SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0)), 0)::int4 AS available
         FROM product_stocks ps
         INNER JOIN warehouses w ON w.id = ps.warehouse_id
         LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
         WHERE ps.product_id IN ({...product_ids})
           AND w.branch_id = {branch_id}
           AND w.is_active = TRUE
           AND w.deleted_at IS NULL
           AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
         GROUP BY ps.product_id"
    )
    .select()
    .await?;

    rows.into_iter()
        .map(|row| Ok((row.try_get("product_id")?, row.try_get("available")?)))
        .collect()
}

/// One direct-sale line after pricing and promotion, ready to be written.
struct PricedLine {
    product_id: Uuid,
    name: String,
    qty: i32,
    unit_price: Decimal,
    line_total: Decimal,
    discount_amount: Decimal,
    net_total: Decimal,
    promotion_item_id: Option<Uuid>,
    member_discount_id: Option<Uuid>,
    promotion_name: Option<String>,
}

/// Canonical sale type stored on `pharmacy_orders`. Reading code tolerates the legacy `direct`
/// value, but every new order is written as `direct_sale`.
pub const SALE_TYPE_DIRECT: &str = "direct_sale";
pub const SALE_TYPE_PRESCRIPTION: &str = "prescription";

pub struct DirectSaleInput {
    pub branch: Branch,
    pub pharmacist_id: Uuid,
    pub patient_id: Option<Uuid>,
    pub recommended_by_employee_id: Option<Uuid>,
    pub customer_name: String,
    pub customer_phone: String,
    pub items: Vec<DirectSaleLine>,
}

pub async fn create_direct_pharmacy_sale(input: DirectSaleInput) -> laravel::Result<(PharmacyOrder, Invoice)> {
    if input.items.is_empty() {
        return Err(laravel::abort(422));
    }

    let branch_id = input.branch.id;
    let company_id = input.branch.company_id;
    if let Some(patient_id) = input.patient_id {
        crate::actions::patients::require_company_patient(company_id, patient_id).await?;
    }

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());

    // Prices are resolved from the product master; the request may only say which product and how
    // many. Free-text lines without a product are rejected so a sale always has a real price.
    //
    // Stock is checked before anything is written, against this branch's own warehouses only. A
    // direct sale that silently borrowed another branch's stock would leave that branch's stock
    // report wrong and hide the shortage until an opname found it.
    ensure_branch_stock(branch_id, &input.items).await?;

    // Pharmacy sells products, so the same promotion events configured in Marketing apply here.
    // Without this a promotion would silently depend on which screen the cashier happened to use.
    let promotions = active_promotion_rules(company_id).await?;
    let mut priced: Vec<PricedLine> = Vec::with_capacity(input.items.len());
    for item in &input.items {
        if item.qty <= 0 {
            return Err(laravel::abort(422));
        }
        let pid = item.product_id.ok_or_else(|| laravel::abort(422))?;
        let product = Product::query()
            .filter(Product::id.eq(pid) & Product::company_id.eq(company_id) & Product::deleted_at.is_null())
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if !product.is_active || product.requires_prescription {
            return Err(laravel::abort(422));
        }
        let line_total = product.sell_price.clone() * Decimal::from(item.qty);
        // A pharmacy sale has no cashier-entered discount, so only the promotion competes.
        let (discount, promotion) =
            resolve_discount(&promotions, "product", product.id, &line_total, &Decimal::from(0));
        priced.push(PricedLine {
            product_id: product.id,
            name: product.name,
            qty: item.qty,
            unit_price: product.sell_price.clone(),
            line_total: line_total.clone(),
            discount_amount: discount.clone(),
            net_total: line_total - discount,
            promotion_item_id: promotion.as_ref().map(|p| p.promotion_item_id),
            member_discount_id: None,
            promotion_name: promotion.map(|p| p.promotion_name),
        });
    }

    let subtotal: Decimal = priced.iter().map(|line| line.line_total.clone()).sum();
    let member_rules = active_member_discount_rules(company_id, input.patient_id, &subtotal).await?;
    for line in &mut priced {
        if let Some((rule, discount)) = resolve_member_discount(
            &member_rules,
            "product",
            line.qty,
            &line.line_total,
            &line.discount_amount,
        ) {
            let (id, label) = rule.snapshot();
            line.member_discount_id = Some(id);
            line.promotion_item_id = None;
            line.promotion_name = Some(label);
            line.net_total = line.line_total.clone() - discount.clone();
            line.discount_amount = discount;
        }
    }

    let (order, invoice) = db::transaction(async |tx| {
        let discount_total = priced
            .iter()
            .fold(Decimal::from(0), |acc, line| acc + line.discount_amount.clone());
        let grand_total = subtotal.clone() - discount_total.clone();

        if grand_total == Decimal::from(0) && priced.iter().any(|line| line.member_discount_id.is_some()) {
            invalid!(items => "Total tagihan tidak boleh nol dengan diskon anggota.");
        }

        let bill_number = next_document_number_in_tx(
            tx,
            company_id,
            branch_id,
            &input.branch.code,
            DocumentType::PharmacyBill,
            period_year,
            period_month,
        )
        .await?;

        let invoice_number = next_document_number_in_tx(
            tx,
            company_id,
            branch_id,
            &input.branch.code,
            DocumentType::Invoice,
            period_year,
            period_month,
        )
        .await?;

        let order = create!(PharmacyOrder {
            branch_id,
            patient_id: input.patient_id,
            customer_name: input.customer_name.clone(),
            customer_phone: Some(input.customer_phone.clone()),
            bill_number,
            sale_type: SALE_TYPE_DIRECT,
            pharmacist_id: input.pharmacist_id,
            recommended_by_employee_id: input.recommended_by_employee_id,
            subtotal: subtotal.clone(),
            discount_total: discount_total.clone(),
            grand_total: grand_total.clone(),
            handover_status: HandoverStatus::WaitingPayment.as_str(),
        })
        .await?;

        let now = laravel::now();
        let invoice = create!(Invoice {
            company_id,
            branch_id,
            patient_id: input.patient_id,
            invoice_number,
            subtotal,
            discount_total,
            grand_total,
            status: InvoiceStatus::Issued.as_str(),
            discount_reason: None,
            discount_approved_by: None,
            issued_by: Some(input.pharmacist_id),
            issued_at: now,
        })
        .await?;

        for line in &priced {
            let order_item = create!(PharmacyOrderItem {
                pharmacy_order_id: order.id,
                product_id: Some(line.product_id),
                product_name_snapshot: line.name.clone(),
                qty: line.qty,
                unit_price_snapshot: line.unit_price.clone(),
                subtotal: line.net_total.clone(),
            })
            .await?;

            create!(InvoiceItem {
                invoice_id: invoice.id,
                item_type: "pharmacy",
                source_id: order_item.id,
                description: line.name.clone(),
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

        Ok((order, invoice))
    })
    .await?;

    let _ = InvoiceCreated {
        branch_id,
        invoice_id: invoice.id,
    }
    .dispatch()
    .await;

    Ok((order, invoice))
}

pub struct ProcessPaymentInput {
    pub invoice_id: Uuid,
    pub branch_id: Uuid,
    pub cashier_id: Uuid,
    pub payment_method: String,
    pub amount: Decimal,
    pub cash_received: Option<Decimal>,
    pub reference_no: Option<String>,
    pub idempotency_key: String,
    pub deposit_id: Option<Uuid>,
}

/// Returns the caller's open cashier session for the branch, rejecting collection when no shift
/// is open. The row is locked by the unique open-session lookup in `open_cashier_session`.
async fn resolve_open_cashier_session(branch_id: Uuid, cashier_id: Uuid) -> laravel::Result<Uuid> {
    let session_id: Option<Uuid> = db::query!(
        "SELECT id FROM cashier_sessions
         WHERE branch_id = {branch_id} AND cashier_id = {cashier_id} AND status = 'open'
         ORDER BY opened_at DESC
         LIMIT 1
         FOR UPDATE"
    )
    .scalar()
    .await?;

    session_id.ok_or_else(|| laravel::abort_with(409, "Buka shift kasir sebelum mencatat pembayaran."))
}

pub(crate) async fn complete_visit_if_settled(visit_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    db::query!(
        "UPDATE visits
         SET status = 'completed', completed_at = COALESCE(completed_at, {now}), updated_at = {now}
         WHERE id = {visit_id} AND status IN ('examined', 'in_treatment')
           AND NOT EXISTS (
                SELECT 1 FROM treatment_orders
                WHERE visit_id = {visit_id} AND status NOT IN ('completed', 'cancelled')
           )
           AND NOT EXISTS (
                SELECT 1 FROM treatment_order_items item
                JOIN treatment_orders ord ON ord.id = item.treatment_order_id
                WHERE ord.visit_id = {visit_id} AND ord.status = 'completed' AND item.status <> 'cancelled'
                  AND NOT EXISTS (
                      SELECT 1 FROM invoice_items line
                      JOIN invoices bill ON bill.id = line.invoice_id
                      WHERE line.item_type = 'treatment' AND line.source_id = item.id
                        AND bill.visit_id = {visit_id} AND bill.status = 'paid'
                  )
           )
           AND NOT EXISTS (
                SELECT 1 FROM prescriptions
                WHERE visit_id = {visit_id} AND status NOT IN ('dispensed', 'cancelled')
           )
           AND NOT EXISTS (
                SELECT 1 FROM pharmacy_orders
                WHERE visit_id = {visit_id} AND handover_status NOT IN ('handed_over', 'cancelled')
           )
           AND NOT EXISTS (
                SELECT 1 FROM invoices
                WHERE visit_id = {visit_id} AND status NOT IN ('paid', 'voided')
           )"
    )
    .update()
    .await?;
    Ok(())
}

async fn replay_payment(input: &ProcessPaymentInput) -> laravel::Result<Option<Payment>> {
    let existing = Payment::query()
        .filter(Payment::idempotency_key.eq(&input.idempotency_key))
        .first()
        .await?;
    let Some(payment) = existing else {
        return Ok(None);
    };
    let payment_id = payment.id;
    let invoice_id = input.invoice_id;
    let matches_invoice = db::query!(
        "SELECT EXISTS (
            SELECT 1 FROM payment_allocations WHERE payment_id = {payment_id} AND invoice_id = {invoice_id}
        )"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    if !matches_invoice
        || payment.branch_id != input.branch_id
        || payment.amount != input.amount
        || payment.processed_by != input.cashier_id
        || payment.payment_method != input.payment_method
        || payment.cash_received != input.cash_received
        || payment.reference_no != input.reference_no
    {
        return Err(laravel::abort(409));
    }
    if let Some(deposit_id) = input.deposit_id {
        let was_used = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM deposit_transactions
                WHERE payment_id = {payment_id} AND deposit_id = {deposit_id} AND tx_type = 'usage'
            )"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if !was_used {
            return Err(laravel::abort(409));
        }
    }
    Ok(Some(payment))
}

pub async fn process_invoice_payment(input: ProcessPaymentInput) -> laravel::Result<Payment> {
    process_invoice_payment_with_deposit_qty(input, None).await
}

pub async fn process_invoice_payment_with_deposit_qty(
    input: ProcessPaymentInput,
    deposit_qty_used: Option<i32>,
) -> laravel::Result<Payment> {
    let is_reward = input.payment_method == MEMBER_REWARD_METHOD;
    if input.amount < Decimal::from(0)
        || input.amount != input.amount.round(2)
        || (input.payment_method != "deposit"
            && !is_reward
            && !crate::support::payment_method::CASH_DRAWER_METHODS.contains(&input.payment_method.as_str()))
    {
        return Err(laravel::abort(422));
    }

    let is_deposit = input.payment_method == "deposit";
    if is_deposit != input.deposit_id.is_some() || (is_deposit && input.cash_received.is_some()) {
        return Err(laravel::abort(422));
    }

    if let Some(existing) = replay_payment(&input).await? {
        return Ok(existing);
    }

    if matches!(input.payment_method.as_str(), "transfer" | "qris" | "card") {
        let trimmed_ref = input
            .reference_no
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let Some(ref_val) = trimmed_ref else {
            return Err(laravel::abort_with(
                422,
                "Nomor referensi wajib diisi untuk pembayaran QRIS, Transfer Bank, atau Kartu EDC.",
            ));
        };
        if ref_val.len() < 4 || ref_val.len() > 64 {
            return Err(laravel::abort_with(
                422,
                "Nomor referensi harus terdiri dari 4 sampai 64 karakter.",
            ));
        }
        let dup_ref: bool = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM payments
                WHERE branch_id = {input.branch_id}
                  AND payment_method = {input.payment_method}
                  AND LOWER(TRIM(reference_no)) = LOWER({ref_val})
                  AND status NOT IN ('voided', 'refunded', 'failed')
            )"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if dup_ref {
            return Err(laravel::abort_with(
                422,
                "Nomor referensi sudah digunakan pada pembayaran lain.",
            ));
        }
    }
    if is_reward
        && (crate::actions::patients::member_reward_redemption_percent().is_none()
            || input.cash_received.is_some()
            || input.deposit_id.is_some()
            || input.reference_no.is_some())
    {
        return Err(laravel::abort(422));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(input.branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    // Every collection is tied to the cashier's open shift so reconciliation stays intact,
    // regardless of the payment method.
    let session_id = resolve_open_cashier_session(input.branch_id, input.cashier_id).await?;

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());

    let pay_number = next_document_number(
        branch.company_id,
        branch.id,
        &branch.code,
        DocumentType::Payment,
        period_year,
        period_month,
    )
    .await?;

    let bkm_number = if input.deposit_id.is_some() {
        Some(
            next_document_number(
                branch.company_id,
                branch.id,
                &branch.code,
                DocumentType::DepositReceipt,
                period_year,
                period_month,
            )
            .await?,
        )
    } else {
        None
    };

    let (payment, is_now_paid) = db::transaction(async |tx| {
        let invoice_id = input.invoice_id;
        let branch_id = input.branch_id;
        let visit_id: Option<Option<Uuid>> = db::query!(
            tx,
            "SELECT visit_id FROM invoices WHERE id = {invoice_id} AND branch_id = {branch_id}"
        )
        .scalar()
        .await?;
        if let Some(visit_id) = visit_id.flatten() {
            crate::actions::clinical::lock_visit(visit_id).await?;
        }
        let _locked: Option<Uuid> = db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar()
            .await?;

        let mut invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice_id) & Invoice::branch_id.eq(input.branch_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if let Some(existing) = replay_payment(&input).await? {
            return Ok((existing, None));
        }
        if !matches!(invoice.status.as_str(), "issued" | "partially_paid") {
            return Err(laravel::abort(409));
        }

        if invoice.paid_amount == Decimal::from(0)
            && db::query!(
                tx,
                "SELECT EXISTS (
                 SELECT 1 FROM invoice_items ii JOIN pharmacy_order_items poi ON poi.id = ii.source_id
                 JOIN pharmacy_orders po ON po.id = poi.pharmacy_order_id
                 WHERE ii.invoice_id = {invoice_id} AND ii.item_type = 'pharmacy'
                   AND po.prescription_id IS NOT NULL AND po.prescription_verified_by IS NULL
             )"
            )
            .scalar::<bool>()
            .await?
            .unwrap_or(false)
        {
            return Err(laravel::abort(409));
        }

        // Never collect more than what is still owed. Allow Rp 0 settlement only when grand_total is 0.
        let outstanding = invoice.grand_total.clone() - invoice.paid_amount.clone();
        if outstanding < Decimal::from(0) || (outstanding == Decimal::from(0) && invoice.grand_total > Decimal::from(0)) {
            return Err(laravel::abort(409));
        }
        if outstanding > Decimal::from(0) && input.amount <= Decimal::from(0) {
            return Err(laravel::abort(422));
        }
        if input.amount > outstanding {
            return Err(laravel::abort(422));
        }

        // Cash tendered must cover the amount actually applied to the invoice.
        if input.payment_method == "cash"
            && let Some(received) = input.cash_received.as_ref()
            && *received < input.amount
        {
            return Err(laravel::abort(422));
        }

        if invoice.paid_amount == Decimal::from(0) || input.amount == outstanding {
            let mut requested = invoice_item_stock(tx, invoice_id).await?;
            let orders = db::query!(
                tx,
                "SELECT DISTINCT po.id, po.prescription_id FROM pharmacy_orders po
                 JOIN pharmacy_order_items poi ON poi.pharmacy_order_id = po.id
                 JOIN invoice_items ii ON ii.source_id = poi.id AND ii.item_type = 'pharmacy'
                 WHERE ii.invoice_id = {invoice_id} AND po.prescription_id IS NOT NULL ORDER BY po.id"
            )
            .select()
            .await?;
            for row in orders {
                let order_id: Uuid = row.try_get("id")?;
                let prescription_id: Uuid = row.try_get("prescription_id")?;
                for (product_id, qty) in prescription_ingredient_stock(tx, order_id, prescription_id).await? {
                    add_required_stock(&mut requested, product_id, qty)?;
                }
            }
            validate_branch_sale_stock(branch_id, requested).await?;
        }

        let change_amount = if let Some(ref received) = input.cash_received {
            if *received > input.amount {
                received.clone() - input.amount.clone()
            } else {
                Decimal::from(0)
            }
        } else {
            Decimal::from(0)
        };

        let payment_id = laravel::str::uuid7();
        let payment = create!(Payment {
            id: payment_id,
            branch_id: input.branch_id,
            cashier_session_id: Some(session_id),
            patient_id: invoice.patient_id,
            payment_number: pay_number.clone(),
            payment_method: input.payment_method.clone(),
            amount: input.amount.clone(),
            cash_received: input.cash_received.clone(),
            change_amount,
            reference_no: input.reference_no.clone(),
            idempotency_key: input.idempotency_key.clone(),
            status: "succeeded",
            is_deposit_topup: false,
            paid_at: laravel::now(),
            processed_by: input.cashier_id,
        })
        .await?;

        create!(PaymentAllocation {
            payment_id: payment.id,
            invoice_id: invoice.id,
            allocated_amount: input.amount.clone(),
        })
        .await?;

        if is_deposit {
            let dep_id = input.deposit_id.ok_or_else(|| laravel::abort(422))?;
            let _dep_lock: Option<Uuid> = db::query!(tx, "SELECT id FROM deposits WHERE id = {dep_id} FOR UPDATE")
                .scalar()
                .await?;

            let mut deposit = Deposit::query()
                .filter(Deposit::id.eq(dep_id))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(404))?;

            // A deposit may only pay an invoice for the same patient.
            if deposit.branch_id != input.branch_id
                || deposit.company_id != invoice.company_id
                || invoice.patient_id != Some(deposit.patient_id)
            {
                return Err(laravel::abort(404));
            }

            if deposit.balance < input.amount {
                return Err(laravel::abort(409));
            }

            let qty_used = deposit_qty_used.unwrap_or(0);
            if qty_used < 0 || (qty_used > 0 && deposit.remaining_qty < qty_used) {
                return Err(laravel::abort(409));
            }

            let new_balance = deposit.balance.clone() - input.amount.clone();
            let new_qty = deposit.remaining_qty - qty_used;
            update!(deposit {
                balance: new_balance.clone(),
                remaining_qty: new_qty,
                updated_at: laravel::now(),
            })
            .await?;

            if let Some(doc_num) = bkm_number {
                create!(DepositTransaction {
                    deposit_id: deposit.id,
                    branch_id: input.branch_id,
                    document_number: doc_num,
                    tx_type: "usage",
                    amount: input.amount.clone(),
                    qty_delta: -qty_used,
                    balance_after: new_balance,
                    invoice_id: Some(invoice.id),
                    payment_id: Some(payment.id),
                    created_by: Some(input.cashier_id),
                    created_at: laravel::now(),
                })
                .await?;
            }
        }

        if is_reward {
            Box::pin(crate::actions::patients::redeem_member_reward(
                tx,
                &invoice,
                payment.id,
                &input.amount,
                input.cashier_id,
            ))
            .await?;
        }

        let new_paid = invoice.paid_amount.clone() + input.amount.clone();
        let fully_paid = new_paid >= invoice.grand_total;
        let new_status = if fully_paid {
            InvoiceStatus::Paid.as_str()
        } else {
            InvoiceStatus::PartiallyPaid.as_str()
        };

        update!(invoice {
            paid_amount: new_paid,
            status: new_status,
        })
        .await?;

        if fully_paid {
            stage_pos_product_handover(tx, &invoice, &branch, input.cashier_id).await?;
            let ready = HandoverStatus::ReadyForPickup.as_str();
            db::query!(
                tx,
                "UPDATE pharmacy_orders
                 SET handover_status = {ready}
                 WHERE id IN (
                    SELECT poi.pharmacy_order_id
                    FROM pharmacy_order_items poi
                    INNER JOIN invoice_items ii ON ii.source_id = poi.id AND ii.item_type = 'pharmacy'
                    WHERE ii.invoice_id = {invoice_id}
                 ) AND handover_status = 'waiting_payment'"
            )
            .update()
            .await?;

            // Commissions, referral reward, and visit completion follow payment, never precede it.
            crate::actions::treatments::settle_commissions_for_invoice(tx, invoice.id).await?;
            Box::pin(crate::actions::patients::credit_referral_reward(
                tx,
                invoice.id,
                input.cashier_id,
            ))
            .await?;
            if let Some(visit_id) = invoice.visit_id {
                complete_visit_if_settled(visit_id).await?;
            }
        }

        Ok((payment, Some(fully_paid)))
    })
    .await?;

    let Some(is_now_paid) = is_now_paid else {
        return Ok(payment);
    };

    let _ = record_audit_log(AuditEntry {
        company_id: Some(branch.company_id),
        branch_id: Some(input.branch_id),
        actor_id: Some(input.cashier_id),
        action: "payment.confirmed".to_string(),
        resource_type: "invoice".to_string(),
        resource_id: Some(input.invoice_id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({
            "payment_id": payment.id,
            "method": payment.payment_method,
            "fully_paid": is_now_paid,
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    if is_now_paid {
        let _ = PaymentConfirmed {
            branch_id: input.branch_id,
            invoice_id: input.invoice_id,
        }
        .dispatch()
        .await;
    }

    Ok(payment)
}

pub async fn handover_pharmacy_order(
    order_id: Uuid,
    branch_id: Uuid,
    pharmacist_id: Uuid,
    received_by_name: Option<String>,
) -> laravel::Result<Handover> {
    let handover = db::transaction(async |tx| {
        let visit_id: Option<Option<Uuid>> = db::query!(
            tx,
            "SELECT visit_id FROM pharmacy_orders WHERE id = {order_id} AND branch_id = {branch_id}"
        )
        .scalar()
        .await?;
        if let Some(visit_id) = visit_id.flatten() {
            crate::actions::clinical::lock_visit(visit_id).await?;
        }
        db::query!(
            tx,
            "SELECT id FROM pharmacy_orders WHERE id = {order_id} AND branch_id = {branch_id} FOR UPDATE"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

        let mut order = PharmacyOrder::query()
            .filter(PharmacyOrder::id.eq(order_id) & PharmacyOrder::branch_id.eq(branch_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let invoice_id: Option<Uuid> = db::query!(
            tx,
            "SELECT ii.invoice_id
             FROM invoice_items ii
             INNER JOIN pharmacy_order_items poi ON poi.id = ii.source_id AND ii.item_type = 'pharmacy'
             WHERE poi.pharmacy_order_id = {order_id}
             LIMIT 1"
        )
        .scalar()
        .await?;

        let invoice_id = invoice_id.ok_or_else(|| laravel::abort(409))?;
        let invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if !HandoverStatus::can_handover(&invoice.status, &order.handover_status) {
            return Err(laravel::abort(409));
        }

        let inv_id = invoice.id;
        let already_deducted: i64 = db::query!(
            tx,
            "SELECT COUNT(*)::bigint FROM stock_movements
             WHERE (reference_type = 'invoice' AND reference_id = {inv_id})
                OR (reference_type = 'pharmacy_order' AND reference_id = {order_id})"
        )
        .scalar()
        .await?
        .unwrap_or(0);

        if already_deducted == 0 {
            let rows = db::query!(
                tx,
                "SELECT product_id, SUM(qty)::int4 AS qty FROM pharmacy_order_items
                 WHERE pharmacy_order_id = {order_id} AND product_id IS NOT NULL
                 GROUP BY product_id ORDER BY product_id"
            )
            .select()
            .await?;
            for row in rows {
                deduct_single_product_stock(
                    tx,
                    branch_id,
                    row.try_get("product_id")?,
                    row.try_get("qty")?,
                    &order.bill_number,
                    "pharmacy_order",
                    order_id,
                    pharmacist_id,
                )
                .await?;
            }
        }

        if let Some(rx_id) = order.prescription_id {
            db::query!(tx, "UPDATE prescriptions SET status = 'dispensed' WHERE id = {rx_id}")
                .update()
                .await?;

            deduct_stock_for_prescription_ingredients(
                tx,
                branch_id,
                order.id,
                &order.bill_number,
                rx_id,
                pharmacist_id,
            )
            .await?;
        }

        let handover = create!(Handover {
            branch_id,
            pharmacy_order_id: order.id,
            invoice_id: invoice.id,
            handed_over_by: pharmacist_id,
            received_by_name,
            handed_over_at: laravel::now(),
        })
        .await?;

        update!(order {
            handover_status: HandoverStatus::HandedOver.as_str(),
        })
        .await?;

        if let Some(visit_id) = order.visit_id {
            complete_visit_if_settled(visit_id).await?;
        }

        Ok(handover)
    })
    .await?;

    let _ = ProductsHandedOver {
        branch_id,
        pharmacy_order_id: order_id,
    }
    .dispatch()
    .await;

    Ok(handover)
}

async fn invoice_item_stock(tx: &mut db::AnyTransaction<'_>, invoice_id: Uuid) -> laravel::Result<HashMap<Uuid, i32>> {
    db::query!(
        tx,
        "SELECT COALESCE(poi.product_id, p.id) AS product_id, SUM(ii.qty)::int4 AS qty
         FROM invoice_items ii
         LEFT JOIN pharmacy_order_items poi ON poi.id = ii.source_id AND ii.item_type = 'pharmacy'
         LEFT JOIN products p ON p.id = ii.source_id AND poi.id IS NULL
         WHERE ii.invoice_id = {invoice_id} AND ii.item_type IN ('product', 'pharmacy')
           AND COALESCE(poi.product_id, p.id) IS NOT NULL
         GROUP BY COALESCE(poi.product_id, p.id)"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| Ok((row.try_get("product_id")?, row.try_get("qty")?)))
    .collect()
}

fn add_required_stock(requested: &mut HashMap<Uuid, i32>, product_id: Uuid, qty: i32) -> laravel::Result<()> {
    let amount = requested.entry(product_id).or_default();
    *amount = amount.checked_add(qty).ok_or_else(|| laravel::abort(422))?;
    Ok(())
}

async fn stage_pos_product_handover(
    tx: &mut db::AnyTransaction<'_>,
    invoice: &Invoice,
    branch: &Branch,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let rows = db::query!(
        tx,
        "SELECT ii.id, ii.source_id, p.name, ii.qty, ii.unit_price, ii.discount_amount, ii.line_total
         FROM invoice_items ii JOIN products p ON p.id = ii.source_id AND p.company_id = {invoice.company_id}
         WHERE ii.invoice_id = {invoice.id} AND ii.item_type IN ('product', 'pharmacy')
           AND NOT EXISTS (SELECT 1 FROM pharmacy_order_items poi WHERE poi.id = ii.source_id)
         ORDER BY ii.id"
    )
    .select()
    .await?;
    if rows.is_empty() {
        return Ok(());
    }

    let discount_total: Decimal = rows
        .iter()
        .map(|row| row.try_get::<Decimal>("discount_amount"))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum();
    let grand_total: Decimal = rows
        .iter()
        .map(|row| row.try_get::<Decimal>("line_total"))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum();
    let (year, month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
    let bill_number = next_document_number(
        branch.company_id,
        branch.id,
        &branch.code,
        DocumentType::PharmacyBill,
        year,
        month,
    )
    .await?;
    let customer_name = if let Some(patient_id) = invoice.patient_id {
        Patient::find_or_fail(patient_id).await?.name
    } else {
        "Pelanggan Langsung (Walk-in)".to_string()
    };
    let order = create!(PharmacyOrder {
        branch_id: branch.id,
        visit_id: invoice.visit_id,
        patient_id: invoice.patient_id,
        customer_name,
        bill_number,
        sale_type: SALE_TYPE_DIRECT,
        pharmacist_id: actor_id,
        subtotal: grand_total.clone() + discount_total.clone(),
        grand_total,
        discount_total,
        handover_status: HandoverStatus::WaitingPayment.as_str(),
    })
    .await?;
    for row in rows {
        let line_id: Uuid = row.try_get("id")?;
        let product_id: Uuid = row.try_get("source_id")?;
        let order_item = create!(PharmacyOrderItem {
            pharmacy_order_id: order.id,
            product_id: Some(product_id),
            product_name_snapshot: row.try_get::<String>("name")?,
            qty: row.try_get::<i32>("qty")?,
            unit_price_snapshot: row.try_get::<Decimal>("unit_price")?,
            discount_amount: row.try_get::<Decimal>("discount_amount")?,
            subtotal: row.try_get::<Decimal>("line_total")?,
        })
        .await?;
        db::query!(
            tx,
            "UPDATE invoice_items SET source_id = {order_item.id}, item_type = 'pharmacy' WHERE id = {line_id}"
        )
        .update()
        .await?;
    }
    Ok(())
}

async fn deduct_stock_for_prescription_ingredients(
    tx: &mut db::AnyTransaction<'_>,
    branch_id: Uuid,
    order_id: Uuid,
    bill_number: &str,
    prescription_id: Uuid,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let already: i64 = db::query!(
        tx,
        "SELECT COUNT(*)::bigint FROM stock_movements
         WHERE reference_type = 'pharmacy_handover' AND reference_id = {order_id}"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    if already > 0 {
        return Ok(());
    }

    let mut needed: Vec<_> = prescription_ingredient_stock(tx, order_id, prescription_id)
        .await?
        .into_iter()
        .collect();
    needed.sort_by_key(|(product_id, _)| *product_id);
    for (product_id, qty) in needed {
        deduct_single_product_stock(
            tx,
            branch_id,
            product_id,
            qty,
            bill_number,
            "pharmacy_handover",
            order_id,
            actor_id,
        )
        .await?;
    }
    Ok(())
}

async fn prescription_ingredient_stock(
    tx: &mut db::AnyTransaction<'_>,
    order_id: Uuid,
    prescription_id: Uuid,
) -> laravel::Result<HashMap<Uuid, i32>> {
    let rows = db::query!(
        tx,
        "SELECT pi.ingredients_json::text AS ingredients_json, pi.qty AS prescribed_qty,
                COALESCE(poi.qty, pi.qty) AS fulfillment_qty, poi.ingredient_plan::text AS ingredient_plan,
                poi.ingredient_approved_by IS NOT NULL AS approved
         FROM prescription_items pi
         LEFT JOIN pharmacy_order_items poi
           ON poi.pharmacy_order_id = {order_id} AND poi.prescription_item_id = pi.id
         WHERE pi.prescription_id = {prescription_id}
           AND pi.is_compounded
           AND (pi.ingredients_json IS NOT NULL OR poi.ingredient_plan IS NOT NULL)"
    )
    .select()
    .await?;

    let mut requested = HashMap::new();
    for row in rows {
        if let Some(plan) = row.try_get::<Option<String>>("ingredient_plan")? {
            if !row.try_get::<bool>("approved")? {
                return Err(laravel::abort(409));
            }
            let ingredients: Vec<crate::actions::pharmacy::CompoundIngredientPlanLine> =
                serde_json::from_str(&plan).map_err(|err| laravel::Error::msg(err.to_string()))?;
            for line in ingredients {
                add_required_stock(&mut requested, line.product_id, line.qty)?;
            }
            continue;
        }
        let Some(json_str) = row.try_get::<Option<String>>("ingredients_json").ok().flatten() else {
            continue;
        };
        let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&json_str) else {
            continue;
        };
        let prescribed_qty: i32 = row.try_get("prescribed_qty")?;
        let fulfillment_qty: i32 = row.try_get("fulfillment_qty")?;
        let fulfillment_ratio = f64::from(fulfillment_qty) / f64::from(prescribed_qty.max(1));
        for item in items {
            let Some(pid_str) = item.get("productId").and_then(|v| v.as_str()) else {
                continue;
            };
            let Ok(prod_id) = Uuid::parse_str(pid_str) else {
                continue;
            };
            let qty_val = item
                .get("qty")
                .and_then(|v| v.as_str())
                .and_then(|s| s.trim().parse::<f64>().ok())
                .or_else(|| item.get("qty").and_then(|v| v.as_f64()))
                .unwrap_or(1.0);
            let qty = ((qty_val * fulfillment_ratio).ceil() as i32).max(1);

            add_required_stock(&mut requested, prod_id, qty)?;
        }
    }

    Ok(requested)
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn deduct_single_product_stock(
    tx: &mut db::AnyTransaction<'_>,
    branch_id: Uuid,
    prod_id: Uuid,
    qty: i32,
    document_number: &str,
    reference_type: &str,
    reference_id: Uuid,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let now = laravel::now();
    // FEFO: earliest expiry first. Expired batches are skipped so they can never be sold.
    //
    // The lookup is limited to the selling branch's own warehouses. Ordering another branch's stock
    // last is not enough: it would let a branch with no stock complete the sale by silently draining
    // someone else's inventory, which corrupts the other branch's stock report and hides the
    // shortage instead of reporting it.
    let stock_rows = db::query!(
        tx,
        "SELECT ps.id
         FROM product_stocks ps
         INNER JOIN warehouses w ON w.id = ps.warehouse_id
         LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
         WHERE ps.product_id = {prod_id}
           AND w.branch_id = {branch_id}
           AND w.is_active = TRUE
           AND w.deleted_at IS NULL
           AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
         ORDER BY pb.expired_date ASC NULLS LAST,
                  ps.on_hand_qty DESC
         FOR UPDATE OF ps"
    )
    .select()
    .await?;

    let stock_ids: Vec<Uuid> = stock_rows
        .into_iter()
        .filter_map(|r| r.try_get::<Uuid>("id").ok())
        .collect();

    let mut remaining = qty;
    for ps_id in &stock_ids {
        if remaining <= 0 {
            break;
        }
        let Some(mut st) = ProductStock::query()
            .filter(ProductStock::id.eq(*ps_id))
            .first()
            .await?
        else {
            continue;
        };
        let avail = st.available_qty();
        if avail <= 0 {
            continue;
        }
        let take = remaining.min(avail);
        let new_on_hand = (st.on_hand_qty - take).max(0);
        update!(st {
            on_hand_qty: new_on_hand,
            updated_at: now.clone(),
        })
        .await?;

        create!(StockMovement {
            warehouse_id: st.warehouse_id,
            product_id: prod_id,
            product_batch_id: st.product_batch_id,
            movement_type: "sale_out",
            qty_delta: -take,
            balance_after: new_on_hand,
            document_number: document_number.to_string(),
            reference_type: Some(reference_type.to_string()),
            reference_id: Some(reference_id),
            actor_id: Some(actor_id),
            created_at: now.clone(),
        })
        .await?;

        remaining -= take;
    }

    if remaining > 0 {
        // Insufficient (or expired-only) stock must fail the whole transaction, never post a
        // negative balance.
        return Err(laravel::abort(409));
    }

    Ok(())
}

async fn find_or_create_visit_invoice(
    branch: &Branch,
    visit_id: Uuid,
    patient_id: Uuid,
    actor_id: Uuid,
) -> laravel::Result<Invoice> {
    let branch_id = branch.id;
    let existing: Option<Uuid> = db::query!(
        "SELECT id FROM invoices
         WHERE visit_id = {visit_id} AND branch_id = {branch_id} AND status = 'issued' AND paid_amount = 0
         ORDER BY issued_at, id LIMIT 1 FOR UPDATE"
    )
    .scalar()
    .await?;
    if let Some(id) = existing {
        return Invoice::query()
            .filter(Invoice::id.eq(id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404));
    }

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

    let inv = create!(Invoice {
        company_id: branch.company_id,
        branch_id: branch.id,
        patient_id: Some(patient_id),
        visit_id: Some(visit_id),
        invoice_number,
        subtotal: Decimal::from(0),
        grand_total: Decimal::from(0),
        status: InvoiceStatus::Issued.as_str(),
        discount_reason: None,
        discount_approved_by: None,
        issued_by: Some(actor_id),
        issued_at: laravel::now(),
    })
    .await?;

    Ok(inv)
}

#[derive(db::FromRow)]
struct VisitInvoiceLine {
    id: Uuid,
    item_type: String,
    qty: i32,
    gross: Decimal,
    discount_amount: Decimal,
    member_discount_id: Option<Uuid>,
    base_discount: Decimal,
    base_promotion_id: Option<Uuid>,
    base_promotion_name: Option<String>,
    eligible: bool,
}

pub(crate) async fn price_visit_invoice(invoice: &mut Invoice, allow_member_discount: bool) -> laravel::Result<()> {
    let invoice_id = invoice.id;
    let rows: Vec<VisitInvoiceLine> = db::query!(
        "SELECT ii.id, ii.item_type, ii.qty, ii.line_total + ii.discount_amount AS gross,
                ii.discount_amount, ii.member_discount_id,
                COALESCE(ii.base_discount_amount, ii.discount_amount) AS base_discount,
                CASE WHEN ii.base_discount_amount IS NULL THEN ii.promotion_item_id ELSE ii.base_promotion_item_id END AS base_promotion_id,
                CASE WHEN ii.base_discount_amount IS NULL THEN ii.promotion_name ELSE ii.base_promotion_name END AS base_promotion_name,
                (ii.item_type IN ('treatment', 'product') OR poi.product_id IS NOT NULL) AS eligible
         FROM invoice_items ii
         LEFT JOIN pharmacy_order_items poi ON ii.item_type = 'pharmacy' AND poi.id = ii.source_id
         WHERE ii.invoice_id = {invoice_id}"
    )
    .select_as::<VisitInvoiceLine>()
    .await?;

    let subtotal: Decimal = rows.iter().map(|line| line.gross.clone()).sum();
    let rules = if allow_member_discount {
        active_member_discount_rules(invoice.company_id, invoice.patient_id, &subtotal).await?
    } else {
        Vec::new()
    };
    let candidates: Vec<_> = rows
        .iter()
        .map(|line| {
            if !line.eligible {
                return None;
            }
            resolve_member_discount(&rules, &line.item_type, line.qty, &line.gross, &line.base_discount)
        })
        .collect();
    let proposed_discount: Decimal = rows
        .iter()
        .zip(&candidates)
        .map(|(line, candidate)| {
            candidate
                .as_ref()
                .map_or_else(|| line.base_discount.clone(), |(_, amount)| amount.clone())
        })
        .sum();
    // An automatic clinical handoff must not leave the visit waiting on a zero-value payment.
    let apply_member = subtotal.clone() - proposed_discount + invoice.tax_total.clone() > Decimal::from(0);

    let mut discount_total = Decimal::from(0);
    for (line, candidate) in rows.into_iter().zip(candidates) {
        let member = candidate.filter(|_| apply_member);
        let (discount, member_id, member_label) = match member {
            Some((rule, amount)) => {
                let (id, label) = rule.snapshot();
                (amount, Some(id), Some(label))
            }
            None => (line.base_discount.clone(), None, None),
        };
        discount_total += discount.clone();
        if line.member_discount_id == member_id && line.discount_amount == discount {
            continue;
        }

        let id = line.id;
        let net = line.gross - discount.clone();
        let promotion_id = line.base_promotion_id.filter(|_| member_id.is_none());
        let promotion_name = member_label.or_else(|| line.base_promotion_name.clone());
        let base_discount = line.base_discount;
        let base_promotion_id = line.base_promotion_id;
        let base_promotion_name = line.base_promotion_name;
        db::query!(
            "UPDATE invoice_items
             SET discount_amount = {discount}, line_total = {net}, member_discount_id = {member_id},
                 promotion_item_id = {promotion_id}, promotion_name = {promotion_name},
                 base_discount_amount = {base_discount}, base_promotion_item_id = {base_promotion_id},
                 base_promotion_name = {base_promotion_name}
             WHERE id = {id}"
        )
        .update()
        .await?;
    }

    db::query!(
        "UPDATE pharmacy_order_items poi
         SET subtotal = ii.line_total, discount_amount = ii.discount_amount
         FROM invoice_items ii
         WHERE ii.invoice_id = {invoice_id} AND ii.item_type = 'pharmacy' AND ii.source_id = poi.id
           AND (poi.subtotal, poi.discount_amount) IS DISTINCT FROM (ii.line_total, ii.discount_amount)"
    )
    .update()
    .await?;
    db::query!(
        "UPDATE pharmacy_orders po
         SET subtotal = totals.net + totals.discount, discount_total = totals.discount,
             grand_total = totals.net, updated_at = NOW()
         FROM (
             SELECT poi.pharmacy_order_id, SUM(poi.subtotal) AS net, SUM(poi.discount_amount) AS discount
             FROM pharmacy_order_items poi
             WHERE poi.pharmacy_order_id IN (
                 SELECT linked.pharmacy_order_id
                 FROM pharmacy_order_items linked JOIN invoice_items ii ON ii.source_id = linked.id
                 WHERE ii.invoice_id = {invoice_id} AND ii.item_type = 'pharmacy'
             )
             GROUP BY poi.pharmacy_order_id
         ) totals
         WHERE po.id = totals.pharmacy_order_id
           AND (po.subtotal, po.discount_total, po.grand_total)
               IS DISTINCT FROM (totals.net + totals.discount, totals.discount, totals.net)"
    )
    .update()
    .await?;

    let grand_total = subtotal.clone() - discount_total.clone() + invoice.tax_total.clone();
    update!(invoice {
        subtotal,
        discount_total,
        grand_total
    })
    .await?;
    Ok(())
}

pub(crate) enum TreatmentBillingPrice {
    CurrentPromotions,
    Snapshot,
}

pub(crate) async fn bill_treatment_order(
    order: &TreatmentOrder,
    actor_id: Uuid,
    pricing: TreatmentBillingPrice,
) -> laravel::Result<Option<Invoice>> {
    if !matches!(order.status.as_str(), "ordered" | "completed") {
        return Err(laravel::abort(422));
    }
    let branch = Branch::query()
        .filter(Branch::id.eq(order.branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let order_id = order.id;
    let billed_items = db::query!(
        "SELECT ii.source_id
         FROM invoice_items ii
         JOIN treatment_order_items toi ON toi.id = ii.source_id
         JOIN invoices i ON i.id = ii.invoice_id
         WHERE ii.item_type = 'treatment' AND toi.treatment_order_id = {order_id}
           AND i.visit_id = {order.visit_id} AND i.branch_id = {order.branch_id}
           AND i.status NOT IN ('draft', 'voided')"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| row.try_get::<Uuid>("source_id"))
    .collect::<laravel::Result<std::collections::HashSet<_>>>()?;
    let items: Vec<_> = TreatmentOrderItem::query()
        .filter(TreatmentOrderItem::treatment_order_id.eq(order.id))
        .get()
        .await?
        .into_iter()
        .filter(|item| item.status != "cancelled" && !billed_items.contains(&item.id))
        .collect();
    if items.is_empty() {
        return Ok(None);
    }

    let mut invoice = find_or_create_visit_invoice(&branch, order.visit_id, order.patient_id, actor_id).await?;
    Box::pin(append_visit_treatments(&mut invoice, items, pricing)).await?;
    Ok(Some(invoice))
}

pub(crate) async fn append_visit_treatments(
    invoice: &mut Invoice,
    items: Vec<TreatmentOrderItem>,
    pricing: TreatmentBillingPrice,
) -> laravel::Result<()> {
    let promotions = match pricing {
        TreatmentBillingPrice::CurrentPromotions => active_promotion_rules(invoice.company_id).await?,
        TreatmentBillingPrice::Snapshot => Vec::new(),
    };

    for item in items {
        let treatment_name = Treatment::query()
            .filter(Treatment::id.eq(item.treatment_id))
            .first()
            .await?
            .map(|t| t.name)
            .unwrap_or_else(|| "Tindakan Medis".to_string());

        // The order item stores the master price, so a treatment promotion applies the same way it
        // does at the POS counter.
        let (discount, promotion) = resolve_discount(
            &promotions,
            "treatment",
            item.treatment_id,
            &item.subtotal,
            &Decimal::from(0),
        );
        let net_total = item.subtotal.clone() - discount.clone();

        create!(InvoiceItem {
            invoice_id: invoice.id,
            item_type: "treatment",
            source_id: item.id,
            description: treatment_name,
            qty: item.qty,
            unit_price: item.unit_price_snapshot.clone(),
            discount_amount: discount.clone(),
            line_total: net_total,
            promotion_item_id: promotion.as_ref().map(|p| p.promotion_item_id),
            promotion_name: promotion.map(|p| p.promotion_name),
        })
        .await?;
    }

    Box::pin(price_visit_invoice(
        invoice,
        matches!(pricing, TreatmentBillingPrice::CurrentPromotions),
    ))
    .await?;

    let event = InvoiceCreated {
        branch_id: invoice.branch_id,
        invoice_id: invoice.id,
    };
    db::after_commit(async move || {
        let _ = event.dispatch().await;
        Ok(())
    })
    .await?;

    Ok(())
}

/// Automatically creates a PharmacyOrder and appends pharmacy items to the visit's POS invoice when a doctor finalizes a prescription.
pub(crate) async fn sync_prescription_to_pharmacy_and_pos(
    branch: &Branch,
    visit_id: Uuid,
    patient_id: Uuid,
    prescription_id: Uuid,
    doctor_id: Uuid,
) -> laravel::Result<()> {
    let existing = PharmacyOrder::query()
        .filter(PharmacyOrder::prescription_id.eq(prescription_id))
        .first()
        .await?;
    if let Some(ref po) = existing
        && po.handover_status != HandoverStatus::WaitingPayment.as_str()
    {
        return Ok(());
    }

    let rx_rows = db::query!(
        "SELECT id, product_id, product_name_snapshot, qty, is_compounded, racikan_group, dosage_form, ingredients_json::text AS ingredients_json
         FROM prescription_items
         WHERE prescription_id = {prescription_id}"
    )
    .select()
    .await?;
    if rx_rows.is_empty() {
        return Ok(());
    }

    let patient = Patient::query().filter(Patient::id.eq(patient_id)).first().await?;
    let customer_name = patient
        .as_ref()
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Pasien Klinik".to_string());
    let customer_phone = patient.and_then(|p| p.phone);

    let mut invoice = find_or_create_visit_invoice(branch, visit_id, patient_id, doctor_id).await?;
    let promotions = active_promotion_rules(branch.company_id).await?;
    let order = if let Some(mut po) = existing {
        let po_id = po.id;
        db::query!(
            "DELETE FROM invoice_items
             WHERE item_type = 'pharmacy'
               AND source_id IN (SELECT id FROM pharmacy_order_items WHERE pharmacy_order_id = {po_id})"
        )
        .update()
        .await?;
        db::query!("DELETE FROM pharmacy_order_items WHERE pharmacy_order_id = {po_id}")
            .update()
            .await?;
        update!(po {
            customer_name,
            customer_phone,
            pharmacist_id: doctor_id,
            subtotal: Decimal::from(0),
            discount_total: Decimal::from(0),
            grand_total: Decimal::from(0),
        })
        .await?;
        po
    } else {
        let (period_year, period_month) =
            crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
        let bill_number = next_document_number(
            branch.company_id,
            branch.id,
            &branch.code,
            DocumentType::PharmacyBill,
            period_year,
            period_month,
        )
        .await?;
        create!(PharmacyOrder {
            branch_id: branch.id,
            visit_id: Some(visit_id),
            prescription_id: Some(prescription_id),
            patient_id: Some(patient_id),
            customer_name,
            customer_phone,
            bill_number,
            sale_type: SALE_TYPE_PRESCRIPTION,
            pharmacist_id: doctor_id,
            subtotal: Decimal::from(0),
            grand_total: Decimal::from(0),
            handover_status: HandoverStatus::WaitingPayment.as_str(),
        })
        .await?
    };

    for row in rx_rows {
        let prod_id = row.try_get::<Option<Uuid>>("product_id").ok().flatten();
        let raw_name: String = row.try_get("product_name_snapshot").unwrap_or_default();
        let qty: i32 = row.try_get("qty").unwrap_or(1).max(1);
        let is_compounded: bool = row.try_get("is_compounded").unwrap_or(false);
        let racikan_group: Option<String> = row.try_get("racikan_group").ok().flatten();
        let dosage_form: Option<String> = row.try_get("dosage_form").ok().flatten();
        let ing_json = row.try_get::<Option<String>>("ingredients_json").ok().flatten();

        let prod_name = if is_compounded {
            let group_prefix = racikan_group
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|g| format!("[{g}] "))
                .unwrap_or_else(|| "[Racikan] ".to_string());
            let form_suffix = dosage_form
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|f| format!(" ({f})"))
                .unwrap_or_default();
            if raw_name.starts_with('[') {
                raw_name
            } else {
                format!("{group_prefix}{raw_name}{form_suffix}")
            }
        } else {
            raw_name
        };

        let (unit_price, line_total) = if let Some(pid) = prod_id {
            let price = Product::query()
                .filter(Product::id.eq(pid))
                .first()
                .await?
                .map(|p| p.sell_price)
                .unwrap_or_else(|| Decimal::from(0));
            let lt = price.clone() * Decimal::from(qty);
            (price, lt)
        } else if is_compounded {
            let mut sum_f = 0.0_f64;
            if let Some(json_str) = ing_json
                && let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&json_str)
            {
                for item in items {
                    if let Some(pid_str) = item.get("productId").and_then(|v| v.as_str())
                        && let Ok(pid) = Uuid::parse_str(pid_str)
                        && let Some(prod) = Product::query().filter(Product::id.eq(pid)).first().await?
                    {
                        let p_num: f64 = prod.sell_price.to_string().parse().unwrap_or(0.0);
                        let q_num = item
                            .get("qty")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.trim().parse::<f64>().ok())
                            .or_else(|| item.get("qty").and_then(|v| v.as_f64()))
                            .unwrap_or(1.0)
                            .max(1.0);
                        sum_f += p_num * q_num;
                    }
                }
            }
            let total_dec = Decimal::from_str(&format!("{sum_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
            let unit_dec =
                Decimal::from_str(&format!("{:.2}", sum_f / f64::from(qty))).unwrap_or_else(|_| Decimal::from(0));
            (unit_dec, total_dec)
        } else {
            (Decimal::from(0), Decimal::from(0))
        };

        // A compounded (racikan) line has no single product to match a promotion against, and its
        // price is the sum of its ingredients, so promotions only apply to plain product lines.
        let (discount, promotion) = match prod_id {
            Some(pid) => resolve_discount(&promotions, "product", pid, &line_total, &Decimal::from(0)),
            None => (Decimal::from(0), None),
        };
        let net_total = line_total.clone() - discount.clone();

        let order_item = create!(PharmacyOrderItem {
            pharmacy_order_id: order.id,
            product_id: prod_id,
            product_name_snapshot: prod_name.clone(),
            qty,
            unit_price_snapshot: unit_price.clone(),
            subtotal: net_total.clone(),
        })
        .await?;

        if is_compounded && prod_id.is_none() {
            let prescription_item_id: Uuid = row.try_get("id")?;
            db::query!(
                "UPDATE pharmacy_order_items SET prescription_item_id = {prescription_item_id} WHERE id = {order_item.id}"
            )
            .update()
            .await?;
        }

        create!(InvoiceItem {
            invoice_id: invoice.id,
            item_type: "pharmacy",
            source_id: order_item.id,
            description: prod_name,
            qty,
            unit_price,
            discount_amount: discount.clone(),
            line_total: net_total,
            promotion_item_id: promotion.as_ref().map(|p| p.promotion_item_id),
            promotion_name: promotion.map(|p| p.promotion_name),
        })
        .await?;
    }

    Box::pin(price_visit_invoice(&mut invoice, true)).await?;

    let event = InvoiceCreated {
        branch_id: branch.id,
        invoice_id: invoice.id,
    };
    db::after_commit(async move || {
        let _ = event.dispatch().await;
        Ok(())
    })
    .await
}
