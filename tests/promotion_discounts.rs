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
        ExaminationInput, PrescriptionLine, RegisterVisitInput, TreatmentOrderLine, register_visit, save_examination,
    };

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
        })
        .await?;

        // Finalizing the examination writes the prescription onto the visit invoice. The treatment
        // line is billed later, when the treatment order completes, so only the pharmacy line is
        // present here.
        let invoice = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("visit invoice should exist");
        assert_eq!(invoice.subtotal, Decimal::from(150_000));
        assert_eq!(invoice.discount_total, Decimal::from(20_000));
        assert_eq!(invoice.grand_total, Decimal::from(130_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 1);
        let pharmacy = items.iter().find(|i| i.item_type == "pharmacy").expect("pharmacy line");
        assert_eq!(pharmacy.discount_amount, Decimal::from(20_000));
        assert_eq!(pharmacy.line_total, Decimal::from(130_000));
        assert_eq!(pharmacy.promotion_name.as_deref(), Some("Promo Produk"));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn billing_a_completed_treatment_order_applies_treatment_promotions() -> laravel::Result<()> {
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

        // Billing happens when the treatment order completes, after the promotion went live.
        let rule = running_promotion(
            &ctx().await?,
            "Promo Tindakan",
            "treatment",
            treatment.id,
            "percent",
            25,
        )
        .await?;
        app::actions::pharmacy_pos::bill_completed_treatment_order(order.id, doctor.id).await?;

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
        Ok(())
    })
    .await
}

#[laravel::test]
async fn billing_treatment_later_keeps_the_prescription_discount_already_on_the_invoice() -> laravel::Result<()> {
    use app::actions::clinical::{
        ExaminationInput, PrescriptionLine, RegisterVisitInput, TreatmentOrderLine, register_visit, save_examination,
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
        let product = app::models::Product::query()
            .filter(app::models::Product::sku.eq("CR-0001"))
            .first()
            .await?
            .unwrap();

        let cx = ctx().await?;
        running_promotion(&cx, "Promo Produk", "product", product.id, "nominal", 20_000).await?;
        running_promotion(&cx, "Promo Tindakan", "treatment", treatment.id, "percent", 10).await?;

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
        })
        .await?;

        let order = TreatmentOrder::query()
            .filter(TreatmentOrder::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("treatment order should exist");

        // The invoice already carries the 20.000 prescription discount; billing the treatment must
        // add its own 10.000 without wiping the first one.
        app::actions::pharmacy_pos::bill_completed_treatment_order(order.id, doctor.id).await?;

        let invoice = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .first()
            .await?
            .expect("visit invoice should exist");
        assert_eq!(invoice.subtotal, Decimal::from(250_000));
        assert_eq!(invoice.discount_total, Decimal::from(30_000));
        assert_eq!(invoice.grand_total, Decimal::from(220_000));

        let items = items_of(invoice.id).await?;
        assert_eq!(items.len(), 2);
        let pharmacy = items.iter().find(|i| i.item_type == "pharmacy").unwrap();
        let treatment_item = items.iter().find(|i| i.item_type == "treatment").unwrap();
        assert_eq!(pharmacy.discount_amount, Decimal::from(20_000));
        assert_eq!(treatment_item.discount_amount, Decimal::from(10_000));
        assert_eq!(treatment_item.line_total, Decimal::from(90_000));
        Ok(())
    })
    .await
}
