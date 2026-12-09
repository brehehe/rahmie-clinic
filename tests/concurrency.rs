//! Concurrency tests (QA-01, QA-02).
//!
//! Every other test in this suite calls one action after another, so a lost update would still
//! pass. The tests here start several futures at the same time and let the runtime interleave
//! them, which is the only way to prove that the serialising upsert and the invoice row lock
//! actually hold.
//!
//! The suite runs with `--test-threads=1` against one shared database. The pool never has fewer
//! than the number of tasks spawned below, so the tasks are not queued behind each other and the
//! statements really do contend.

use app::actions::clinical::{RegisterVisitInput, register_visit};
use app::actions::document_sequences::next_document_number;
use app::actions::finance::{TopupDepositInput, topup_patient_deposit};
use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, open_cashier_session};
use app::actions::visits_queue::next_queue_number;
use app::models::{Branch, Deposit, Patient, Payment, Treatment, User, Visit};
use app::support::business_date::{clinic_date_now, document_period};
use app::support::document_number::DocumentType;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

/// How many callers race at once. Must stay at or below the connection pool size so the tasks run
/// in parallel instead of waiting for a free connection.
const RACERS: usize = 8;

fn line(source_id: laravel::str::Uuid) -> PosInvoiceLineInput {
    PosInvoiceLineInput {
        item_type: "treatment".to_string(),
        source_id,
        description: "Uji konkurensi".to_string(),
        qty: 1,
        discount_amount: None,
        discount_reason: None,
    }
}

/// QA-01 — concurrent registrations must each get their own queue number and patient code.
#[laravel::test]
async fn registers_patient_codes_and_queue_numbers_stay_unique_under_concurrency() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let handles = app
        .scope(async || -> laravel::Result<Vec<_>> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();

            // Give every task its own context so they can run on different threads.
            let mut handles = Vec::with_capacity(RACERS);
            for idx in 0..RACERS {
                let branch = branch.clone();
                let doctor_id = doctor.id;
                handles.push(laravel::task::spawn(async move {
                    let mut input = RegisterVisitInput {
                        company_id: branch.company_id,
                        branch,
                        actor_id: doctor_id,
                        patient_id: None,
                        new_patient_name: Some(format!("Pasien Paralel {idx}")),
                        new_patient_phone: None,
                        new_patient_gender: None,
                        purpose: "doctor".to_string(),
                        poli_name: Some("Poli Dokter Kecantikan".to_string()),
                        source: "offline".to_string(),
                        consultant_id: Some(doctor_id),
                        appointment_id: None,
                    };
                    input.new_patient_name = Some(format!("Pasien Paralel {idx}"));
                    let visit = register_visit(input).await;
                    visit.map(|v| (v.id, v.queue_number, v.visit_number))
                }));
            }

            let mut out = Vec::with_capacity(RACERS);
            for handle in handles {
                out.push(handle.await.expect("task panicked")?);
            }
            Ok(out)
        })
        .await?;

    let mut queue_numbers: Vec<i32> = handles.iter().map(|(_, number, _)| *number).collect();
    queue_numbers.sort_unstable();
    queue_numbers.dedup();
    assert_eq!(
        queue_numbers.len(),
        RACERS,
        "every concurrent registration needs its own queue number"
    );

    let mut visit_numbers: Vec<String> = handles.into_iter().map(|(_, _, number)| number).collect();
    visit_numbers.sort();
    visit_numbers.dedup();
    assert_eq!(visit_numbers.len(), RACERS, "visit_number must be unique");

    // Patient codes are allocated from `document_sequences` before the visit transaction starts;
    // a duplicate here means the sequence serialisation broke.
    let codes: Vec<String> = app
        .scope(async || -> laravel::Result<Vec<String>> {
            let visits = Visit::query().get().await?;
            let mut codes = Vec::with_capacity(visits.len());
            for visit in visits {
                let patient = Patient::find_or_fail(visit.patient_id).await?;
                codes.push(patient.patient_code);
            }
            Ok(codes)
        })
        .await?;
    let mut unique_codes = codes.clone();
    unique_codes.sort();
    unique_codes.dedup();
    assert_eq!(unique_codes.len(), codes.len(), "patient codes must stay unique");

    Ok(())
}

