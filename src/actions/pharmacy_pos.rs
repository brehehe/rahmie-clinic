use std::str::FromStr;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::next_document_number;
use crate::events::pharmacy::{InvoiceCreated, PaymentConfirmed, ProductsHandedOver};
use crate::models::{
    Branch, Deposit, DepositTransaction, Handover, HandoverStatus, Invoice, InvoiceItem, InvoiceStatus, Patient,
    Payment, PaymentAllocation, PharmacyOrder, PharmacyOrderItem, Product, ProductStock, StockMovement, Treatment,
    TreatmentOrder, TreatmentOrderItem,
};
use crate::support::document_number::DocumentType;

pub struct DirectSaleLine {
    pub product_id: Option<Uuid>,
    pub product_name: String,
    pub qty: i32,
    pub unit_price: Decimal,
}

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

    let bill_number = next_document_number(
        company_id,
        branch_id,
        &input.branch.code,
        DocumentType::PharmacyBill,
        2026,
        12,
    )
    .await?;

    let invoice_number = next_document_number(
        company_id,
        branch_id,
        &input.branch.code,
        DocumentType::Invoice,
        2026,
        12,
    )
    .await?;

    let (order, invoice) = db::transaction(async |_tx| {
        let mut grand_total = Decimal::from(0);
        for item in &input.items {
            if item.qty <= 0 {
                return Err(laravel::abort(422));
            }
            if let Some(pid) = item.product_id
                && let Some(prod) = Product::query().filter(Product::id.eq(pid)).first().await?
                && prod.requires_prescription
            {
                return Err(laravel::abort(422));
            }
            let qty_dec = Decimal::from(item.qty);
            grand_total += item.unit_price.clone() * qty_dec;
        }

        let order = create!(PharmacyOrder {
            branch_id,
            patient_id: input.patient_id,
            customer_name: input.customer_name.clone(),
            customer_phone: Some(input.customer_phone.clone()),
            bill_number,
            sale_type: "direct",
            pharmacist_id: input.pharmacist_id,
            recommended_by_employee_id: input.recommended_by_employee_id,
            subtotal: grand_total.clone(),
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
            subtotal: grand_total.clone(),
            grand_total,
            status: InvoiceStatus::Issued.as_str(),
            issued_by: Some(input.pharmacist_id),
            issued_at: now,
        })
        .await?;

        for item in &input.items {
            let line_total = item.unit_price.clone() * Decimal::from(item.qty);
            let order_item = create!(PharmacyOrderItem {
                pharmacy_order_id: order.id,
                product_id: item.product_id,
                product_name_snapshot: item.product_name.clone(),
                qty: item.qty,
                unit_price_snapshot: item.unit_price.clone(),
                subtotal: line_total.clone(),
            })
            .await?;

            create!(InvoiceItem {
                invoice_id: invoice.id,
                item_type: "pharmacy",
                source_id: order_item.id,
                description: item.product_name.clone(),
                qty: item.qty,
                unit_price: item.unit_price.clone(),
                line_total,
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
    pub cashier_session_id: Option<Uuid>,
    pub payment_method: String,
    pub amount: Decimal,
    pub cash_received: Option<Decimal>,
    pub reference_no: Option<String>,
    pub idempotency_key: String,
    pub deposit_id: Option<Uuid>,
}

pub async fn process_invoice_payment(input: ProcessPaymentInput) -> laravel::Result<Payment> {
    if input.amount <= Decimal::from(0) {
        return Err(laravel::abort(422));
    }

    if let Some(existing) = Payment::query()
        .filter(Payment::idempotency_key.eq(&input.idempotency_key))
        .first()
        .await?
    {
        return Ok(existing);
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(input.branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let bkm_number = if input.deposit_id.is_some() {
        Some(
            next_document_number(
                branch.company_id,
                branch.id,
                &branch.code,
                DocumentType::DepositReceipt,
                2026,
                12,
            )
            .await?,
        )
    } else {
        None
    };

    let (payment, is_now_paid) = db::transaction(async |tx| {
        let invoice_id = input.invoice_id;
        let _locked: Option<Uuid> = db::query!(tx, "SELECT id FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .scalar()
            .await?;

        let mut invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice_id) & Invoice::branch_id.eq(input.branch_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if invoice.status == InvoiceStatus::Paid.as_str() || invoice.status == InvoiceStatus::Voided.as_str() {
            return Err(laravel::abort(409));
        }

        if input.payment_method == "deposit" {
            let dep_id = input.deposit_id.ok_or_else(|| laravel::abort(422))?;
            let _dep_lock: Option<Uuid> = db::query!(tx, "SELECT id FROM deposits WHERE id = {dep_id} FOR UPDATE")
                .scalar()
                .await?;

            let mut deposit = Deposit::query()
                .filter(Deposit::id.eq(dep_id))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(404))?;

            if deposit.balance < input.amount {
                return Err(laravel::abort(409));
            }

            let new_balance = deposit.balance.clone() - input.amount.clone();
            update!(deposit {
                balance: new_balance.clone(),
            })
            .await?;

            if let Some(doc_num) = bkm_number {
                create!(DepositTransaction {
                    deposit_id: deposit.id,
                    branch_id: input.branch_id,
                    document_number: doc_num,
                    tx_type: "usage",
                    amount: input.amount.clone(),
                    balance_after: new_balance,
                    invoice_id: Some(invoice.id),
                    created_by: Some(input.cashier_id),
                    created_at: laravel::now(),
                })
                .await?;
            }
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
            cashier_session_id: input.cashier_session_id,
            patient_id: invoice.patient_id,
            payment_number: format!("PAY-{:X}", payment_id.simple()),
            payment_method: input.payment_method.clone(),
            amount: input.amount.clone(),
            cash_received: input.cash_received.clone(),
            change_amount,
            reference_no: input.reference_no.clone(),
            idempotency_key: input.idempotency_key.clone(),
            status: "succeeded",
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

            deduct_stock_for_paid_invoice(
                tx,
                input.branch_id,
                invoice.id,
                &invoice.invoice_number,
                input.cashier_id,
            )
            .await?;
        }

        Ok((payment, fully_paid))
    })
    .await?;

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
             WHERE reference_type = 'invoice' AND reference_id = {inv_id}"
        )
        .scalar()
        .await?
        .unwrap_or(0);

        if already_deducted == 0 {
            deduct_stock_for_paid_invoice(tx, branch_id, inv_id, &invoice.invoice_number, pharmacist_id).await?;
        }

        if let Some(rx_id) = order.prescription_id {
            db::query!(
                tx,
                "UPDATE prescriptions SET status = 'dispensed' WHERE id = {rx_id}"
            )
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

async fn deduct_stock_for_paid_invoice(
    tx: &mut db::AnyTransaction<'_>,
    branch_id: Uuid,
    invoice_id: Uuid,
    invoice_number: &str,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let sale_rows = db::query!(
        tx,
        "SELECT COALESCE(poi.product_id, p.id) AS product_id, ii.qty
         FROM invoice_items ii
         LEFT JOIN pharmacy_order_items poi ON poi.id = ii.source_id AND ii.item_type = 'pharmacy'
         LEFT JOIN products p ON p.id = ii.source_id AND poi.id IS NULL
         WHERE ii.invoice_id = {invoice_id}
           AND ii.item_type IN ('pharmacy', 'product')
           AND COALESCE(poi.product_id, p.id) IS NOT NULL"
    )
    .select()
    .await?;

    if sale_rows.is_empty() {
        return Ok(());
    }

    for row in sale_rows {
        let Some(prod_id) = row.try_get::<Option<Uuid>>("product_id").ok().flatten() else {
            continue;
        };
        let qty: i32 = row.try_get("qty").unwrap_or(0);
        if qty <= 0 {
            continue;
        }

        deduct_single_product_stock(
            tx,
            branch_id,
            prod_id,
            qty,
            invoice_number,
            "invoice",
            invoice_id,
            actor_id,
        )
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

    let rows = db::query!(
        tx,
        "SELECT ingredients_json::text AS ingredients_json
         FROM prescription_items
         WHERE prescription_id = {prescription_id}
           AND is_compounded = TRUE
           AND ingredients_json IS NOT NULL"
    )
    .select()
    .await?;

    for row in rows {
        let Some(json_str) = row.try_get::<Option<String>>("ingredients_json").ok().flatten() else {
            continue;
        };
        let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&json_str) else {
            continue;
        };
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
            let qty = (qty_val.ceil() as i32).max(1);

            deduct_single_product_stock(
                tx,
                branch_id,
                prod_id,
                qty,
                bill_number,
                "pharmacy_handover",
                order_id,
                actor_id,
            )
            .await?;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn deduct_single_product_stock(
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
    let stock_rows = db::query!(
        tx,
        "SELECT ps.id
         FROM product_stocks ps
         INNER JOIN warehouses w ON w.id = ps.warehouse_id
         LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
         WHERE ps.product_id = {prod_id}
           AND w.is_active = TRUE
           AND w.deleted_at IS NULL
         ORDER BY CASE WHEN w.branch_id = {branch_id} THEN 0 ELSE 1 END ASC,
                  pb.expired_date ASC NULLS LAST,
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
        let Some(mut st) = ProductStock::query().filter(ProductStock::id.eq(*ps_id)).first().await? else {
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
        if let Some(first_ps_id) = stock_ids.first()
            && let Some(mut st) = ProductStock::query()
                .filter(ProductStock::id.eq(*first_ps_id))
                .first()
                .await?
        {
            let new_on_hand = (st.on_hand_qty - remaining).max(0);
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
                qty_delta: -remaining,
                balance_after: new_on_hand,
                document_number: document_number.to_string(),
                reference_type: Some(reference_type.to_string()),
                reference_id: Some(reference_id),
                actor_id: Some(actor_id),
                created_at: now.clone(),
            })
            .await?;
        } else {
            let fallback_wh: Option<Uuid> = db::query!(
                tx,
                "SELECT id FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                 ORDER BY CASE WHEN branch_id = {branch_id} THEN 0 ELSE 1 END ASC,
                          warehouse_type ASC, name ASC
                 LIMIT 1"
            )
            .scalar()
            .await?;

            if let Some(wh_id) = fallback_wh {
                create!(ProductStock {
                    warehouse_id: wh_id,
                    product_id: prod_id,
                    product_batch_id: None,
                    on_hand_qty: 0,
                    updated_at: now.clone(),
                })
                .await?;

                create!(StockMovement {
                    warehouse_id: wh_id,
                    product_id: prod_id,
                    product_batch_id: None,
                    movement_type: "sale_out",
                    qty_delta: -remaining,
                    balance_after: 0,
                    document_number: document_number.to_string(),
                    reference_type: Some(reference_type.to_string()),
                    reference_id: Some(reference_id),
                    actor_id: Some(actor_id),
                    created_at: now.clone(),
                })
                .await?;
            }
        }
    }

    Ok(())
}

async fn find_or_create_visit_invoice(
    branch: &Branch,
    visit_id: Uuid,
    patient_id: Uuid,
    actor_id: Uuid,
) -> laravel::Result<Invoice> {
    if let Some(existing) = Invoice::query()
        .filter(
            Invoice::visit_id.eq(visit_id)
                & Invoice::branch_id.eq(branch.id)
                & Invoice::status.eq(InvoiceStatus::Issued.as_str()),
        )
        .first()
        .await?
    {
        return Ok(existing);
    }

    let invoice_number = next_document_number(
        branch.company_id,
        branch.id,
        &branch.code,
        DocumentType::Invoice,
        2026,
        12,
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
        issued_by: Some(actor_id),
        issued_at: laravel::now(),
    })
    .await?;

    Ok(inv)
}

/// Automatically creates or appends treatment items to the visit's POS invoice when a treatment order completes.
pub async fn bill_completed_treatment_order(order_id: Uuid, actor_id: Uuid) -> laravel::Result<()> {
    let Some(order) = TreatmentOrder::query()
        .filter(TreatmentOrder::id.eq(order_id))
        .first()
        .await?
    else {
        return Ok(());
    };
    let Some(branch) = Branch::query()
        .filter(Branch::id.eq(order.branch_id))
        .first()
        .await?
    else {
        return Ok(());
    };
    let items = TreatmentOrderItem::query()
        .filter(TreatmentOrderItem::treatment_order_id.eq(order.id))
        .get()
        .await?;
    if items.is_empty() {
        return Ok(());
    }

    let item_ids: Vec<Uuid> = items.iter().map(|i| i.id).collect();
    let already_billed: i64 = db::query!(
        "SELECT COUNT(*)::bigint FROM invoice_items
         WHERE item_type = 'treatment' AND source_id IN ({...item_ids})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    if already_billed > 0 {
        return Ok(());
    }

    let mut invoice = find_or_create_visit_invoice(&branch, order.visit_id, order.patient_id, actor_id).await?;
    let mut added_total = Decimal::from(0);

    for item in items {
        let treatment_name = Treatment::query()
            .filter(Treatment::id.eq(item.treatment_id))
            .first()
            .await?
            .map(|t| t.name)
            .unwrap_or_else(|| "Tindakan Medis".to_string());

        create!(InvoiceItem {
            invoice_id: invoice.id,
            item_type: "treatment",
            source_id: item.id,
            description: treatment_name,
            qty: item.qty,
            unit_price: item.unit_price_snapshot.clone(),
            line_total: item.subtotal.clone(),
        })
        .await?;

        added_total += item.subtotal;
    }

    let new_subtotal = invoice.subtotal.clone() + added_total.clone();
    let new_grand = invoice.grand_total.clone() + added_total;
    update!(invoice {
        subtotal: new_subtotal,
        grand_total: new_grand,
    })
    .await?;

    let _ = InvoiceCreated {
        branch_id: branch.id,
        invoice_id: invoice.id,
    }
    .dispatch()
    .await;

    Ok(())
}

/// Automatically creates a PharmacyOrder and appends pharmacy items to the visit's POS invoice when a doctor finalizes a prescription.
pub async fn sync_prescription_to_pharmacy_and_pos(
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
    if existing.is_some() {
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

    let bill_number = next_document_number(
        branch.company_id,
        branch.id,
        &branch.code,
        DocumentType::PharmacyBill,
        2026,
        12,
    )
    .await?;

    let mut invoice = find_or_create_visit_invoice(branch, visit_id, patient_id, doctor_id).await?;
    let mut order = create!(PharmacyOrder {
        branch_id: branch.id,
        visit_id: Some(visit_id),
        prescription_id: Some(prescription_id),
        patient_id: Some(patient_id),
        customer_name,
        customer_phone,
        bill_number,
        sale_type: "prescription",
        pharmacist_id: doctor_id,
        subtotal: Decimal::from(0),
        grand_total: Decimal::from(0),
        handover_status: HandoverStatus::WaitingPayment.as_str(),
    })
    .await?;

    let mut order_total = Decimal::from(0);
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
            let unit_dec = Decimal::from_str(&format!("{:.2}", sum_f / f64::from(qty)))
                .unwrap_or_else(|_| Decimal::from(0));
            (unit_dec, total_dec)
        } else {
            (Decimal::from(0), Decimal::from(0))
        };

        let order_item = create!(PharmacyOrderItem {
            pharmacy_order_id: order.id,
            product_id: prod_id,
            product_name_snapshot: prod_name.clone(),
            qty,
            unit_price_snapshot: unit_price.clone(),
            subtotal: line_total.clone(),
        })
        .await?;

        create!(InvoiceItem {
            invoice_id: invoice.id,
            item_type: "pharmacy",
            source_id: order_item.id,
            description: prod_name,
            qty,
            unit_price,
            line_total: line_total.clone(),
        })
        .await?;

        order_total += line_total;
    }

    update!(order {
        subtotal: order_total.clone(),
        grand_total: order_total.clone(),
    })
    .await?;

    let new_sub = invoice.subtotal.clone() + order_total.clone();
    let new_grand = invoice.grand_total.clone() + order_total;
    update!(invoice {
        subtotal: new_sub,
        grand_total: new_grand,
    })
    .await?;

    let _ = InvoiceCreated {
        branch_id: branch.id,
        invoice_id: invoice.id,
    }
    .dispatch()
    .await;

    Ok(())
}
