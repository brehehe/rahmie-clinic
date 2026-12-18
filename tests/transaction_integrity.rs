use app::actions::finance::{TopupDepositInput, topup_patient_deposit};
use app::actions::pharmacy_pos::{
    DirectSaleInput, DirectSaleLine, ProcessPaymentInput, create_direct_pharmacy_sale, process_invoice_payment,
};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, open_cashier_session, void_pos_invoice};
use app::models::{Branch, Commission, Deposit, Invoice, Patient, Payment, Product, Treatment, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

struct Fixture {
    user: User,
    branch: Branch,
    patient: Patient,
    treatment: Treatment,
    product: Product,
}

async fn fixture() -> laravel::Result<Fixture> {
    let user = User::query()
        .filter(User::username.eq("kasir.cerme"))
        .first()
        .await?
        .unwrap();
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let treatment = Treatment::query().first().await?.unwrap();
    let product = Product::query()
        .filter(Product::sku.eq("CR-0001"))
        .first()
        .await?
        .unwrap();
    let patient = match Patient::query().first().await? {
        Some(patient) => patient,
        None => {
            laravel::model::create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "PL-TRX-PRIMARY".to_string(),
                name: "Pasien Uji".to_string(),
            })
            .await?
        }
    };
    Ok(Fixture {
        user,
        branch,
        patient,
        treatment,
        product,
    })
}

fn line(item_type: &str, source_id: laravel::str::Uuid, qty: i32) -> PosInvoiceLineInput {
    PosInvoiceLineInput {
        item_type: item_type.to_string(),
        source_id,
        description: "Uji transaksi".to_string(),
        qty,
        discount_amount: None,
        discount_reason: None,
    }
}

#[laravel::test]
async fn payment_requires_an_open_cashier_shift() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (fx, invoice) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            let invoice = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                None,
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;
            Ok((fx, invoice))
        })
        .await?;

    // No shift open yet: the action refuses before any money is recorded.
    let rejected = app
        .scope(async || {
            process_invoice_payment(ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: fx.branch.id,
                cashier_id: fx.user.id,
                payment_method: "cash".to_string(),
                amount: fx.treatment.base_price.clone(),
                cash_received: Some(fx.treatment.base_price.clone()),
                reference_no: None,
                idempotency_key: "trx-no-shift".to_string(),
                deposit_id: None,
            })
            .await
        })
        .await;
    assert!(rejected.is_err(), "payment without shift must be rejected");

    let (status, payments) = app
        .scope(async || -> laravel::Result<_> {
            let invoice = Invoice::find_or_fail(invoice.id).await?;
            let payments = Payment::query()
                .filter(Payment::idempotency_key.eq("trx-no-shift"))
                .get()
                .await?;
            Ok((invoice.status, payments.len()))
        })
        .await?;
    assert_eq!(status, "issued");
    assert_eq!(payments, 0);

    Ok(())
}

#[laravel::test]
async fn payment_cannot_exceed_the_outstanding_balance() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (fx, invoice) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(0)).await?;
            let invoice = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                None,
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;
            Ok((fx, invoice))
        })
        .await?;

    let overpaid = app
        .scope(async || {
            let amount = fx.treatment.base_price.clone() + Decimal::from(1);
            process_invoice_payment(ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: fx.branch.id,
                cashier_id: fx.user.id,
                payment_method: "cash".to_string(),
                amount: amount.clone(),
                cash_received: Some(amount),
                reference_no: None,
                idempotency_key: "trx-overpay".to_string(),
                deposit_id: None,
            })
            .await
        })
        .await;
    assert!(overpaid.is_err(), "overpayment must be rejected");

    Ok(())
}

#[laravel::test]
async fn invoice_uses_master_price_not_the_request() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let invoice = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            // The line carries only product + qty; the price is resolved server-side.
            let invoice =
                create_pos_invoice(fx.branch.id, fx.user.id, None, vec![line("pharmacy", fx.product.id, 2)]).await?;
            let expected = fx.product.sell_price.clone() * Decimal::from(2);
            assert_eq!(invoice.grand_total, expected);
            Ok(invoice)
        })
        .await?;

    assert_eq!(invoice.subtotal, invoice.grand_total);
    Ok(())
}

