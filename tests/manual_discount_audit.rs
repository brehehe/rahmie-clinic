//! Manual discounts must leave a reason behind (audit finding #11).
//!
//! `invoices.discount_reason` was added by migration `000043` with a comment saying manual discounts
//! need an audit trail, but nothing ever wrote to it. The column existed, the UI showed a discount
//! field, and the trail stayed empty — so a 100% line discount left no trace of why.
//!
//! The policy that would make the reason *mandatory* is still open (D10), so it stays optional here.
//! These tests cover what is actually decided: whenever a cashier supplies a reason, it is stored;
//! a promotion never borrows a manual reason; and editing the invoice re-derives it.

use app::actions::marketing::{create_promotion_event, create_promotion_item};
use app::actions::pos::{
    PosInvoiceLineInput, create_pos_invoice, get_pos_workspace_data, query_pos_report_data, update_pos_invoice,
};
use app::actions::reports::get_transactions_report;
use app::models::{AuditLog, Branch, Invoice, Product, Treatment, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

struct Ctx {
    cashier: User,
    branch: Branch,
    treatment: Treatment,
}

async fn ctx() -> laravel::Result<Ctx> {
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
    Ok(Ctx {
        cashier,
        branch,
        treatment,
    })
}

fn line(treatment_id: laravel::str::Uuid, discount: Option<i64>, reason: Option<&str>) -> PosInvoiceLineInput {
    PosInvoiceLineInput {
        item_type: "treatment".to_string(),
        source_id: treatment_id,
        description: "Perawatan uji diskon".to_string(),
        qty: 1,
        discount_amount: discount.map(Decimal::from),
        discount_reason: reason.map(str::to_string),
    }
}

#[laravel::test]
async fn a_manual_discount_keeps_the_reason_the_cashier_typed() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(
                cx.treatment.id,
                Some(10_000),
                Some("Pasien langganan, disetujui dokter"),
            )],
        )
        .await?;

        assert_eq!(invoice.discount_total, Decimal::from(10_000));
        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(
            stored.discount_reason.as_deref(),
            Some("Perawatan uji diskon: Pasien langganan, disetujui dokter")
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_discount_without_a_reason_stores_nothing() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        // Optional today: the policy that would require it is still an open decision (D10).
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(5_000), None)],
        )
        .await?;

        assert_eq!(invoice.discount_total, Decimal::from(5_000));
        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stored.discount_reason, None);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_blank_reason_is_not_stored_as_whitespace() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(1_000), Some("   "))],
        )
        .await?;

        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(
            stored.discount_reason, None,
            "alasan kosong tidak boleh tersimpan sebagai spasi"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_promotion_does_not_inherit_a_manual_reason() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let company_id = cx.branch.company_id;

        // A 40% treatment promotion beats the 5.000 manual discount, so the promotion is what
        // actually reduced the price.
        let event = create_promotion_event(
            company_id,
            "Promo Uji Alasan".to_string(),
            None,
            "2020-01-01 00:00:00".to_string(),
            "2099-12-31 23:59:59".to_string(),
            true,
        )
        .await?;
        create_promotion_item(
            company_id,
            event,
            "treatment".to_string(),
            cx.treatment.id,
            "percent".to_string(),
            Decimal::from(40),
        )
        .await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(5_000), Some("Alasan manual yang kalah"))],
        )
        .await?;

        // 40% of 100.000 = 40.000, larger than the manual 5.000.
        assert_eq!(invoice.discount_total, Decimal::from(40_000));
        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(
            stored.discount_reason, None,
            "promo yang menang tidak boleh memakai alasan manual kasir"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn editing_the_invoice_rederives_the_reason() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(10_000), Some("Alasan awal"))],
        )
        .await?;

        // The cashier changes both the amount and the reason. The stored note must follow, otherwise
        // it would describe a discount that is no longer on the invoice.
        update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(
                cx.treatment.id,
                Some(25_000),
                Some("Koreksi: tindakan tidak jadi diambil"),
            )],
        )
        .await?;

        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stored.discount_total, Decimal::from(25_000));
        assert_eq!(
            stored.discount_reason.as_deref(),
            Some("Perawatan uji diskon: Koreksi: tindakan tidak jadi diambil")
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn removing_the_discount_clears_the_reason() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(10_000), Some("Diskon sementara"))],
        )
        .await?;

        update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(cx.treatment.id, None, None)],
        )
        .await?;

        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stored.discount_total, Decimal::from(0));
        assert_eq!(
            stored.discount_reason, None,
            "alasan lama harus hilang saat diskonnya dihapus"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn reasons_from_several_lines_are_collected_on_the_invoice() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let product = Product::query()
            .filter(Product::sku.eq("CR-0001"))
            .first()
            .await?
            .unwrap();

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![
                line(cx.treatment.id, Some(10_000), Some("Diskon tindakan")),
                PosInvoiceLineInput {
                    item_type: "pharmacy".to_string(),
                    source_id: product.id,
                    description: product.name.clone(),
                    qty: 1,
                    discount_amount: Some(Decimal::from(20_000)),
                    discount_reason: Some("Barang hampir kedaluwarsa".to_string()),
                },
            ],
        )
        .await?;

        assert_eq!(invoice.discount_total, Decimal::from(30_000));
        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        let reason = stored.discount_reason.unwrap_or_default();
        assert!(
            reason.contains("Diskon tindakan") && reason.contains("Barang hampir kedaluwarsa"),
            "alasan tiap baris harus terkumpul, dapat: {reason}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_transaction_report_shows_the_discount_reason() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        // A discount that is stored but never displayed is not an audit trail: nobody opens the
        // database to find out why a price was cut. The report is where the manager looks.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(15_000), Some("Pasien rujukan dokter"))],
        )
        .await?;

        let report = get_transactions_report(None, None, None, None, None).await?;
        let row = report
            .rows
            .iter()
            .find(|r| r.id == invoice.id.to_string())
            .expect("invoice harus muncul di laporan transaksi");

        assert_eq!(row.discount_amount, 15_000.0);
        assert_eq!(
            row.discount_reason.as_deref(),
            Some("Perawatan uji diskon: Pasien rujukan dokter")
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_pos_discount_report_carries_the_reason() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(12_000), Some("Promo internal staf"))],
        )
        .await?;

        // The POS "Laporan Diskon" is the cashier's own view of the same invoices. It reads the
        // workspace payload, not the manager report, so the field has to travel there too.
        let workspace = get_pos_workspace_data(Some(cx.branch.id), cx.cashier.id, &Default::default()).await?;
        let row = workspace
            .invoices
            .iter()
            .find(|r| r.id == invoice.id.to_string())
            .expect("invoice harus muncul di workspace POS");

        assert_eq!(row.discount_total, 12_000.0);
        assert_eq!(
            row.discount_reason.as_deref(),
            Some("Perawatan uji diskon: Promo internal staf")
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_pos_discount_report_endpoint_carries_the_reason() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(7_500), Some("Kompensasi keterlambatan"))],
        )
        .await?;

        // The report window pages through `/pos/reports/data`, which is a separate query from the
        // workspace payload. Both have to carry the reason or the paged report silently loses it.
        let page = query_pos_report_data(Some(cx.branch.id), "report-discount", None, None, 1, 50, None).await?;
        let row = page
            .rows
            .iter()
            .find(|r| r.id == invoice.id)
            .expect("invoice diskon harus muncul di laporan diskon POS");

        assert_eq!(row.discount_total, 7_500.0);
        assert_eq!(
            row.discount_reason.as_deref(),
            Some("Perawatan uji diskon: Kompensasi keterlambatan")
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_audit_log_keeps_the_reason_across_edits() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            None,
            vec![line(cx.treatment.id, Some(10_000), Some("Alasan pertama"))],
        )
        .await?;

        update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(cx.treatment.id, Some(30_000), Some("Alasan kedua"))],
        )
        .await?;

        // The invoice row only remembers the latest reason. If the audit log did not carry it too,
        // the original justification would be gone the moment someone edits the discount.
        let created = AuditLog::query()
            .filter(AuditLog::resource_id.eq(invoice.id) & AuditLog::action.eq("pos.invoice.created"))
            .first()
            .await?
            .expect("audit log pembuatan invoice harus ada");
        assert_eq!(created.reason.as_deref(), Some("Perawatan uji diskon: Alasan pertama"));

        let updated = AuditLog::query()
            .filter(AuditLog::resource_id.eq(invoice.id) & AuditLog::action.eq("pos.invoice.updated"))
            .first()
            .await?
            .expect("audit log perubahan invoice harus ada");
        assert_eq!(updated.reason.as_deref(), Some("Perawatan uji diskon: Alasan kedua"));
        Ok(())
    })
    .await
}
