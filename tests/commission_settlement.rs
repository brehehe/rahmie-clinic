//! Treatment commissions must only become `earned` after the invoice is paid, and a product
//! recommendation commission must settle alongside the treatment commission it was created with.
//!
//! Audit finding #1 claimed the recommendation commission could never settle because its
//! `source_id` pointed at the treatment order while the settlement query matched something else.
//! This test checks the real behaviour instead of trusting either the code reading or the claim.

use app::actions::clinical::{
    ExaminationInput, RegisterVisitInput, TreatmentOrderLine, register_visit, save_examination,
};
use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};
use app::actions::pos::open_cashier_session;
use app::models::{Branch, Commission, Invoice, Treatment, TreatmentOrder, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn completed_order() -> laravel::Result<(User, Branch, TreatmentOrder, Invoice)> {
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let doctor = User::query()
        .filter(User::username.eq("dokter.cerme"))
        .first()
        .await?
        .unwrap();
    let therapist = User::query().filter(User::username.eq("terapis.cerme")).first().await?;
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
        new_patient_name: Some("Pasien Komisi".to_string()),
        new_patient_phone: Some("081200006666".to_string()),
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

    // The recommender is a different employee from the executor, so both commission rows exist.
    let recommender = therapist.unwrap_or(doctor.clone());
    app::actions::treatments::complete_treatment_order(order.clone(), doctor.id, Some(recommender.id), None).await?;

    let invoice = Invoice::query()
        .filter(Invoice::visit_id.eq(visit.id))
        .first()
        .await?
        .expect("billing should create the visit invoice");

    Ok((doctor, branch, order, invoice))
}

#[laravel::test]
async fn both_commission_rows_start_pending_and_become_earned_only_after_payment() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (doctor, branch, order, invoice) = completed_order().await?;

        let commissions = Commission::query()
            .filter(Commission::source_id.eq(order.id))
            .get()
            .await?;
        assert_eq!(commissions.len(), 2, "treatment and recommendation commissions");
        for c in &commissions {
            assert_eq!(
                c.status, "pending",
                "commission {} must wait for payment",
                c.source_type
            );
        }

        open_cashier_session(branch.id, doctor.id, Decimal::from(0)).await?;
        process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: branch.id,
            cashier_id: doctor.id,
            payment_method: "cash".to_string(),
            amount: invoice.grand_total.clone(),
            cash_received: Some(invoice.grand_total.clone()),
            reference_no: None,
            idempotency_key: "commission-settle-1".to_string(),
            deposit_id: None,
        })
        .await?;

        let settled = Commission::query()
            .filter(Commission::source_id.eq(order.id))
            .get()
            .await?;
        for c in &settled {
            assert_eq!(
                c.status, "earned",
                "commission {} should settle once the invoice is paid",
                c.source_type
            );
        }
        Ok(())
    })
    .await
}