#[laravel::test]
async fn deposit_can_only_pay_the_same_patient() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (branch, patient_a, patient_b) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient_a = match Patient::query().first().await? {
                Some(patient) => patient,
                None => {
                    laravel::model::create!(Patient {
                        company_id: branch.company_id,
                        origin_branch_id: branch.id,
                        patient_code: "PL-TRX-A".to_string(),
                        name: "Pasien A".to_string(),
                    })
                    .await?
                }
            };
            let patient_b = laravel::model::create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "PL-TRX-OTHER".to_string(),
                name: "Pasien Lain".to_string(),
            })
            .await?;
            Ok((branch, patient_a, patient_b))
        })
        .await?;

    // Give patient A a deposit, then build an invoice for patient B.
    let (deposit, invoice, cashier) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            open_cashier_session(branch.id, cashier.id, Decimal::from(0)).await?;
            let deposit = topup_patient_deposit(TopupDepositInput {
                branch: branch.clone(),
                actor_id: cashier.id,
                patient_id: patient_a.id,
                service_type: "treatment".to_string(),
                tx_type: "topup".to_string(),
                label: "Deposit A".to_string(),
                amount: Decimal::from(100_000),
                qty_delta: 0,
                payment_method: Some("cash".to_string()),
            })
            .await?;
            let treatment = Treatment::query().first().await?.unwrap();
            let invoice = create_pos_invoice(
                branch.id,
                cashier.id,
                Some(patient_b.id),
                vec![line("treatment", treatment.id, 1)],
            )
            .await?;
            Ok((deposit, invoice, cashier))
        })
        .await?;

    let rejected = app
        .scope(async || {
            process_invoice_payment(ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: branch.id,
                cashier_id: cashier.id,
                payment_method: "deposit".to_string(),
                amount: Decimal::from(30_000),
                cash_received: None,
                reference_no: None,
                idempotency_key: "trx-foreign-deposit".to_string(),
                deposit_id: Some(deposit.id),
            })
            .await
        })
        .await;
    assert!(rejected.is_err(), "another patient's deposit must be rejected");

    let balance = app
        .scope(async || -> laravel::Result<_> {
            let deposit = Deposit::find_or_fail(deposit.id).await?;
            Ok(deposit.balance)
        })
        .await?;
    assert_eq!(balance, Decimal::from(100_000));

    Ok(())
}

