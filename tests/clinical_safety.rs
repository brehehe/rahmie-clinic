use app::actions::clinical::{RegisterVisitInput, register_visit};
use app::models::{Branch, Product, Treatment, TreatmentOrder, User};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn clinical_safety_blocks_incomplete_soap_incomplete_rx_and_bad_vitals() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (doctor, visit, product) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let product = Product::query()
                .filter(Product::sku.eq("CR-0001"))
                .first()
                .await?
                .unwrap();
            let visit = register_visit(RegisterVisitInput {
                company_id: branch.company_id,
                branch,
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Safety Klinis".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            Ok((doctor, visit, product))
        })
        .await?;

    let clinical_url = format!("/clinical/visits/{}", visit.id);

    // D-01: Empty SOAP cannot be finalized.
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({ "finalize": true }))
        .await
        .assert_status(422);

    // D-04: Out-of-range vital signs and past follow-up date are rejected.
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({ "heart_rate": 999 }))
        .await
        .assert_status(422);

    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({ "blood_pressure": "80/120" }))
        .await
        .assert_status(422);

    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({ "temperature_c": "50.0" }))
        .await
        .assert_status(422);

    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({ "follow_up_date": "2020-01-01" }))
        .await
        .assert_status(422);

    // D-02: Incomplete prescription (missing frequency/route/duration_days) blocks finalization.
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Kulit kemerahan",
            "objective": "Eritema ringan",
            "assessment_diagnosis": "Dermatitis kontak",
            "plan": "Terapi topikal",
            "prescriptions": [{
                "product_id": product.id,
                "product_name": product.name,
                "qty": 1,
                "dosage_instruction": "Oles tipis"
            }],
            "finalize": true
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn treatment_order_cannot_complete_before_start() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (doctor, visit, treatment) = app
        .scope(async || -> laravel::Result<_> {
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
                branch,
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Tindakan".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: None,
                appointment_id: None,
            })
            .await?;
            Ok((doctor, visit, treatment))
        })
        .await?;

    let clinical_url = format!("/clinical/visits/{}", visit.id);
    app.post(format!("/registrations/{}/call", visit.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Komedo",
            "objective": "Kulit berminyak",
            "assessment_diagnosis": "Acne vulgaris",
            "plan": "Facial & serum",
            "treatments": [{ "treatment_id": treatment.id, "qty": 1, "instructions": "Standar" }],
            "finalize": true
        }))
        .await
        .assert_redirect();

    app.assert_database_has("visits", json!({ "id": visit.id, "consultant_id": doctor.id }))
        .await;

    let order = app
        .scope(async || {
            TreatmentOrder::query()
                .filter(TreatmentOrder::visit_id.eq(visit.id))
                .first()
                .await
        })
        .await?
        .unwrap();

    // D-05: Ordered treatment cannot be completed directly.
    app.post(format!("/treatments/orders/{}/complete", order.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_status(422);

    // Must start first, then complete.
    app.post(format!("/treatments/orders/{}/start", order.id))
        .acting_as(&doctor)
        .json(json!({ "executor_id": doctor.id }))
        .await
        .assert_redirect();

    app.post(format!("/treatments/orders/{}/complete", order.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();

    app.assert_database_has("treatment_orders", json!({ "id": order.id, "status": "completed" }))
        .await;

    // D-03: Patient allergy recording, display (notes AS reaction), and validation.
    app.post(format!("/clinical/visits/{}/allergies", visit.id))
        .acting_as(&doctor)
        .json(json!({ "allergen": "Penisilin", "severity": "unknown" }))
        .await
        .assert_status(422);

    app.post(format!("/clinical/visits/{}/allergies", visit.id))
        .acting_as(&doctor)
        .json(json!({ "allergen": "Penisilin", "severity": "severe", "reaction": "Ruam kulit" }))
        .await
        .assert_redirect();

    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("allergies.0.allergen", "Penisilin")
        .equals("allergies.0.severity", "severe")
        .equals("allergies.0.reaction", "Ruam kulit");

    Ok(())
}
