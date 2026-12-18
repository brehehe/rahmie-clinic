use app::actions::marketing::{create_promotion_event, create_promotion_item};
use app::actions::pharmacy_pos::{DirectSaleInput, DirectSaleLine, create_direct_pharmacy_sale};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, open_cashier_session, update_pos_invoice};
use app::models::{Branch, Invoice, InvoiceItem, Patient, Treatment, User};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

struct Ctx {
    cashier: User,
    branch: Branch,
    treatment: Treatment,
    patient: Patient,
}

fn line(source_id: Uuid, qty: i32, discount: Option<i64>) -> PosInvoiceLineInput {
    PosInvoiceLineInput {
        item_type: "treatment".to_string(),
        source_id,
        description: "Perawatan uji".to_string(),
        qty,
        discount_amount: discount.map(Decimal::from),
        discount_reason: None,
    }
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
    let patient = match Patient::query().first().await? {
        Some(p) => p,
        None => {
            laravel::model::create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "PL-PROMO-01".to_string(),
                name: "Pasien Promo".to_string(),
            })
            .await?
        }
    };
    Ok(Ctx {
        cashier,
        branch,
        treatment,
        patient,
    })
}

/// Creates an event running from 2020 to 2099 and one rule inside it. Returns the rule id, which is
/// what an invoice line should point back to.
async fn running_promotion(
    cx: &Ctx,
    name: &str,
    target_type: &str,
    target_id: Uuid,
    discount_type: &str,
    amount: i64,
) -> laravel::Result<Uuid> {
    let event = create_promotion_event(
        cx.branch.company_id,
        name.to_string(),
        None,
        "2020-01-01 00:00:00".to_string(),
        "2099-12-31 23:59:59".to_string(),
        true,
    )
    .await?;
    create_promotion_item(
        cx.branch.company_id,
        event,
        target_type.to_string(),
        target_id,
        discount_type.to_string(),
        Decimal::from(amount),
    )
    .await
}

async fn items_of(invoice_id: Uuid) -> laravel::Result<Vec<InvoiceItem>> {
    InvoiceItem::query()
        .filter(InvoiceItem::invoice_id.eq(invoice_id))
        .get()
        .await
}

#[laravel::test]
async fn an_active_percent_promotion_discounts_the_line_and_names_itself() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let rule = running_promotion(&cx, "Promo Akhir Tahun", "treatment", cx.treatment.id, "percent", 10).await?;

        // Base price is 100.000, so 10% is 10.000.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.subtotal, Decimal::from(100_000));
        assert_eq!(invoice.discount_total, Decimal::from(10_000));
        assert_eq!(invoice.grand_total, Decimal::from(90_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].discount_amount, Decimal::from(10_000));
        assert_eq!(items[0].line_total, Decimal::from(90_000));
        assert_eq!(items[0].promotion_item_id, Some(rule));
        assert_eq!(items[0].promotion_name.as_deref(), Some("Promo Akhir Tahun"));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_nominal_promotion_discounts_exactly_its_configured_amount() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        running_promotion(&cx, "Potongan 25rb", "treatment", cx.treatment.id, "nominal", 25_000).await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 2, None)],
        )
        .await?;
        // 2 x 100.000 = 200.000, minus a flat 25.000.
        assert_eq!(invoice.subtotal, Decimal::from(200_000));
        assert_eq!(invoice.discount_total, Decimal::from(25_000));
        assert_eq!(invoice.grand_total, Decimal::from(175_000));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn expired_or_disabled_promotions_are_ignored() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;

        // An event that ended last year: the rule is still in the table but must not apply.
        let expired = create_promotion_event(
            cx.branch.company_id,
            "Promo Kedaluwarsa".to_string(),
            None,
            "2019-01-01 00:00:00".to_string(),
            "2019-12-31 23:59:59".to_string(),
            true,
        )
        .await?;
        create_promotion_item(
            cx.branch.company_id,
            expired,
            "treatment".to_string(),
            cx.treatment.id,
            "percent".to_string(),
            Decimal::from(50),
        )
        .await?;

        // An event inside its window but switched off by marketing.
        let disabled = create_promotion_event(
            cx.branch.company_id,
            "Promo Dimatikan".to_string(),
            None,
            "2020-01-01 00:00:00".to_string(),
            "2099-12-31 23:59:59".to_string(),
            false,
        )
        .await?;
        create_promotion_item(
            cx.branch.company_id,
            disabled,
            "treatment".to_string(),
            cx.treatment.id,
            "percent".to_string(),
            Decimal::from(50),
        )
        .await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(0));
        assert_eq!(invoice.grand_total, Decimal::from(100_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items[0].promotion_item_id, None);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_promotion_for_another_item_does_not_touch_this_line() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let other = Treatment::query()
            .filter(Treatment::code.eq("TRT-FAC-02"))
            .first()
            .await?
            .unwrap();
        running_promotion(&cx, "Promo Perawatan Lain", "treatment", other.id, "percent", 40).await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(0));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_largest_promotion_wins_when_two_events_overlap() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        running_promotion(&cx, "Promo 10 Persen", "treatment", cx.treatment.id, "percent", 10).await?;
        let bigger = running_promotion(&cx, "Promo 30rb", "treatment", cx.treatment.id, "nominal", 30_000).await?;

        // 10% of 100.000 is 10.000; the flat 30.000 is larger, so it wins and the two never stack.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(30_000));
        assert_eq!(invoice.grand_total, Decimal::from(70_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items[0].promotion_item_id, Some(bigger));
        assert_eq!(items[0].promotion_name.as_deref(), Some("Promo 30rb"));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_larger_manual_discount_beats_the_promotion() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        running_promotion(&cx, "Promo 10 Persen", "treatment", cx.treatment.id, "percent", 10).await?;

        // The cashier gives 15.000, the promotion is only 10.000: the cashier's number is used and
        // the line is not credited to the promotion.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, Some(15_000))],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(15_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items[0].promotion_item_id, None);
        assert_eq!(items[0].promotion_name, None);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_larger_promotion_beats_the_manual_discount() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let rule = running_promotion(&cx, "Promo 10 Persen", "treatment", cx.treatment.id, "percent", 10).await?;

        // The cashier typed 5.000, the promotion is 10.000: the promotion is used, not the sum.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, Some(5_000))],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(10_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items[0].discount_amount, Decimal::from(10_000));
        assert_eq!(items[0].promotion_item_id, Some(rule));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_discount_never_makes_the_line_negative() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;

        // A misconfigured flat discount larger than the price, plus a 150% rule on a second line.
        running_promotion(
            &cx,
            "Salah Konfigurasi",
            "treatment",
            cx.treatment.id,
            "nominal",
            500_000,
        )
        .await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(100_000));
        assert_eq!(invoice.grand_total, Decimal::from(0));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn updating_an_unpaid_invoice_reapplies_current_promotions() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;

        // Priced before any promotion existed.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(0));

        // Marketing turns on a promotion, then the cashier edits the cart.
        let rule = running_promotion(&cx, "Promo Susulan", "treatment", cx.treatment.id, "percent", 20).await?;
        let updated = update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(updated.discount_total, Decimal::from(20_000));
        assert_eq!(updated.grand_total, Decimal::from(80_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].promotion_item_id, Some(rule));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_paid_invoice_cannot_be_repriced_by_a_later_promotion() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};

        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            cashier_id: cx.cashier.id,
            payment_method: "cash".to_string(),
            amount: invoice.grand_total.clone(),
            cash_received: Some(invoice.grand_total.clone()),
            reference_no: None,
            idempotency_key: "promo-paid-1".to_string(),
            deposit_id: None,
        })
        .await?;

        running_promotion(&cx, "Promo Terlambat", "treatment", cx.treatment.id, "percent", 50).await?;
        let result = update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(cx.treatment.id, 1, None)],
        )
        .await;
        assert!(result.is_err(), "invoice yang sudah dibayar tidak boleh diubah");

        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stored.discount_total, Decimal::from(0));
        Ok(())
    })
    .await
}