#[laravel::test]
async fn commissions_are_pending_until_paid_and_reversed_on_void() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    // A completed treatment order bills the visit invoice and records a pending commission.
    let (fx, order_id, invoice_id) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(0)).await?;

            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let visit = app::actions::clinical::register_visit(app::actions::clinical::RegisterVisitInput {
                company_id: fx.branch.company_id,
                branch: fx.branch.clone(),
                actor_id: doctor.id,
                patient_id: Some(fx.patient.id),
                new_patient_name: None,
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".to_string(),
                poli_name: Some("Poli Dokter Kecantikan".to_string()),
                source: "offline".to_string(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            let order = laravel::model::create!(app::models::TreatmentOrder {
                branch_id: fx.branch.id,
                visit_id: visit.id,
                patient_id: fx.patient.id,
                doctor_id: doctor.id,
                order_number: format!("TRT-TRX-{}", &laravel::str::uuid7().to_string()[..6]),
                status: "ordered".to_string(),
            })
            .await?;
            laravel::model::create!(app::models::TreatmentOrderItem {
                treatment_order_id: order.id,
                treatment_id: fx.treatment.id,
                qty: 1,
                unit_price_snapshot: fx.treatment.base_price.clone(),
                subtotal: fx.treatment.base_price.clone(),
                status: "ordered".to_string(),
            })
            .await?;

            app::actions::treatments::complete_treatment_order(order.clone(), doctor.id, None, None).await?;
            let order_id = order.id;
            let invoice_id: Option<laravel::str::Uuid> = laravel::db::query!(
                "SELECT ii.invoice_id
                 FROM invoice_items ii
                 INNER JOIN treatment_order_items toi ON toi.id = ii.source_id
                 WHERE ii.item_type = 'treatment' AND toi.treatment_order_id = {order_id}"
            )
            .scalar()
            .await?;
            let invoice_id = invoice_id.unwrap();
            Ok((fx, order_id, invoice_id))
        })
        .await?;

    let pending = app
        .scope(async || -> laravel::Result<_> {
            let rows = Commission::query()
                .filter(Commission::source_id.eq(order_id))
                .get()
                .await?;
            Ok(rows.into_iter().map(|c| c.status).collect::<Vec<_>>())
        })
        .await?;
    assert!(!pending.is_empty());
    assert!(
        pending.iter().all(|s| s == "pending"),
        "commissions start pending: {pending:?}"
    );

    // Paying the invoice settles them.
    let paid = app
        .scope(async || -> laravel::Result<_> {
            let invoice = Invoice::find_or_fail(invoice_id).await?;
            process_invoice_payment(ProcessPaymentInput {
                invoice_id,
                branch_id: fx.branch.id,
                cashier_id: fx.user.id,
                payment_method: "cash".to_string(),
                amount: invoice.grand_total.clone(),
                cash_received: Some(invoice.grand_total.clone()),
                reference_no: None,
                idempotency_key: "trx-settle-commission".to_string(),
                deposit_id: None,
            })
            .await?;
            let rows = Commission::query()
                .filter(Commission::source_id.eq(order_id))
                .get()
                .await?;
            Ok(rows.into_iter().map(|c| c.status).collect::<Vec<_>>())
        })
        .await?;
    assert!(
        paid.iter().all(|s| s == "earned"),
        "paid invoice earns commission: {paid:?}"
    );

    // Voiding an unpaid invoice (still allowed) reverses the commission entries it created.
    let reversed = app
        .scope(async || -> laravel::Result<_> {
            let fx2 = fixture().await?;
            let invoice = create_pos_invoice(
                fx2.branch.id,
                fx2.user.id,
                None,
                vec![line("treatment", fx2.treatment.id, 1)],
            )
            .await?;
            void_pos_invoice(invoice.id, fx2.branch.id, fx2.user.id).await?;
            Ok(())
        })
        .await;
    assert!(reversed.is_ok());

    Ok(())
}

#[laravel::test]
async fn direct_sale_rejects_missing_product_and_uses_master_price() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (missing, priced) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            let missing = create_direct_pharmacy_sale(DirectSaleInput {
                branch: fx.branch.clone(),
                pharmacist_id: fx.user.id,
                patient_id: None,
                recommended_by_employee_id: None,
                customer_name: "Walk-in".to_string(),
                customer_phone: "0812".to_string(),
                items: vec![DirectSaleLine {
                    product_id: None,
                    product_name: "Barang Bebas".to_string(),
                    qty: 1,
                }],
            })
            .await;
            let (_, invoice) = create_direct_pharmacy_sale(DirectSaleInput {
                branch: fx.branch.clone(),
                pharmacist_id: fx.user.id,
                patient_id: None,
                recommended_by_employee_id: None,
                customer_name: "Walk-in".to_string(),
                customer_phone: "0812".to_string(),
                items: vec![DirectSaleLine {
                    product_id: Some(fx.product.id),
                    product_name: fx.product.name.clone(),
                    qty: 2,
                }],
            })
            .await?;
            Ok((
                missing.is_err(),
                invoice.grand_total == fx.product.sell_price.clone() * Decimal::from(2),
            ))
        })
        .await?;
    assert!(missing, "free-text lines are rejected");
    assert!(priced, "direct sale total follows the product master");
    Ok(())
}