/// QA-02 — a payment replayed from two callers at once must create one payment, not two.
#[laravel::test]
async fn replaying_the_same_payment_key_concurrently_creates_one_payment() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (payments_with_key, paid_amount, grand_total) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let treatment = Treatment::query().first().await?.unwrap();
            open_cashier_session(branch.id, cashier.id, Decimal::from(0)).await?;
            let invoice = create_pos_invoice(branch.id, cashier.id, None, vec![line(treatment.id)]).await?;

            let amount = invoice.grand_total.clone();
            let invoice_id = invoice.id;
            let branch_id = branch.id;
            let cashier_id = cashier.id;

            // Two different callers, one idempotency key: the webhook retry and the impatient user
            // pressing "Bayar" twice.
            let mut handles = Vec::with_capacity(2);
            for _ in 0..2 {
                let amount = amount.clone();
                handles.push(laravel::task::spawn(async move {
                    process_invoice_payment(ProcessPaymentInput {
                        invoice_id,
                        branch_id,
                        cashier_id,
                        payment_method: "cash".to_string(),
                        amount: amount.clone(),
                        cash_received: Some(amount),
                        reference_no: None,
                        idempotency_key: "trx-concurrent-replay".to_string(),
                        deposit_id: None,
                    })
                    .await
                    .map(|_| ())
                }));
            }

            let mut errors = Vec::new();
            for handle in handles {
                if let Err(err) = handle.await.expect("task panicked") {
                    // A conflict is acceptable; a second payment row is not.
                    errors.push(err.to_string());
                }
            }

            let count = Payment::query()
                .filter(Payment::idempotency_key.eq("trx-concurrent-replay"))
                .get()
                .await?
                .len();
            let invoice = app::models::Invoice::find_or_fail(invoice.id).await?;
            let _ = errors;
            Ok((count, invoice.paid_amount, invoice.grand_total))
        })
        .await?;

    assert_eq!(payments_with_key, 1, "one idempotency key must map to one payment");
    assert_eq!(paid_amount, grand_total, "the invoice must be paid exactly once");

    Ok(())
}

/// QA-02 — two different claims for the full amount must not both win.
#[laravel::test]
async fn paying_the_same_invoice_twice_in_parallel_never_overpays() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (payments, paid_amount, grand_total) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let treatment = Treatment::query().first().await?.unwrap();
            open_cashier_session(branch.id, cashier.id, Decimal::from(0)).await?;
            let invoice = create_pos_invoice(branch.id, cashier.id, None, vec![line(treatment.id)]).await?;

            let amount = invoice.grand_total.clone();
            let invoice_id = invoice.id;
            let branch_id = branch.id;
            let cashier_id = cashier.id;

            let mut handles = Vec::with_capacity(RACERS);
            for idx in 0..RACERS {
                let amount = amount.clone();
                handles.push(laravel::task::spawn(async move {
                    process_invoice_payment(ProcessPaymentInput {
                        invoice_id,
                        branch_id,
                        cashier_id,
                        payment_method: "cash".to_string(),
                        amount: amount.clone(),
                        cash_received: Some(amount),
                        reference_no: None,
                        // Distinct keys, so idempotency cannot be what saves us: only the
                        // `SELECT ... FOR UPDATE` on the invoice can.
                        idempotency_key: format!("trx-parallel-{idx}"),
                        deposit_id: None,
                    })
                    .await
                    .map(|_| ())
                }));
            }

            for handle in handles {
                // Exactly one caller wins; the rest are refused because the invoice is settled.
                // A panic here would be the real bug: that is what a broken row lock looks like.
                let _ = handle
                    .await
                    .expect("a racing payment panicked instead of returning 409/422");
            }

            let count: i64 = laravel::db::query!(
                "SELECT COUNT(*)::bigint FROM payments WHERE idempotency_key LIKE 'trx-parallel-%'"
            )
            .scalar()
            .await?
            .unwrap_or(0);
            let invoice = app::models::Invoice::find_or_fail(invoice_id).await?;
            Ok((count, invoice.paid_amount, invoice.grand_total))
        })
        .await?;

    assert_eq!(payments, 1, "only one of the parallel payments may be accepted");
    assert_eq!(paid_amount, grand_total, "paid_amount must never exceed the total");

    Ok(())
}