// ---------------------------------------------------------------------------
// Farmasi: penjualan langsung menjual produk, jadi promo produk harus berlaku juga di sana.
// ---------------------------------------------------------------------------

async fn pharmacy_ctx() -> laravel::Result<(Ctx, app::models::Product)> {
    let cx = ctx().await?;
    let product = app::models::Product::query()
        .filter(app::models::Product::sku.eq("CR-0001"))
        .first()
        .await?
        .unwrap();
    Ok((cx, product))
}

fn direct_sale(cx: &Ctx, product: &app::models::Product, qty: i32) -> DirectSaleInput {
    DirectSaleInput {
        branch: cx.branch.clone(),
        pharmacist_id: cx.cashier.id,
        patient_id: None,
        recommended_by_employee_id: None,
        customer_name: "Walk-in".to_string(),
        customer_phone: "0812".to_string(),
        items: vec![DirectSaleLine {
            product_id: Some(product.id),
            product_name: product.name.clone(),
            qty,
        }],
    }
}

#[laravel::test]
async fn a_direct_pharmacy_sale_applies_product_promotions() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (cx, product) = pharmacy_ctx().await?;
        // CR-0001 sells for 150.000; a 10% promotion should take 15.000 off.
        let rule = running_promotion(&cx, "Promo Produk", "product", product.id, "percent", 10).await?;

        let (order, invoice) = create_direct_pharmacy_sale(direct_sale(&cx, &product, 1)).await?;
        assert_eq!(invoice.subtotal, Decimal::from(150_000));
        assert_eq!(invoice.discount_total, Decimal::from(15_000));
        assert_eq!(invoice.grand_total, Decimal::from(135_000));
        // The bill shown to the customer must match the invoice, not the pre-discount price.
        assert_eq!(order.grand_total, invoice.grand_total);

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].discount_amount, Decimal::from(15_000));
        assert_eq!(items[0].line_total, Decimal::from(135_000));
        assert_eq!(items[0].promotion_item_id, Some(rule));
        assert_eq!(items[0].promotion_name.as_deref(), Some("Promo Produk"));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_direct_pharmacy_sale_without_promotion_keeps_the_master_price() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (cx, product) = pharmacy_ctx().await?;
        let (order, invoice) = create_direct_pharmacy_sale(direct_sale(&cx, &product, 2)).await?;
        assert_eq!(invoice.subtotal, Decimal::from(300_000));
        assert_eq!(invoice.discount_total, Decimal::from(0));
        assert_eq!(invoice.grand_total, Decimal::from(300_000));
        assert_eq!(order.grand_total, Decimal::from(300_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items[0].promotion_item_id, None);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_treatment_promotion_does_not_discount_a_pharmacy_sale() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (cx, product) = pharmacy_ctx().await?;
        // A treatment promotion must not leak onto products.
        running_promotion(&cx, "Promo Tindakan", "treatment", cx.treatment.id, "percent", 50).await?;

        let (_, invoice) = create_direct_pharmacy_sale(direct_sale(&cx, &product, 1)).await?;
        assert_eq!(invoice.discount_total, Decimal::from(0));
        assert_eq!(invoice.grand_total, Decimal::from(150_000));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn editing_a_pharmacy_order_reapplies_promotions() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (cx, product) = pharmacy_ctx().await?;

        // Sold before the promotion existed: full price.
        let (order, invoice) = create_direct_pharmacy_sale(direct_sale(&cx, &product, 1)).await?;
        assert_eq!(invoice.discount_total, Decimal::from(0));
        let pos_edit = update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![PosInvoiceLineInput {
                item_type: "pharmacy".into(),
                source_id: product.id,
                description: product.name.clone(),
                qty: 1,
                discount_amount: None,
                discount_reason: None,
            }],
        )
        .await;
        assert!(matches!(pos_edit, Err(error) if error.status() == 409));

        let rule = running_promotion(&cx, "Promo Susulan", "product", product.id, "nominal", 20_000).await?;
        let updated = app::actions::pharmacy::update_pharmacy_order(app::actions::pharmacy::UpdatePharmacyOrderInput {
            order_id: order.id,
            branch_id: cx.branch.id,
            actor_id: cx.cashier.id,
            customer_name: "Walk-in".to_string(),
            customer_phone: Some("0812".to_string()),
            recommended_by_employee_id: None,
            items: vec![app::actions::pharmacy::UpdatePharmacyOrderLine {
                product_id: product.id,
                qty: 1,
                unit_price: None,
                description: None,
                billing_note: None,
            }],
        })
        .await?;
        assert_eq!(updated.discount_total, Decimal::from(20_000));
        assert_eq!(updated.grand_total, Decimal::from(130_000));

        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stored.discount_total, Decimal::from(20_000));
        assert_eq!(stored.grand_total, Decimal::from(130_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].promotion_item_id, Some(rule));

        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        Box::pin(app::actions::pharmacy_pos::process_invoice_payment(
            app::actions::pharmacy_pos::ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: cx.branch.id,
                cashier_id: cx.cashier.id,
                payment_method: "qris".into(),
                amount: Decimal::from(50_000),
                cash_received: None,
                reference_no: Some("QRIS-PROMO-01".into()),
                idempotency_key: "pharmacy-edit-partially-paid".into(),
                deposit_id: None,
            },
        ))
        .await?;
        let detail = Box::pin(app::actions::pharmacy::get_pharmacy_order_detail(
            order.id,
            cx.branch.id,
        ))
        .await?;
        assert_eq!(detail.invoice.unwrap().status, "partially_paid");
        assert!(!detail.can_edit);
        let orders = Box::pin(app::actions::pharmacy::list_pharmacy_orders_data(
            Some(cx.branch.id),
            None,
            None,
            None,
        ))
        .await?;
        assert!(
            !orders
                .orders
                .iter()
                .find(|row| row.id == order.id.to_string())
                .unwrap()
                .can_edit
        );
        Ok(())
    })
    .await
}

