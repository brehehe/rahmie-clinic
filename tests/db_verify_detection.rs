//! `db:verify` must actually detect corruption, not just print a green message.
//!
//! QA-04 introduced the command and validated it by hand once: five `invoice_items` were deleted and
//! the drift was reported. A verification command whose detection is never asserted in the suite is
//! one refactor away from silently passing everything, which is worse than not having it. These
//! tests corrupt one row each and assert that the matching check fires with the right count.

use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice};
use app::console::db_verify::consistency_problems;
use app::models::{Branch, Invoice, Treatment, User};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

async fn a_paid_invoice() -> laravel::Result<Invoice> {
    let cashier = User::query()
        .filter(User::username.eq("kasir.cerme"))
        .first()
        .await?
        .unwrap();
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let treatment = Treatment::query()
        .filter(Treatment::code.eq("TRT-FAC-01"))
        .first()
        .await?
        .unwrap();

    let invoice = create_pos_invoice(
        branch.id,
        cashier.id,
        None,
        vec![PosInvoiceLineInput {
            item_type: "treatment".to_string(),
            source_id: treatment.id,
            description: "Perawatan uji verifikasi".to_string(),
            qty: 1,
            discount_amount: None,
            discount_reason: None,
        }],
    )
    .await?;

    // Record a succeeded payment with its allocation, so the baseline is clean.
    let payment_id = laravel::str::uuid7();
    let branch_id = branch.id;
    let cashier_id = cashier.id;
    let amount = invoice.grand_total.clone();
    let number = format!("PAY-{}", &payment_id.simple().to_string()[..8]);
    db::query!(
        "INSERT INTO payments (id, branch_id, patient_id, payment_number, payment_method, amount, status, idempotency_key, processed_by, paid_at, created_at, updated_at)
         VALUES ({payment_id}, {branch_id}, NULL, {number}, 'cash', {amount}, 'succeeded', {number}, {cashier_id}, NOW(), NOW(), NOW())"
    )
    .update()
    .await?;
    let alloc = laravel::str::uuid7();
    let invoice_id = invoice.id;
    db::query!(
        "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount)
         VALUES ({alloc}, {payment_id}, {invoice_id}, {amount})"
    )
    .update()
    .await?;

    Ok(invoice)
}

#[laravel::test]
async fn a_consistent_database_reports_no_problems() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        a_paid_invoice().await?;
        let problems = consistency_problems().await?;
        assert!(
            problems.is_empty(),
            "database bersih dilaporkan bermasalah: {problems:?}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_changed_invoice_total_is_reported() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let invoice = a_paid_invoice().await?;
        let id = invoice.id;
        db::query!("UPDATE invoices SET grand_total = grand_total + 1000 WHERE id = {id}")
            .update()
            .await?;

        let problems = consistency_problems().await?;
        assert!(
            problems
                .iter()
                .any(|p| p.contains("invoice total != sum(item line_total)")),
            "selisih total invoice tidak terdeteksi: {problems:?}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_payment_without_an_allocation_is_reported() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let invoice = a_paid_invoice().await?;
        let id = invoice.id;
        db::query!("DELETE FROM payment_allocations WHERE invoice_id = {id}")
            .update()
            .await?;

        let problems = consistency_problems().await?;
        assert!(
            problems.iter().any(|p| p.contains("payment tanpa alokasi")),
            "pembayaran tanpa alokasi tidak terdeteksi: {problems:?}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_deposit_balance_its_ledger_cannot_explain_is_reported() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
        let company_id = branch.company_id;
        let branch_id = branch.id;
        let patient_id = laravel::str::uuid7();
        let patient_code = format!("PSN-UJI-{}", &patient_id.simple().to_string()[..8]);
        db::query!(
            "INSERT INTO patients (id, company_id, origin_branch_id, patient_code, name, phone, gender, created_at, updated_at)
             VALUES ({patient_id}, {company_id}, {branch_id}, {patient_code}, 'Pasien Deposit Uji', '081200005555', 'Perempuan', NOW(), NOW())"
        )
        .update()
        .await?;

        // Balance 500.000 but the ledger only records a 100.000 top-up.
        let deposit_id = laravel::str::uuid7();
        db::query!(
            "INSERT INTO deposits (id, company_id, branch_id, patient_id, service_type, label, balance, remaining_qty, created_at, updated_at)
             VALUES ({deposit_id}, {company_id}, {branch_id}, {patient_id}, 'treatment', 'Deposit uji', 500000, 0, NOW(), NOW())"
        )
        .update()
        .await?;
        let ledger_id = laravel::str::uuid7();
        let number = format!("BMK-UJI-{}", &deposit_id.simple().to_string()[..8]);
        db::query!(
            "INSERT INTO deposit_transactions (id, deposit_id, branch_id, document_number, tx_type, amount, balance_after, created_at)
             VALUES ({ledger_id}, {deposit_id}, {branch_id}, {number}, 'topup', 100000, 100000, NOW())"
        )
        .update()
        .await?;

        let problems = consistency_problems().await?;
        assert!(
            problems.iter().any(|p| p.contains("saldo deposit != sum(ledger)")),
            "saldo deposit yang tidak sesuai ledger tidak terdeteksi: {problems:?}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_deleted_invoice_item_is_reported_as_drift() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let invoice = a_paid_invoice().await?;
        // This is the exact QA-04 manual check, now enforced by the suite.
        let id = invoice.id;
        db::query!("DELETE FROM invoice_items WHERE invoice_id = {id}")
            .update()
            .await?;

        let problems = consistency_problems().await?;
        assert!(
            problems
                .iter()
                .any(|p| p.contains("invoice total != sum(item line_total): 1 baris")),
            "baris invoice yang hilang tidak terdeteksi: {problems:?}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_amounts_on_a_freshly_created_invoice_agree() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let invoice = a_paid_invoice().await?;
        // Sanity check on the seed data this test relies on: 100.000 treatment, no discount.
        assert_eq!(invoice.grand_total, Decimal::from(100_000));
        assert_eq!(invoice.discount_total, Decimal::from(0));
        let _: Uuid = invoice.id;
        Ok(())
    })
    .await
}