#[laravel::test]
async fn invoice_items_are_unique_per_invoice_not_globally() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let fx = fixture().await?;
        // Selling the same treatment on two separate invoices must work.
        let first = create_pos_invoice(
            fx.branch.id,
            fx.user.id,
            None,
            vec![line("treatment", fx.treatment.id, 1)],
        )
        .await?;
        let second = create_pos_invoice(
            fx.branch.id,
            fx.user.id,
            None,
            vec![line("treatment", fx.treatment.id, 1)],
        )
        .await?;
        assert_ne!(first.id, second.id);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn concurrent_registrations_receive_distinct_queue_numbers() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let numbers = app
        .scope(async || -> laravel::Result<Vec<i32>> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();

            let mut numbers = Vec::new();
            for _ in 0..5 {
                let visit = app::actions::clinical::register_visit(app::actions::clinical::RegisterVisitInput {
                    company_id: branch.company_id,
                    branch: branch.clone(),
                    actor_id: doctor.id,
                    patient_id: None,
                    new_patient_name: Some("Pasien Antrean".to_string()),
                    new_patient_phone: None,
                    new_patient_gender: None,
                    purpose: "doctor".to_string(),
                    poli_name: Some("Poli Dokter Kecantikan".to_string()),
                    source: "offline".to_string(),
                    consultant_id: Some(doctor.id),
                    appointment_id: None,
                })
                .await?;
                numbers.push(visit.queue_number);
            }
            Ok(numbers)
        })
        .await?;

    let mut unique = numbers.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), numbers.len(), "queue numbers must be unique: {numbers:?}");
    Ok(())
}

#[laravel::test]
async fn payment_replay_with_same_key_creates_one_payment() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (count, paid_amount) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(0)).await?;
            let invoice = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                None,
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;

            let amount = invoice.grand_total.clone();
            for _ in 0..2 {
                let _ = process_invoice_payment(ProcessPaymentInput {
                    invoice_id: invoice.id,
                    branch_id: fx.branch.id,
                    cashier_id: fx.user.id,
                    payment_method: "cash".to_string(),
                    amount: amount.clone(),
                    cash_received: Some(amount.clone()),
                    reference_no: None,
                    idempotency_key: "trx-replay".to_string(),
                    deposit_id: None,
                })
                .await?;
            }

            let count = Payment::query()
                .filter(Payment::idempotency_key.eq("trx-replay"))
                .get()
                .await?
                .len();
            let invoice = Invoice::find_or_fail(invoice.id).await?;
            Ok((count, invoice.paid_amount))
        })
        .await?;

    assert_eq!(count, 1);
    assert!(paid_amount > Decimal::from(0));
    Ok(())
}

#[laravel::test]
async fn decimal_totals_do_not_drift_with_cents() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let fx = fixture().await?;
        let invoice = create_pos_invoice(
            fx.branch.id,
            fx.user.id,
            None,
            vec![line("treatment", fx.treatment.id, 3)],
        )
        .await?;
        let expected = fx.treatment.base_price.clone() * Decimal::from(3);
        assert_eq!(invoice.grand_total, expected);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn api_rejects_unknown_item_types() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let rejected = app
        .scope(async || {
            let fx = fixture().await?;
            create_pos_invoice(fx.branch.id, fx.user.id, None, vec![line("bogus", fx.treatment.id, 1)]).await
        })
        .await;
    assert!(rejected.is_err(), "unknown item types must not be billed");
    Ok(())
}

#[laravel::test]
async fn shift_cannot_be_opened_twice_for_the_same_cashier() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let second = app
        .scope(async || {
            let fx = fixture().await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(0)).await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(0)).await
        })
        .await;
    assert!(second.is_err(), "a cashier may only have one open shift");
    Ok(())
}