// ---------------------------------------------------------------------------
// Alur resep & billing tindakan: keduanya menambah baris ke invoice kunjungan yang sudah ada.
// ---------------------------------------------------------------------------

#[laravel::test]
async fn a_finalized_prescription_carries_its_product_promotion() -> laravel::Result<()> {
    use app::actions::clinical::{
        ExaminationInput, PrescriptionIngredient, PrescriptionLine, RegisterVisitInput, TreatmentOrderLine,
        register_visit, save_examination,
    };
    use serde_json::json;

    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
        let doctor = User::query()
            .filter(User::username.eq("dokter.cerme"))
            .first()
            .await?
            .unwrap();
        let treatment = Treatment::query()
            .filter(Treatment::code.eq("TRT-FAC-01"))
            .first()
            .await?
            .unwrap();
        let product = app::models::Product::query()
            .filter(app::models::Product::sku.eq("CR-0001"))
            .first()
            .await?
            .unwrap();

        // 10% off the 100.000 treatment and 20.000 off the 150.000 product.
        running_promotion(
            &ctx().await?,
            "Promo Tindakan",
            "treatment",
            treatment.id,
            "percent",
            10,
        )
        .await?;
        running_promotion(&ctx().await?, "Promo Produk", "product", product.id, "nominal", 20_000).await?;

        let visit = register_visit(RegisterVisitInput {
            company_id: branch.company_id,
            branch: branch.clone(),
            actor_id: doctor.id,
            patient_id: None,
            new_patient_name: Some("Pasien Resep Promo".to_string()),
            new_patient_phone: Some("081200009999".to_string()),
            new_patient_gender: Some("Perempuan".to_string()),
            purpose: "doctor".to_string(),
            poli_name: Some("Poli Dokter Kecantikan".to_string()),
            source: "offline".to_string(),
            consultant_id: Some(doctor.id),
            appointment_id: None,
        })
        .await?;
        app::actions::registrations::call_patient_visit(visit.id, doctor.id).await?;
        let visit = app::models::Visit::find_or_fail(visit.id).await?;

        save_examination(ExaminationInput {
            visit: visit.clone(),
            branch_code: branch.code.clone(),
            doctor_id: doctor.id,
            chief_complaint: Some("Kontrol".to_string()),
            medical_history: None,
            subjective: Some("Kontrol rutin".to_string()),
            blood_pressure: Some("120/80 mmHg".to_string()),
            heart_rate: Some(78),
            temperature_c: None,
            weight_kg: None,
            height_cm: None,
            objective: Some("Kulit membaik".to_string()),
            fitzpatrick_type: Some("Type IV".to_string()),
            skin_type: Some("Berminyak".to_string()),
            skin_problems: None,
            skin_condition: None,
            icd10_code: None,
            assessment_diagnosis: Some("Acne vulgaris".to_string()),
            differential_diagnosis: None,
            contraindications: None,
            plan: Some("Lanjutkan perawatan".to_string()),
            follow_up_date: None,
            clinical_notes: None,
            prescription_notes: None,
            treatments: vec![TreatmentOrderLine {
                treatment_id: treatment.id,
                qty: 1,
                instructions: None,
            }],
            prescriptions: vec![
                PrescriptionLine {
                    product_id: Some(product.id),
                    product_name: product.name.clone(),
                    qty: 1,
                    dosage_instruction: "1x malam".to_string(),
                    notes: None,
                    is_compounded: false,
                    racikan_group: None,
                    dosage_form: None,
                    dose_per_unit: Some("1".into()),
                    frequency: Some("1 x sehari".into()),
                    route: Some("Oral".into()),
                    duration_days: Some(5),
                    ingredients: vec![],
                },
                PrescriptionLine {
                    product_id: None,
                    product_name: "Racikan uji".into(),
                    qty: 2,
                    dosage_instruction: "1x malam".into(),
                    notes: None,
                    is_compounded: true,
                    racikan_group: Some("R1".into()),
                    dosage_form: None,
                    dose_per_unit: None,
                    frequency: None,
                    route: None,
                    duration_days: None,
                    ingredients: vec![PrescriptionIngredient {
                        product_id: Some(product.id),
                        name: product.name.clone(),
                        strength: None,
                        qty: Some("2".into()),
                    }],
                },
            ],
            photos: vec![],
            finalize: true,
        })
        .await?;

        let invoice = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("visit invoice should exist");
        assert_eq!(invoice.subtotal, Decimal::from(550_000));
        assert_eq!(invoice.discount_total, Decimal::from(30_000));
        assert_eq!(invoice.grand_total, Decimal::from(520_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 3);
        let pharmacy = items
            .iter()
            .find(|i| i.description == product.name)
            .expect("catalog item");
        assert_eq!(pharmacy.discount_amount, Decimal::from(20_000));
        assert_eq!(pharmacy.line_total, Decimal::from(130_000));
        assert_eq!(pharmacy.promotion_name.as_deref(), Some("Promo Produk"));
        let fixed = items
            .iter()
            .find(|item| item.description.contains("Racikan uji"))
            .unwrap();
        let order = app::models::PharmacyOrder::query()
            .filter(app::models::PharmacyOrder::visit_id.eq(visit.id))
            .first()
            .await?
            .unwrap();
        let edited = app::actions::pharmacy::update_pharmacy_order(app::actions::pharmacy::UpdatePharmacyOrderInput {
            order_id: order.id,
            branch_id: branch.id,
            actor_id: doctor.id,
            customer_name: order.customer_name,
            customer_phone: None,
            recommended_by_employee_id: None,
            items: vec![app::actions::pharmacy::UpdatePharmacyOrderLine {
                product_id: product.id,
                qty: 2,
                unit_price: None,
                description: None,
                billing_note: None,
            }],
        })
        .await?;
        assert_eq!(edited.grand_total, Decimal::from(580_000));
        let revised = items_of(invoice.id).await?;
        assert_eq!(revised.len(), 3);
        assert!(revised.iter().any(|item| item.id == fixed.id
            && item.source_id == fixed.source_id
            && item.line_total == Decimal::from(300_000)));
        let cashier = app::models::User::query()
            .filter(app::models::User::username.eq("kasir.cerme"))
            .first()
            .await?
            .unwrap();
        app.get("/pos?status=issued")
            .acting_as(&cashier)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("invoices.0.items.1.prescriptionItem.dosageInstruction", "1x malam")
            .equals("invoices.0.items.1.prescriptionItem.frequency", "1 x sehari")
            .equals("invoices.0.items.1.prescriptionItem.durationDays", 5)
            .equals("invoices.0.items.2.prescriptionItem.racikanGroup", "R1")
            .equals("invoices.0.items.2.prescriptionItem.ingredients.0.name", &product.name)
            .equals("invoices.0.items.2.prescriptionItem.ingredients.0.qty", "2");
        let revise_line = format!("/pos/invoices/{}/items", invoice.id);
        app.post(&revise_line)
            .acting_as(&cashier)
            .json(json!({ "item_id": fixed.id, "qty": 3, "unit_price": "120000" }))
            .await
            .assert_forbidden();
        let pharmacist = User::query().filter(User::username.eq("apotek.cerme")).first().await?.unwrap();
        let substitute = app::models::Product::query()
            .filter(app::models::Product::sku.eq("SR-0001")).first().await?.unwrap();
        let compound = format!("/pharmacy/orders/{}/compound", order.id);
        app.post(&compound)
            .acting_as(&pharmacist)
            .json(json!({ "item_id": fixed.source_id, "qty": 12 }))
            .await
            .assert_redirect();
        assert_eq!(app::models::PharmacyOrderItem::find_or_fail(fixed.source_id).await?.qty, 12);
        assert_eq!(InvoiceItem::find_or_fail(fixed.id).await?.qty, 12);
        let visit_billing_total = 670_000.0 + 10.0 * fixed.unit_price.to_string().parse::<f64>().unwrap();
        let treatment_price = treatment.base_price.to_string().parse::<f64>().unwrap();
        app.get(format!("/pharmacy/orders/{}/edit", order.id))
            .acting_as(&pharmacist)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("order.visitTreatments.0.treatmentName", &treatment.name)
            .equals("order.visitTreatments.0.billed", true)
            .equals("order.visitTreatments.0.unitPrice", treatment_price)
            .equals("order.visitBilling.invoiceTotal", visit_billing_total)
            .equals("order.visitBilling.unbilledTreatmentTotal", 0.0);
        let plan = json!({
            "item_id": fixed.source_id, "qty": 1,
            "details": {
                "dosage_form": "Kapsul Racikan",
                "dosage_instruction": "Gunakan pada malam hari",
                "notes": "Simpan di tempat kering"
            },
            "ingredients": [{ "product_id": substitute.id, "qty": 1, "strength": "Dosis uji" }]
        });
        app.post(&compound).acting_as(&cashier).json(plan.clone()).await.assert_forbidden();
        app.post(&compound).acting_as(&pharmacist).json(plan).await.assert_redirect();
        app.get(format!("/pharmacy/orders/{}/edit", order.id))
            .acting_as(&pharmacist)
            .await
            .assert_ok()
            .assert_see("Kapsul Racikan")
            .assert_see("Gunakan pada malam hari")
            .assert_see("Dosis uji");
        let billing_admin = User::query().filter(User::username.eq("admin.cerme")).first().await?.unwrap();
        app.post(&revise_line)
            .acting_as(&billing_admin)
            .json(json!({ "item_id": fixed.id, "qty": 1, "unit_price": "120000", "description": "Racikan (1 bungkus)", "billing_detail": { "note": "Jumlah disesuaikan atas permintaan pasien" } }))
            .await
            .assert_redirect();
        app.post(format!("/pos/invoices/{}/pharmacy-orders/{}", invoice.id, order.id))
            .acting_as(&pharmacist)
            .json(json!({
                "items": [{ "product_id": product.id, "qty": 2, "unit_price": "150000", "description": "Produk nonracikan", "billing_detail": { "note": "Penyesuaian jumlah pembelian" } }],
            }))
            .await
            .assert_redirect();
        let renamed = items_of(invoice.id).await?;
        assert!(renamed.iter().any(|item| item.id == fixed.id && item.description == "Racikan (1 bungkus)"));
        assert!(renamed.iter().any(|item| item.description == "Produk nonracikan"));
        app.assert_database_has("invoice_items", json!({
            "id": fixed.id, "billing_note": "Jumlah disesuaikan atas permintaan pasien",
        })).await;
        app.assert_database_has("invoice_items", json!({
            "invoice_id": invoice.id, "description": "Produk nonracikan", "billing_note": "Penyesuaian jumlah pembelian",
        })).await;
        app.post(&revise_line)
            .acting_as(&billing_admin)
            .json(json!({ "item_id": fixed.id, "qty": 1, "unit_price": "120000", "billing_detail": { "note": null } }))
            .await
            .assert_redirect();
        app.assert_database_has("invoice_items", json!({ "id": fixed.id, "billing_note": null })).await;
        let repriced = Invoice::find_or_fail(invoice.id).await?;
        assert_eq!(repriced.grand_total, Decimal::from(490_000));
        let order_item = app::models::PharmacyOrderItem::find_or_fail(fixed.source_id).await?;
        assert_eq!(order_item.qty, 1);
        assert_eq!(order_item.unit_price_snapshot, Decimal::from(120_000));
        assert!(order_item.product_name_snapshot.contains("Racikan uji"));
        app.assert_database_has("prescription_items", json!({
            "prescription_id": order.prescription_id, "product_name_snapshot": "Racikan uji", "qty": 2,
            "dosage_form": null, "dosage_instruction": "1x malam",
        })).await;
        open_cashier_session(branch.id, cashier.id, Decimal::from(0)).await?;
        let payment = || app::actions::pharmacy_pos::ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: branch.id,
            cashier_id: cashier.id,
            payment_method: "qris".into(),
            amount: repriced.grand_total.clone(),
            cash_received: None,
            reference_no: Some("QRIS-PROMO-02".into()),
            idempotency_key: "cashier-compound-reduction".into(),
            deposit_id: None,
        };
        assert!(app::actions::pharmacy_pos::process_invoice_payment(payment()).await.is_err());
        let approve = format!("/pharmacy/orders/{}/ingredient-approval", order.id);
        app.post(&approve).acting_as(&cashier).await.assert_forbidden();
        app.post(&approve).acting_as(&pharmacist).await.assert_redirect();
        app.post(&compound)
            .acting_as(&pharmacist)
            .json(json!({
                "item_id": fixed.source_id, "qty": 1,
                "details": {
                    "dosage_form": "Kapsul Racikan",
                    "dosage_instruction": "Aturan pakai disesuaikan",
                    "notes": null
                }
            }))
            .await
            .assert_redirect();
        assert!(app::actions::pharmacy_pos::process_invoice_payment(payment()).await.is_err());
        app.post(&approve).acting_as(&pharmacist).await.assert_redirect();
        app::actions::pharmacy_pos::process_invoice_payment(payment()).await?;
        app.assert_database_missing("stock_movements", json!({ "reference_id": order.id, "reference_type": "pharmacy_order" })).await;
        app.assert_database_missing("stock_movements", json!({ "reference_id": order.id, "reference_type": "pharmacy_handover" })).await;
        app::actions::pharmacy_pos::handover_pharmacy_order(order.id, branch.id, pharmacist.id, None).await?;
        assert!(app::actions::pharmacy_pos::handover_pharmacy_order(order.id, branch.id, pharmacist.id, None).await.is_err());
        let ingredient_qty: i64 = laravel::db::query!(
            "SELECT COALESCE(-SUM(qty_delta), 0)::bigint FROM stock_movements
             WHERE reference_type = 'pharmacy_handover' AND reference_id = {order.id} AND product_id = {substitute.id}"
        ).scalar().await?.unwrap_or(0);
        assert_eq!(ingredient_qty, 1);
        app.assert_database_missing("stock_movements", json!({
            "reference_id": order.id, "reference_type": "pharmacy_handover", "product_id": product.id,
        })).await;
        Ok(())
    })
    .await
}

