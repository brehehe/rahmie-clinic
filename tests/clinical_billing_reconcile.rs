use app::actions::clinical::{RegisterVisitInput, register_visit};
use app::models::{Branch, MedicalRecord, Treatment, TreatmentOrder, TreatmentOrderItem, User, Visit};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

async fn legacy_treatment() -> laravel::Result<(Visit, TreatmentOrder, User, User)> {
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let doctor = User::query()
        .filter(User::username.eq("dokter.cerme"))
        .first()
        .await?
        .unwrap();
    let cashier = User::query()
        .filter(User::username.eq("kasir.cerme"))
        .first()
        .await?
        .unwrap();
    let treatment = Treatment::query()
        .filter(Treatment::code.eq("TRT-FAC-01"))
        .first()
        .await?
        .unwrap();

    let mut visit = register_visit(RegisterVisitInput {
        company_id: branch.company_id,
        branch: branch.clone(),
        actor_id: doctor.id,
        patient_id: None,
        new_patient_name: Some("Pasien Uji Rekonsiliasi".into()),
        new_patient_phone: None,
        new_patient_gender: None,
        purpose: "doctor".into(),
        poli_name: None,
        source: "offline".into(),
        consultant_id: Some(doctor.id),
        appointment_id: None,
    })
    .await?;
    update!(visit { status: "examined" }).await?;
    create!(MedicalRecord {
        company_id: branch.company_id,
        branch_id: branch.id,
        visit_id: visit.id,
        patient_id: visit.patient_id,
        doctor_id: doctor.id,
        status: "finalized",
    })
    .await?;
    let order = create!(TreatmentOrder {
        branch_id: branch.id,
        visit_id: visit.id,
        patient_id: visit.patient_id,
        doctor_id: doctor.id,
        order_number: format!("TRT-{}", laravel::str::uuid7().simple()),
        status: "completed",
    })
    .await?;
    create!(TreatmentOrderItem {
        treatment_order_id: order.id,
        treatment_id: treatment.id,
        qty: 1,
        unit_price_snapshot: Decimal::from(100_000),
        subtotal: Decimal::from(100_000),
        status: "completed",
    })
    .await?;
    Ok((visit, order, cashier, doctor))
}

#[laravel::test]
async fn reconciliation_previews_then_recovers_one_treatment_using_its_snapshot() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (visit, order, cashier, doctor) = app.scope(async || legacy_treatment().await).await?;

    let preview = format!("clinical:reconcile-billing --visit {}", visit.id);
    let apply = format!("{preview} --apply-order {}", order.id);
    app.command(&preview)
        .await
        .assert_successful()
        .assert_output_contains("0/1 baris tertaut");
    app.assert_database_missing("invoices", json!({ "visit_id": visit.id }))
        .await;

    app.command(&format!("{apply} --expected-total 100000 --actor {}", doctor.id))
        .await
        .assert_exit_code(1);
    app.command(&format!("{apply} --expected-total 90000 --actor {}", cashier.id))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("harus sama dengan snapshot");
    app.assert_database_missing("invoices", json!({ "visit_id": visit.id }))
        .await;

    let apply = format!("{apply} --expected-total 100000 --actor {}", cashier.id);
    app.command(&apply)
        .await
        .assert_successful()
        .assert_output_contains("Tagihan diterbitkan");
    app.command(&apply)
        .await
        .assert_successful()
        .assert_output_contains("sudah memiliki tautan");
    app.assert_database_count("invoices", 1).await;
    app.assert_database_has(
        "invoices",
        json!({
            "visit_id": visit.id, "grand_total": 100000, "status": "issued", "issued_by": cashier.id,
        }),
    )
    .await;
    app.assert_database_has(
        "audit_logs",
        json!({
            "action": "invoice.clinical_billing_reconciled", "actor_id": cashier.id,
        }),
    )
    .await;
    app.assert_database_has("visits", json!({ "id": visit.id, "status": "examined" }))
        .await;
    app.assert_database_count("payments", 0).await;
    app.assert_database_count("commissions", 0).await;
    Ok(())
}

#[laravel::test]
async fn reconciliation_blocks_a_potentially_separate_pos_charge() -> laravel::Result<()> {
    use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice};

    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (visit, order, cashier, _) = app.scope(async || legacy_treatment().await).await?;
    app.scope(async || -> laravel::Result<()> {
        let item = TreatmentOrderItem::query()
            .filter(TreatmentOrderItem::treatment_order_id.eq(order.id))
            .first()
            .await?
            .unwrap();
        create_pos_invoice(
            visit.branch_id,
            cashier.id,
            Some(visit.patient_id),
            vec![PosInvoiceLineInput {
                item_type: "treatment".into(),
                source_id: item.treatment_id,
                description: "Tindakan tercatat di POS".into(),
                qty: 1,
                discount_amount: None,
                discount_reason: None,
            }],
        )
        .await?;
        Ok(())
    })
    .await?;

    app.command(&format!(
        "clinical:reconcile-billing --visit {} --apply-order {} --expected-total 100000 --actor {}",
        visit.id, order.id, cashier.id,
    ))
    .await
    .assert_exit_code(1)
    .assert_error_output_contains("perlu diperiksa manual");
    app.assert_database_count("invoices", 1).await;
    app.assert_database_missing("invoices", json!({ "visit_id": visit.id }))
        .await;
    Ok(())
}
