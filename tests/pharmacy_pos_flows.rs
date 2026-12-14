use app::actions::clinical::{RegisterVisitInput, register_visit};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, open_cashier_session};
use app::models::{Branch, HandoverStatus, Invoice, InvoiceStatus, Payment, Treatment, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

#[test]
fn pharmacy_handover_requires_paid_invoice_and_ready_status() {
    assert!(!HandoverStatus::can_handover("issued", "waiting_payment"));
    assert!(!HandoverStatus::can_handover("partially_paid", "ready_for_pickup"));
    assert!(!HandoverStatus::can_handover("paid", "waiting_payment"));
    assert!(!HandoverStatus::can_handover("paid", "handed_over"));
    assert!(HandoverStatus::can_handover("paid", "ready_for_pickup"));
}

#[test]
fn invoice_status_only_accepts_payment_when_issued_or_partial() {
    assert!(InvoiceStatus::Issued.can_accept_payment());
    assert!(InvoiceStatus::PartiallyPaid.can_accept_payment());
    assert!(!InvoiceStatus::Paid.can_accept_payment());
    assert!(!InvoiceStatus::Voided.can_accept_payment());
    assert!(!InvoiceStatus::Refunded.can_accept_payment());
}

#[laravel::test]
async fn guests_cannot_access_pharmacy_pos_or_deposit_routes() {
    let app = app::create();

    app.get("/pharmacy/orders").await.assert_redirect();
    app.get("/pos").await.assert_redirect();
    app.get("/finance/deposits").await.assert_redirect();
}

#[laravel::test]
async fn successive_payments_have_unique_numbers_and_keep_idempotency() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (cashier, branch_id) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            Ok((cashier, branch.id))
        })
        .await?;

    // The invoice total now comes from the master treatment price, not the request.
    let (treatment_id, treatment_price) = app
        .scope(async || -> laravel::Result<_> {
            let treatment = Treatment::query().first().await?.unwrap();
            Ok((treatment.id, treatment.base_price))
        })
        .await?;

    // Collection requires an open shift.
    app.scope(async || -> laravel::Result<()> {
        open_cashier_session(branch_id, cashier.id, Decimal::from(0)).await?;
        Ok(())
    })
    .await?;

    let mut payment_numbers = Vec::new();
    for index in 1..=2 {
        let invoice = app
            .scope(async || {
                create_pos_invoice(
                    branch_id,
                    cashier.id,
                    None,
                    vec![PosInvoiceLineInput {
                        item_type: "treatment".to_string(),
                        source_id: treatment_id,
                        description: "Payment regression".to_string(),
                        qty: 1,
                        discount_amount: None,
                        discount_reason: None,
                    }],
                )
                .await
            })
            .await?;
        let key = format!("payment-number-regression-{index}");
        let payload = json!({
            "payment_method": "cash",
            "amount": treatment_price.to_string(),
            "cash_received": treatment_price.to_string(),
            "idempotency_key": key,
        });
        let url = format!("/pos/invoices/{}/pay", invoice.id);

        for _ in 0..2 {
            app.post(&url)
                .acting_as(&cashier)
                .json(payload.clone())
                .await
                .assert_redirect();
        }

        let payment_number = app
            .scope(async || -> laravel::Result<_> {
                let invoice = Invoice::find_or_fail(invoice.id).await?;
                assert_eq!(invoice.paid_amount, treatment_price);
                assert_eq!(invoice.status, InvoiceStatus::Paid.as_str());
                let payments = Payment::query().filter(Payment::idempotency_key.eq(&key)).get().await?;
                assert_eq!(payments.len(), 1);
                Ok(payments.into_iter().next().unwrap().payment_number)
            })
            .await?;
        payment_numbers.push(payment_number);
    }

    assert_ne!(payment_numbers[0], payment_numbers[1]);
    Ok(())
}