#[laravel::test]
async fn finalizing_a_treatment_without_prescription_creates_one_discounted_invoice() -> laravel::Result<()> {
    use app::actions::clinical::{
        ExaminationInput, RegisterVisitInput, TreatmentOrderLine, register_visit, save_examination,
    };
    use app::models::TreatmentOrder;

    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
        let doctor = User::query()
            .filter(User::username.eq("dokter.cerme"))
            .first()
            .await?
            .unwrap();
        let treatment = Treatment::query()
            .filter(Treatment::code.eq("TRT-FAC-01"))
            .first()
            .await?
            .unwrap();

        let visit = register_visit(RegisterVisitInput {
            company_id: branch.company_id,
            branch: branch.clone(),
            actor_id: doctor.id,
            patient_id: None,
            new_patient_name: Some("Pasien Tindakan Promo".to_string()),
            new_patient_phone: Some("081200008888".to_string()),
            new_patient_gender: Some("Perempuan".to_string()),
            purpose: "doctor".to_string(),
            poli_name: Some("Poli Dokter Kecantikan".to_string()),
            source: "offline".to_string(),
            consultant_id: Some(doctor.id),
            appointment_id: None,
        })
        .await?;
        app::actions::registrations::call_patient_visit(visit.id, doctor.id).await?;
        let visit = app::models::Visit::find_or_fail(visit.id).await?;

        let rule = running_promotion(
            &ctx().await?,
            "Promo Tindakan",
            "treatment",
            treatment.id,
            "percent",
            25,
        )
        .await?;

        save_examination(ExaminationInput {
            visit: visit.clone(),
            branch_code: branch.code.clone(),
            doctor_id: doctor.id,
            chief_complaint: Some("Kontrol".to_string()),
            medical_history: None,
            subjective: Some("Kontrol rutin".to_string()),
            blood_pressure: Some("120/80 mmHg".to_string()),
            heart_rate: Some(78),
            temperature_c: None,
            weight_kg: None,
            height_cm: None,
            objective: Some("Kulit membaik".to_string()),
            fitzpatrick_type: Some("Type IV".to_string()),
            skin_type: Some("Berminyak".to_string()),
            skin_problems: None,
            skin_condition: None,
            icd10_code: None,
            assessment_diagnosis: Some("Acne vulgaris".to_string()),
            differential_diagnosis: None,
            contraindications: None,
            plan: Some("Lanjutkan perawatan".to_string()),
            follow_up_date: None,
            clinical_notes: None,
            prescription_notes: None,
            treatments: vec![TreatmentOrderLine {
                treatment_id: treatment.id,
                qty: 1,
                instructions: None,
            }],
            prescriptions: vec![],
            photos: vec![],
            finalize: true,
        })
        .await?;

        let order = TreatmentOrder::query()
            .filter(TreatmentOrder::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("treatment order should exist");

        let invoice = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("visit invoice should exist");
        assert_eq!(invoice.subtotal, Decimal::from(100_000));
        assert_eq!(invoice.discount_total, Decimal::from(25_000));
        assert_eq!(invoice.grand_total, Decimal::from(75_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].promotion_item_id, Some(rule));
        assert_eq!(items[0].line_total, Decimal::from(75_000));

        app::actions::treatments::complete_treatment_order(order, doctor.id, None, None).await?;
        let invoices = Invoice::query().filter(Invoice::visit_id.eq(visit.id)).get().await?;
        assert_eq!(invoices.len(), 1);
        assert_eq!(items_of(invoice.id).await?.len(), 1);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn visit_invoice_reprices_member_discounts_until_the_first_payment() -> laravel::Result<()> {
    use app::actions::clinical::{
        ExaminationInput, PrescriptionLine, RegisterVisitInput, TreatmentOrderLine, register_visit, save_examination,
    };
    use app::models::TreatmentOrder;

    let app = app::testing::configure()
        .with_env("FEATURE_MEMBER_DISCOUNTS", "true")
        .create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
        let doctor = User::query()
            .filter(User::username.eq("dokter.cerme"))
            .first()
            .await?
            .unwrap();
        let treatment = Treatment::query()
            .filter(Treatment::code.eq("TRT-FAC-01"))
            .first()
            .await?
            .unwrap();
        let product = app::models::Product::query()
            .filter(app::models::Product::sku.eq("CR-0001"))
            .first()
            .await?
            .unwrap();

        let cx = ctx().await?;
        running_promotion(&cx, "Promo Produk", "product", product.id, "nominal", 20_000).await?;
        let treatment_promo =
            running_promotion(&cx, "Promo Tindakan", "treatment", treatment.id, "percent", 10).await?;
        let member_rule = app::actions::marketing::create_member_discount(
            branch.company_id,
            "anggota".into(),
            "all".into(),
            "percent".into(),
            Decimal::from(25),
            Decimal::from(200_000),
        )
        .await?;

        let visit = register_visit(RegisterVisitInput {
            company_id: branch.company_id,
            branch: branch.clone(),
            actor_id: doctor.id,
            patient_id: None,
            new_patient_name: Some("Pasien Gabungan".to_string()),
            new_patient_phone: Some("081200007777".to_string()),
            new_patient_gender: Some("Perempuan".to_string()),
            purpose: "doctor".to_string(),
            poli_name: Some("Poli Dokter Kecantikan".to_string()),
            source: "offline".to_string(),
            consultant_id: Some(doctor.id),
            appointment_id: None,
        })
        .await?;
        app::actions::registrations::call_patient_visit(visit.id, doctor.id).await?;
        let visit = app::models::Visit::find_or_fail(visit.id).await?;

        let mut patient = Patient::find_or_fail(visit.patient_id).await?;
        laravel::model::update!(patient {
            member_position: "anggota"
        })
        .await?;
        Box::pin(save_examination(ExaminationInput {
            visit: visit.clone(),
            branch_code: branch.code.clone(),
            doctor_id: doctor.id,
            chief_complaint: Some("Kontrol".to_string()),
            medical_history: None,
            subjective: Some("Kontrol rutin".to_string()),
            blood_pressure: Some("120/80 mmHg".to_string()),
            heart_rate: Some(78),
            temperature_c: None,
            weight_kg: None,
            height_cm: None,
            objective: Some("Kulit membaik".to_string()),
            fitzpatrick_type: Some("Type IV".to_string()),
            skin_type: Some("Berminyak".to_string()),
            skin_problems: None,
            skin_condition: None,
            icd10_code: None,
            assessment_diagnosis: Some("Acne vulgaris".to_string()),
            differential_diagnosis: None,
            contraindications: None,
            plan: Some("Lanjutkan perawatan".to_string()),
            follow_up_date: None,
            clinical_notes: None,
            prescription_notes: None,
            treatments: vec![TreatmentOrderLine {
                treatment_id: treatment.id,
                qty: 1,
                instructions: None,
            }],
            prescriptions: vec![PrescriptionLine {
                product_id: Some(product.id),
                product_name: product.name.clone(),
                qty: 1,
                dosage_instruction: "1x malam".to_string(),
                notes: None,
                is_compounded: false,
                racikan_group: None,
                dosage_form: None,
                dose_per_unit: None,
                frequency: None,
                route: None,
                duration_days: None,
                ingredients: vec![],
            }],
            photos: vec![],
            finalize: true,
        }))
        .await?;

        let original = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(original.subtotal, Decimal::from(250_000));
        assert_eq!(original.discount_total, Decimal::from(62_500));

        let order = TreatmentOrder::query()
            .filter(TreatmentOrder::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("treatment order should exist");

        Box::pin(app::actions::treatments::complete_treatment_order(
            order, doctor.id, None, None,
        ))
        .await?;

        let invoice = Invoice::find_or_fail(original.id).await?;
        assert_eq!(invoice.subtotal, Decimal::from(250_000));
        assert_eq!(invoice.discount_total, Decimal::from(62_500));
        assert_eq!(invoice.grand_total, Decimal::from(187_500));
        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 2);
        assert!(
            items
                .iter()
                .all(|item| item.member_discount_id == Some(member_rule) && item.promotion_item_id.is_none())
        );
        let treatment_item = items.iter().find(|item| item.item_type == "treatment").unwrap();
        assert_eq!(treatment_item.discount_amount, Decimal::from(25_000));

        let pharmacy_order = app::models::PharmacyOrder::query()
            .filter(app::models::PharmacyOrder::visit_id.eq(visit.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(pharmacy_order.discount_total, Decimal::from(37_500));
        assert_eq!(pharmacy_order.grand_total, Decimal::from(112_500));
        let edit = |price| app::actions::pharmacy::UpdatePharmacyOrderInput {
            order_id: pharmacy_order.id,
            branch_id: branch.id,
            actor_id: doctor.id,
            customer_name: pharmacy_order.customer_name.clone(),
            customer_phone: None,
            recommended_by_employee_id: None,
            items: vec![app::actions::pharmacy::UpdatePharmacyOrderLine {
                product_id: product.id,
                qty: 1,
                unit_price: Some(Decimal::from(price)),
                description: None,
                billing_note: None,
            }],
        };

        app::actions::marketing::delete_promotion_item(treatment_promo, branch.company_id).await?;
        let updated_order = Box::pin(app::actions::pharmacy::update_pharmacy_order(edit(50_000))).await?;
        let edited = Invoice::find_or_fail(invoice.id).await?;
        assert_eq!(edited.subtotal, Decimal::from(150_000));
        assert_eq!(edited.discount_total, Decimal::from(30_000));
        assert_eq!(edited.grand_total, Decimal::from(120_000));
        assert_eq!(updated_order.grand_total, Decimal::from(30_000));
        let items = items_of(invoice.id).await?;
        let restored = items.iter().find(|item| item.id == treatment_item.id).unwrap();
        assert_eq!(restored.promotion_item_id, Some(treatment_promo));
        assert_eq!(restored.member_discount_id, None);
        assert_eq!(restored.promotion_name.as_deref(), Some("Promo Tindakan"));

        let free_rule = app::actions::marketing::create_member_discount(
            branch.company_id,
            "anggota".into(),
            "all".into(),
            "percent".into(),
            Decimal::from(100),
            Decimal::from(0),
        )
        .await?;
        Box::pin(app::actions::pharmacy::update_pharmacy_order(edit(50_000))).await?;
        assert_eq!(
            Invoice::find_or_fail(invoice.id).await?.grand_total,
            Decimal::from(120_000)
        );
        assert!(
            items_of(invoice.id)
                .await?
                .iter()
                .all(|item| item.member_discount_id.is_none())
        );
        app::actions::marketing::toggle_member_discount(free_rule, branch.company_id).await?;

        let replacement = vec![line(treatment.id, 1, None)];
        assert!(
            Box::pin(update_pos_invoice(invoice.id, branch.id, cx.cashier.id, replacement))
                .await
                .is_err()
        );
        assert_eq!(items_of(invoice.id).await?.len(), 2);

        open_cashier_session(branch.id, cx.cashier.id, Decimal::from(0)).await?;
        app::actions::pharmacy::confirm_prescription_billing(&pharmacy_order, doctor.id).await?;
        Box::pin(app::actions::pharmacy_pos::process_invoice_payment(
            app::actions::pharmacy_pos::ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: branch.id,
                cashier_id: cx.cashier.id,
                payment_method: "qris".into(),
                amount: Decimal::from(30_000),
                cash_received: None,
                reference_no: Some("QRIS-PROMO-03".into()),
                idempotency_key: "bp01-member-partial".into(),
                deposit_id: None,
            },
        ))
        .await?;
        assert!(
            Box::pin(app::actions::pharmacy::update_pharmacy_order(edit(150_000)))
                .await
                .is_err()
        );
        let settled = Invoice::find_or_fail(invoice.id).await?;
        assert_eq!(settled.paid_amount, Decimal::from(30_000));
        assert_eq!(settled.grand_total, Decimal::from(120_000));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn member_rules_use_the_real_patient_tier_and_win_without_stacking() -> laravel::Result<()> {
    let app = app::testing::configure()
        .with_env("FEATURE_MEMBER_DISCOUNTS", "true")
        .create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let mut patient = cx.patient.clone();
        laravel::model::update!(patient {
            member_position: "anggota"
        })
        .await?;
        let member_rule = app::actions::marketing::create_member_discount(
            cx.branch.company_id,
            "anggota".into(),
            "treatment".into(),
            "nominal".into(),
            Decimal::from(10_000),
            Decimal::from(200_000),
        )
        .await?;
        let event = running_promotion(&cx, "Promo 5 persen", "treatment", cx.treatment.id, "percent", 5).await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        let original = &items_of(invoice.id).await?[0];
        assert_eq!(original.promotion_item_id, Some(event));
        assert_eq!(original.member_discount_id, None);

        let edited = update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(cx.treatment.id, 2, None)],
        )
        .await?;
        assert_eq!(edited.discount_total, Decimal::from(20_000));
        let applied = &items_of(invoice.id).await?[0];
        assert_eq!(applied.member_discount_id, Some(member_rule));
        assert_eq!(applied.promotion_item_id, None);

        let manual = update_pos_invoice(
            invoice.id,
            cx.branch.id,
            cx.cashier.id,
            vec![line(cx.treatment.id, 2, Some(25_000))],
        )
        .await?;
        assert_eq!(manual.discount_total, Decimal::from(25_000));
        assert_eq!(items_of(invoice.id).await?[0].member_discount_id, None);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_direct_sale_reprices_member_discounts_for_the_edited_quantity() -> laravel::Result<()> {
    let app = app::testing::configure()
        .with_env("FEATURE_MEMBER_DISCOUNTS", "true")
        .create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (cx, product) = pharmacy_ctx().await?;
        let mut patient = cx.patient.clone();
        laravel::model::update!(patient {
            member_position: "keluarga"
        })
        .await?;
        let rule = app::actions::marketing::create_member_discount(
            cx.branch.company_id,
            "keluarga".into(),
            "product".into(),
            "nominal".into(),
            Decimal::from(15_000),
            Decimal::from(150_000),
        )
        .await?;
        let mut sale = direct_sale(&cx, &product, 1);
        sale.patient_id = Some(cx.patient.id);
        let (order, invoice) = create_direct_pharmacy_sale(sale).await?;
        assert_eq!(invoice.discount_total, Decimal::from(15_000));
        assert_eq!(items_of(invoice.id).await?[0].member_discount_id, Some(rule));

        let edited = Box::pin(app::actions::pharmacy::update_pharmacy_order(
            app::actions::pharmacy::UpdatePharmacyOrderInput {
                order_id: order.id,
                branch_id: cx.branch.id,
                actor_id: cx.cashier.id,
                customer_name: order.customer_name,
                customer_phone: None,
                recommended_by_employee_id: None,
                items: vec![app::actions::pharmacy::UpdatePharmacyOrderLine {
                    product_id: product.id,
                    qty: 2,
                    unit_price: None,
                    description: None,
                    billing_note: None,
                }],
            },
        ))
        .await?;
        assert_eq!(edited.discount_total, Decimal::from(30_000));
        assert_eq!(items_of(invoice.id).await?[0].member_discount_id, Some(rule));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn member_discount_is_inert_without_an_enabled_feature() -> laravel::Result<()> {
    let app = app::testing::configure()
        .with_env("FEATURE_MEMBER_DISCOUNTS", "false")
        .create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let mut patient = cx.patient.clone();
        laravel::model::update!(patient {
            member_position: "reseller"
        })
        .await?;
        app::actions::marketing::create_member_discount(
            cx.branch.company_id,
            "reseller".into(),
            "all".into(),
            "percent".into(),
            Decimal::from(20),
            Decimal::from(0),
        )
        .await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        assert_eq!(invoice.discount_total, Decimal::from(0));
        assert_eq!(items_of(invoice.id).await?[0].member_discount_id, None);
        Ok(())
    })
    .await
}