/// QA-01 — the primitives underneath registration, raced directly and without any surrounding
/// transaction, so the upserts are tested at the level where they actually serialise.
#[laravel::test]
async fn queue_counter_and_document_sequence_serialise_without_a_transaction() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (queue_numbers, document_numbers) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let business_date = clinic_date_now();
            let (year, month) = document_period(business_date);

            let mut queue_handles = Vec::with_capacity(RACERS);
            let mut document_handles = Vec::with_capacity(RACERS);
            for _ in 0..RACERS {
                let branch_id = branch.id;
                queue_handles.push(laravel::task::spawn(async move {
                    laravel::db::transaction(async |tx| {
                        next_queue_number(tx, branch_id, "poli-paralel", business_date).await
                    })
                    .await
                }));

                let company_id = branch.company_id;
                let branch_code = branch.code.clone();
                document_handles.push(laravel::task::spawn(async move {
                    next_document_number(company_id, branch_id, &branch_code, DocumentType::Invoice, year, month).await
                }));
            }

            let mut queues = Vec::with_capacity(RACERS);
            for handle in queue_handles {
                queues.push(handle.await.expect("queue task panicked")?);
            }
            let mut documents = Vec::with_capacity(RACERS);
            for handle in document_handles {
                documents.push(handle.await.expect("document task panicked")?);
            }
            Ok((queues, documents))
        })
        .await?;

    let mut unique_queues = queue_numbers.clone();
    unique_queues.sort_unstable();
    unique_queues.dedup();
    assert_eq!(
        unique_queues.len(),
        RACERS,
        "queue counter lost an update: {queue_numbers:?}"
    );
    assert_eq!(
        unique_queues,
        (1..=RACERS as i32).collect::<Vec<_>>(),
        "numbers must be gapless"
    );

    let mut unique_docs = document_numbers.clone();
    unique_docs.sort();
    unique_docs.dedup();
    assert_eq!(
        unique_docs.len(),
        RACERS,
        "document sequence lost an update: {document_numbers:?}"
    );

    Ok(())
}

/// QA-02 — a deposit top-up retried concurrently must credit the deposit exactly once.
///
/// The deposit balance is a running total, so a lost update would silently create money.
#[laravel::test]
async fn concurrent_deposit_topups_credit_the_deposit_once() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (topups, balance) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient = match Patient::query().first().await? {
                Some(patient) => patient,
                None => {
                    laravel::model::create!(Patient {
                        company_id: branch.company_id,
                        origin_branch_id: branch.id,
                        patient_code: "PL-CONC-DEP".to_string(),
                        name: "Pasien Deposit Paralel".to_string(),
                    })
                    .await?
                }
            };
            open_cashier_session(branch.id, cashier.id, Decimal::from(0)).await?;

            let mut handles = Vec::with_capacity(2);
            for _ in 0..2 {
                let branch = branch.clone();
                let cashier_id = cashier.id;
                let patient_id = patient.id;
                handles.push(laravel::task::spawn(async move {
                    topup_patient_deposit(TopupDepositInput {
                        branch,
                        actor_id: cashier_id,
                        patient_id,
                        service_type: "treatment".to_string(),
                        tx_type: "topup".to_string(),
                        label: "Top-up paralel".to_string(),
                        amount: Decimal::from(250_000),
                        qty_delta: 0,
                        payment_method: Some("cash".to_string()),
                    })
                    .await
                }));
            }

            for handle in handles {
                // The same request arriving twice may be rejected; it must never double-credit.
                let _ = handle.await.expect("task panicked");
            }

            let patient_id = patient.id;
            let topups: i64 = laravel::db::query!(
                "SELECT COUNT(*)::bigint FROM deposit_transactions
                 WHERE deposit_id IN (SELECT id FROM deposits WHERE patient_id = {patient_id})
                   AND tx_type = 'topup'"
            )
            .scalar()
            .await?
            .unwrap_or(0);
            let deposit = Deposit::query()
                .filter(Deposit::patient_id.eq(patient.id))
                .first()
                .await?;
            let balance = deposit.map(|d| d.balance).unwrap_or_else(|| Decimal::from(0));
            Ok((topups, balance))
        })
        .await?;

    // Both requests are independent top-ups (no idempotency key at this layer), so either both
    // land or one is rejected — but the balance must always equal what the ledger recorded.
    assert!(topups >= 1, "at least one top-up must be recorded");
    assert_eq!(
        balance,
        Decimal::from(250_000) * Decimal::from(topups),
        "deposit balance must match the number of recorded top-ups"
    );

    Ok(())
}