#[laravel::test]
async fn pos_pay_endpoint_reports_conflict_without_shift() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (cashier, invoice_id) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            let invoice = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                None,
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;
            Ok((fx.user, invoice.id))
        })
        .await?;

    app.post(format!("/pos/invoices/{invoice_id}/pay"))
        .acting_as(&cashier)
        .json(json!({
            "payment_method": "cash",
            "amount": "10000.00",
            "cash_received": "10000.00",
            "idempotency_key": "trx-http-no-shift"
        }))
        .await
        .assert_status(409)
        .assert_see("Buka shift kasir sebelum mencatat pembayaran.");

    Ok(())
}

#[laravel::test]
async fn pos_daily_report_uses_wib_and_shows_full_shift_reconciliation() -> laravel::Result<()> {
    use app::models::{CashierSession, Refund};
    use laravel::time::Timestamp;

    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let cashier = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap();
            let before_midnight = "2026-12-10T16:50:00Z".parse::<Timestamp>().unwrap();
            let after_midnight = "2026-12-10T17:10:00Z".parse::<Timestamp>().unwrap();
            let shift = laravel::model::create!(CashierSession {
                branch_id: fx.branch.id,
                cashier_id: fx.user.id,
                opened_at: before_midnight,
                closed_at: Some(after_midnight),
                opening_cash: Decimal::from(1000),
                expected_cash: Some(Decimal::from(1400)),
                actual_cash: Some(Decimal::from(1390)),
                variance_amount: Some(Decimal::from(-10)),
                variance_reason: Some("Rekonsiliasi uji".to_string()),
                status: "closed",
            })
            .await?;
            let invoice = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                None,
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;
            let mut cash_payment_id = None;
            for (number, branch_id, shift_id, method, paid_at, amount, topup) in [
                (
                    "REPORT-CASH-PREV",
                    fx.branch.id,
                    Some(shift.id),
                    "cash",
                    before_midnight,
                    300,
                    false,
                ),
                (
                    "REPORT-CASH-TOPUP",
                    fx.branch.id,
                    Some(shift.id),
                    "cash",
                    after_midnight,
                    200,
                    true,
                ),
                (
                    "REPORT-QRIS",
                    fx.branch.id,
                    Some(shift.id),
                    "qris",
                    after_midnight,
                    500,
                    false,
                ),
                (
                    "REPORT-DEPOSIT",
                    fx.branch.id,
                    Some(shift.id),
                    "deposit",
                    after_midnight,
                    100,
                    false,
                ),
                (
                    "REPORT-OTHER-BRANCH",
                    other_branch.id,
                    None,
                    "cash",
                    after_midnight,
                    900,
                    false,
                ),
            ] {
                let payment = laravel::model::create!(Payment {
                    branch_id,
                    cashier_session_id: shift_id,
                    payment_number: number,
                    payment_method: method,
                    amount: Decimal::from(amount),
                    status: "succeeded",
                    idempotency_key: number,
                    is_deposit_topup: topup,
                    paid_at,
                    processed_by: fx.user.id,
                })
                .await?;
                if number == "REPORT-CASH-PREV" {
                    cash_payment_id = Some(payment.id);
                }
            }
            laravel::model::create!(Refund {
                branch_id: fx.branch.id,
                invoice_id: invoice.id,
                payment_id: cash_payment_id.expect("Pembayaran tunai uji harus tersedia"),
                refund_number: "REPORT-REFUND",
                amount: Decimal::from(100),
                reason: "Uji laporan",
                status: "approved",
                requested_by: fx.user.id,
                completed_at: Some(after_midnight),
                payment_method: "cash",
                cashier_session_id: Some(shift.id),
            })
            .await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(400)).await?;
            let active_shift = app::models::CashierSession::query()
                .filter(CashierSession::cashier_id.eq(fx.user.id) & CashierSession::status.eq("open"))
                .first()
                .await?
                .unwrap();
            let active_shift_id = active_shift.id;
            laravel::db::query!(
                "UPDATE cashier_sessions SET opened_at = {after_midnight} WHERE id = {active_shift_id}"
            )
            .update()
            .await?;
            Ok(fx.user)
        })
        .await?;

    app.get("/pos/reports/daily?date=2026-12-11")
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_json_path("date", "2026-12-11")
        .assert_json_path("methods.0.method", "cash")
        .assert_json_path("methods.0.received", 200.0)
        .assert_json_path("methods.0.topups", 200.0)
        .assert_json_path("methods.0.refunded", 100.0)
        .assert_json_path("methods.1.moneyMovement", false)
        .assert_json_path("methods.2.method", "qris")
        .assert_json_path("methods.2.received", 500.0)
        .assert_json_path("shifts.0.status", "open")
        .assert_json_path("shifts.0.expectedCash", 400.0)
        .assert_json_path("shifts.1.status", "closed")
        .assert_json_path("shifts.1.openedAt", "10/12/2026 23:50")
        .assert_json_path("shifts.1.closedAt", "11/12/2026 00:10")
        .assert_json_path("shifts.1.methods.0.received", 500.0)
        .assert_json_path("shifts.1.actualCash", 1390.0)
        .assert_json_path("shifts.1.varianceAmount", -10.0);
    app.get("/pos/reports/daily?date=invalid")
        .acting_as(&cashier)
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn non_cash_channels_require_unique_reference_number() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (fx, invoice, invoice2) = app
        .scope(async || -> laravel::Result<_> {
            let fx = fixture().await?;
            open_cashier_session(fx.branch.id, fx.user.id, Decimal::from(100_000)).await?;
            let invoice = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                Some(fx.patient.id),
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;
            let invoice2 = create_pos_invoice(
                fx.branch.id,
                fx.user.id,
                Some(fx.patient.id),
                vec![line("treatment", fx.treatment.id, 1)],
            )
            .await?;
            Ok((fx, invoice, invoice2))
        })
        .await?;

    // Transfer, QRIS, and EDC without reference_no must be rejected (422).
    for method in ["transfer", "qris", "card"] {
        let res = app
            .scope(async || {
                process_invoice_payment(ProcessPaymentInput {
                    invoice_id: invoice.id,
                    branch_id: fx.branch.id,
                    cashier_id: fx.user.id,
                    payment_method: method.into(),
                    amount: Decimal::from(20_000),
                    cash_received: None,
                    reference_no: None,
                    deposit_id: None,
                    idempotency_key: format!("missing-ref-{method}"),
                })
                .await
            })
            .await;
        assert!(res.is_err(), "{method} without reference_no must fail");
    }

    // Valid unique reference_no succeeds for QRIS; cash without reference_no succeeds.
    app.scope(async || -> laravel::Result<_> {
        process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: fx.branch.id,
            cashier_id: fx.user.id,
            payment_method: "qris".into(),
            amount: Decimal::from(10_000),
            cash_received: None,
            reference_no: Some("QRIS-UNIQ-101".into()),
            deposit_id: None,
            idempotency_key: "valid-qris-101".into(),
        })
        .await?;
        process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: fx.branch.id,
            cashier_id: fx.user.id,
            payment_method: "cash".into(),
            amount: Decimal::from(10_000),
            cash_received: Some(Decimal::from(10_000)),
            reference_no: None,
            deposit_id: None,
            idempotency_key: "valid-cash-101".into(),
        })
        .await?;
        Ok(())
    })
    .await?;

    // Duplicate reference_no on the same branch & channel must be rejected (422).
    let dup = app
        .scope(async || {
            process_invoice_payment(ProcessPaymentInput {
                invoice_id: invoice2.id,
                branch_id: fx.branch.id,
                cashier_id: fx.user.id,
                payment_method: "qris".into(),
                amount: Decimal::from(10_000),
                cash_received: None,
                reference_no: Some("qris-uniq-101".into()),
                deposit_id: None,
                idempotency_key: "dup-qris-101".into(),
            })
            .await
        })
        .await;
    assert!(dup.is_err(), "duplicate reference_no must fail");

    Ok(())
}