#[laravel::test]
async fn pos_report_filters_jakarta_dates_and_branch_before_paginating() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let cashier = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap();
            let company_id = branch.company_id;
            let branch_id = branch.id;
            let other_id = other_branch.id;
            let visit = register_visit(RegisterVisitInput {
                company_id,
                branch,
                actor_id: cashier.id,
                patient_id: None,
                new_patient_name: Some("Pasien Filter Billing".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: Some("Poli Uji Billing".into()),
                source: "offline".into(),
                consultant_id: None,
                appointment_id: None,
            })
            .await?;
            laravel::db::query!(
                "INSERT INTO invoices (id, company_id, branch_id, invoice_number, status,
                                       issued_at, created_at, grand_total, discount_total)
                 SELECT gen_random_uuid(), {company_id}, branch_id, number, status,
                        issued_at::timestamp, '2040-01-03'::timestamp, 100.25, discount
                 FROM (VALUES
                    ({branch_id}, 'POS-DATE-BEFORE', 'issued', '2039-12-31 16:59:59.999999', 10),
                    ({branch_id}, 'POS-DATE-FIRST', 'issued', '2039-12-31 17:00:00', 10),
                    ({branch_id}, 'POS-DATE-LAST', 'voided', '2040-01-01 16:59:59.999999', 0),
                    ({branch_id}, 'POS-DATE-AFTER', 'issued', '2040-01-01 17:00:00', 10),
                    ({other_id}, 'POS-DATE-OTHER', 'voided', '2040-01-01 10:00:00', 10)
                 ) AS fixture(branch_id, number, status, issued_at, discount)"
            )
            .update()
            .await?;
            let visit_id = visit.id;
            let patient_id = visit.patient_id;
            laravel::db::query!(
                "UPDATE invoices SET visit_id = {visit_id}, patient_id = {patient_id}
                 WHERE branch_id = {branch_id} AND invoice_number LIKE 'POS-DATE-%'
                   AND invoice_number <> 'POS-DATE-LAST'"
            )
            .update()
            .await?;
            Ok(cashier)
        })
        .await?;

    let url = "/pos/reports/data?start=2040-01-01&end=2040-01-01&per_page=1";
    for (suffix, number, has_more) in [
        ("", "POS-DATE-LAST", true),
        ("&page=2", "POS-DATE-FIRST", false),
        ("&dir=asc", "POS-DATE-FIRST", true),
        ("&report=report-discount", "POS-DATE-FIRST", false),
        ("&report=report-cancel", "POS-DATE-LAST", false),
    ] {
        app.get(format!("{url}{suffix}"))
            .acting_as(&cashier)
            .await
            .assert_ok()
            .assert_json_count_at("rows", 1)
            .assert_json_path("rows.0.invoiceNumber", number)
            .assert_json_path("rows.0.grandTotal", 100.25)
            .assert_json_path("hasMore", has_more);
    }

    app.get("/pos?search=DATE-FIRST")
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("invoices", 1)
        .equals("invoices.0.invoiceNumber", "POS-DATE-FIRST");

    let billing_url = "/pos?start_date=2040-01-01&end_date=2040-01-01";
    let visit_url = format!("{billing_url}&search=pasien+filter&status=issued&poli=Poli+Uji+Billing&source=visit");
    app.get(&visit_url)
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("invoices", 1)
        .equals("invoices.0.invoiceNumber", "POS-DATE-FIRST")
        .equals("invoices.0.poliName", "Poli Uji Billing")
        .equals("filters.start_date", "2040-01-01");

    app.get(format!("{visit_url}&page=2"))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("invoices", 0)
        .equals("pagination.page", 2);

    app.get(format!("{billing_url}&source=no_visit"))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("invoices", 1)
        .equals("invoices.0.invoiceNumber", "POS-DATE-LAST");

    app.get("/pos/reports/data?start=2040-02-30")
        .acting_as(&cashier)
        .await
        .assert_status(422);

    Ok(())
}
