use app::actions::clinical::{RegisterVisitInput, register_visit};
use app::models::{Branch, Invoice, Product, ProductStock, Treatment, User, VisitStatus, Warehouse};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

#[test]
fn visit_status_enforces_valid_clinical_transitions() {
    assert!(VisitStatus::Registered.can_transition_to(VisitStatus::Waiting));
    assert!(VisitStatus::Waiting.can_transition_to(VisitStatus::InExamination));
    assert!(VisitStatus::InExamination.can_transition_to(VisitStatus::Examined));
    assert!(VisitStatus::Examined.can_transition_to(VisitStatus::Completed));

    assert!(!VisitStatus::Completed.can_transition_to(VisitStatus::Waiting));
    assert!(!VisitStatus::Cancelled.can_transition_to(VisitStatus::InExamination));
}

#[laravel::test]
async fn guests_cannot_access_clinical_or_patient_routes() {
    let app = app::create();

    app.get("/patients").await.assert_redirect();
    app.get("/registrations").await.assert_redirect();
    app.get("/clinical/queue").await.assert_redirect();
    app.get("/treatments/orders").await.assert_redirect();
}

#[laravel::test]
async fn finalized_visit_can_be_updated_before_payment_and_locks_after_payment() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (doctor, visit, treatment, product) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let treatment = Treatment::query()
                .filter(Treatment::company_id.eq(branch.company_id) & Treatment::is_active.eq(true))
                .first()
                .await?
                .unwrap();
            let product = Product::query().filter(Product::sku.eq("CR-0001")).first().await?.unwrap();
            let warehouse = Warehouse::query()
                .filter(Warehouse::branch_id.eq(branch.id) & Warehouse::is_active.eq(true))
                .first()
                .await?
                .unwrap();
            laravel::model::create!(ProductStock {
                warehouse_id: warehouse.id,
                product_id: product.id,
                on_hand_qty: 20,
            })
            .await?;

            let mut visit = register_visit(RegisterVisitInput {
                company_id: branch.company_id,
                branch,
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Update Final".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            laravel::model::update!(visit { status: "in_examination" }).await?;
            Ok((doctor, visit, treatment, product))
        })
        .await?;

    let clinical_url = format!("/clinical/visits/{}", visit.id);

    // 1. Finalize initial examination with 1 treatment + 1 qty of product.
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Keluhan awal",
            "subjective": "Subjektif awal",
            "objective": "Objektif awal",
            "assessment_diagnosis": "Acne vulgaris",
            "plan": "Facial + Krim",
            "treatments": [{"treatment_id": treatment.id, "qty": 1}],
            "prescriptions": [{
                "product_id": product.id,
                "product_name": product.name,
                "qty": 1,
                "dosage_instruction": "2x1 oles",
                "frequency": "2x1",
                "route": "Topikal",
                "duration_days": 7
            }],
            "finalize": true
        }))
        .await
        .assert_redirect();

    // Verify page says can_edit_finalized = true before payment.
    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("can_edit_finalized", true);

    // 2. Doctor updates finalized record BEFORE payment (qty 1 -> 2, updated diagnosis).
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Keluhan revisi",
            "subjective": "Subjektif revisi",
            "objective": "Objektif revisi",
            "assessment_diagnosis": "Acne vulgaris revisi",
            "plan": "Facial + Krim 2x",
            "treatments": [{"treatment_id": treatment.id, "qty": 2}],
            "prescriptions": [{
                "product_id": product.id,
                "product_name": product.name,
                "qty": 2,
                "dosage_instruction": "2x1 oles",
                "frequency": "2x1",
                "route": "Topikal",
                "duration_days": 14
            }],
            "finalize": true
        }))
        .await
        .assert_redirect();

    let expected_total =
        treatment.base_price.clone() * Decimal::from(2) + product.sell_price.clone() * Decimal::from(2);
    app.scope(async || -> laravel::Result<()> {
        let invoices = Invoice::query().filter(Invoice::visit_id.eq(visit.id)).get().await?;
        assert_eq!(invoices.len(), 1);
        assert_eq!(invoices[0].grand_total, expected_total);

        let mr_diag: String = laravel::db::query!(
            "SELECT assessment_diagnosis FROM medical_records WHERE visit_id = {visit.id}"
        )
        .scalar()
        .await?
        .unwrap();
        assert_eq!(mr_diag, "Acne vulgaris revisi");

        // Simulate payment -> should now lock the finalized record.
        let inv_id = invoices[0].id;
        laravel::db::query!("UPDATE invoices SET status = 'paid', paid_amount = grand_total WHERE id = {inv_id}")
            .update()
            .await?;
        Ok(())
    })
    .await?;

    // 3. Verify page reports locked and POST returns 409 after payment.
    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("can_edit_finalized", false);

    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Keluhan setelah bayar",
            "subjective": "Subjektif",
            "objective": "Objektif",
            "assessment_diagnosis": "Acne",
            "plan": "Plan",
            "finalize": true
        }))
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn registration_can_seed_initial_draft_soap_vitals_diagnosis_for_doctor_to_edit() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (receptionist, doctor) = app
        .scope(async || -> laravel::Result<_> {
            let receptionist = User::query()
                .filter(User::username.eq("resepsionis.cerme"))
                .first()
                .await?
                .unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            Ok((receptionist, doctor))
        })
        .await?;

    // 1. Invalid vital signs at registration are rejected with 422 and create no visit.
    app.post("/registrations")
        .acting_as(&receptionist)
        .json(json!({
            "new_patient_name": "Pasien Vital Salah",
            "purpose": "doctor",
            "poli_name": "Poli Dokter Kecantikan",
            "source": "offline",
            "consultant_id": doctor.id,
            "heart_rate": 999
        }))
        .await
        .assert_status(422);
    app.assert_database_missing("patients", json!({ "name": "Pasien Vital Salah" }))
        .await;

    // 2. Receptionist registers visit with initial SOAP, vitals, and diagnosis.
    app.post("/registrations")
        .acting_as(&receptionist)
        .json(json!({
            "new_patient_name": "Pasien SOAP Awal",
            "new_patient_phone": "081234567890",
            "purpose": "doctor",
            "poli_name": "Poli Dokter Kecantikan",
            "source": "offline",
            "consultant_id": doctor.id,
            "chief_complaint": "Komedo di hidung",
            "subjective": "Muncul 1 minggu terakhir",
            "blood_pressure": "120/80",
            "heart_rate": 76,
            "temperature_c": "36.5",
            "weight_kg": "55",
            "height_cm": "160",
            "objective": "Komedo terbuka di area T-zone",
            "icd10_code": "L70.0",
            "assessment_diagnosis": "Acne ringan",
            "plan": "Rekomendasi facial"
        }))
        .await
        .assert_redirect();

    let visit_id: laravel::str::Uuid = app
        .scope(async || {
            laravel::db::query!(
                "SELECT v.id FROM visits v JOIN patients p ON p.id = v.patient_id WHERE p.name = 'Pasien SOAP Awal'"
            )
            .scalar()
            .await
        })
        .await?
        .unwrap();

    let clinical_url = format!("/clinical/visits/{visit_id}");
    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("record.status", "draft")
        .equals("record.chief_complaint", "Komedo di hidung")
        .equals("record.blood_pressure", "120/80")
        .equals("record.assessment_diagnosis", "Acne ringan");

    // 3. Doctor calls the patient, edits SOAP & diagnosis, and finalizes.
    app.post(format!("/registrations/{visit_id}/call"))
        .acting_as(&doctor)
        .await
        .assert_redirect();

    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Komedo dan papul ringan",
            "subjective": "Muncul 1 minggu terakhir, kulit berminyak",
            "blood_pressure": "118/78",
            "heart_rate": 74,
            "objective": "Komedo dan 2 papul di dahi",
            "assessment_diagnosis": "Acne vulgaris grade 1",
            "plan": "Facial + sunscreen",
            "finalize": true
        }))
        .await
        .assert_redirect();

    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("record.status", "finalized")
        .equals("record.assessment_diagnosis", "Acne vulgaris grade 1");

    Ok(())
}

#[laravel::test]
async fn treatment_with_stock_deducts_consumables_on_completion_and_rejects_shortage() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, doctor, product, branch, warehouse) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let product = Product::query().filter(Product::sku.eq("CR-0001")).first().await?.unwrap();
            let warehouse = Warehouse::query()
                .filter(Warehouse::branch_id.eq(branch.id) & Warehouse::is_active.eq(true))
                .first()
                .await?
                .unwrap();
            laravel::db::query!(
                "DELETE FROM product_stocks
                 WHERE product_id = {product.id}
                   AND warehouse_id IN (SELECT id FROM warehouses WHERE branch_id = {branch.id})"
            )
            .update()
            .await?;
            laravel::model::create!(ProductStock {
                warehouse_id: warehouse.id,
                product_id: product.id,
                on_hand_qty: 3,
            })
            .await?;
            Ok((admin, doctor, product, branch, warehouse))
        })
        .await?;

    // 1. Create a stock-consuming treatment (2 pcs of CR-0001 per 1x treatment) via /treatments/master.
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({
            "code": "TRT-STK-01",
            "name": "Facial Serum Konsumtif",
            "service_type": "facial",
            "base_price": 250000,
            "duration_minutes": 45,
            "requires_doctor": false,
            "uses_stock": true,
            "consumables": [{"product_id": product.id, "qty": 2}]
        }))
        .await
        .assert_redirect();

    // Also create a non-stock treatment.
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({
            "code": "TRT-NON-01",
            "name": "Konsultasi Non Stok",
            "service_type": "consultation",
            "base_price": 100000,
            "duration_minutes": 15,
            "requires_doctor": true,
            "uses_stock": false
        }))
        .await
        .assert_redirect();

    let (stock_trt, non_stock_trt, visit) = app
        .scope(async || -> laravel::Result<_> {
            let stock_trt = Treatment::query()
                .filter(Treatment::code.eq("TRT-STK-01"))
                .first()
                .await?
                .unwrap();
            let non_stock_trt = Treatment::query()
                .filter(Treatment::code.eq("TRT-NON-01"))
                .first()
                .await?
                .unwrap();
            let mut visit = register_visit(RegisterVisitInput {
                company_id: branch.company_id,
                branch: branch.clone(),
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Uji Stok Tindakan".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            laravel::model::update!(visit { status: "in_examination" }).await?;
            Ok((stock_trt, non_stock_trt, visit))
        })
        .await?;

    // 2. Finalize consultation ordering qty=2 of TRT-STK-01 (needs 4 pcs, branch has 3).
    app.post(format!("/clinical/visits/{}", visit.id))
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Kusam",
            "subjective": "Ingin facial",
            "objective": "Kulit kering",
            "assessment_diagnosis": "Dry skin",
            "plan": "Facial serum",
            "treatments": [
                {"treatment_id": stock_trt.id, "qty": 2},
                {"treatment_id": non_stock_trt.id, "qty": 1}
            ],
            "finalize": true
        }))
        .await
        .assert_redirect();

    let order_id: laravel::str::Uuid = app
        .scope(async || {
            laravel::db::query!("SELECT id FROM treatment_orders WHERE visit_id = {visit.id} LIMIT 1")
                .scalar()
                .await
        })
        .await?
        .unwrap();

    app.post(format!("/treatments/orders/{order_id}/start"))
        .acting_as(&doctor)
        .json(json!({ "executor_id": doctor.id }))
        .await
        .assert_redirect();

    // Shortage (needs 4, has 3) must fail with 422 without deducting stock.
    app.post(format!("/treatments/orders/{order_id}/complete"))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_status(422);

    // Replenish stock to 10 (simulating stock-in) -> completion succeeds and deducts 4 -> 6.
    app.scope(async || {
        laravel::db::query!(
            "UPDATE product_stocks SET on_hand_qty = 10 WHERE warehouse_id = {warehouse.id} AND product_id = {product.id}"
        )
        .update()
        .await
    })
    .await?;

    app.post(format!("/treatments/orders/{order_id}/complete"))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();

    app.assert_database_has(
        "product_stocks",
        json!({ "warehouse_id": warehouse.id, "product_id": product.id, "on_hand_qty": 6 }),
    )
    .await;
    app.assert_database_has(
        "stock_movements",
        json!({ "reference_type": "treatment_order", "reference_id": order_id, "qty_delta": -4 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn treatment_self_stock_tracks_stock_in_and_deducts_on_completion() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, doctor, branch) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            Ok((admin, doctor, branch))
        })
        .await?;

    // 1. Create treatment with its own branch stock (`stock_mode: "self"`, initial_stock_qty: 1).
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({
            "code": "TRT-SELF-01",
            "name": "Injeksi Booster Mandiri",
            "service_type": "injection",
            "base_price": 500000,
            "duration_minutes": 30,
            "requires_doctor": true,
            "stock_mode": "self",
            "initial_stock_qty": 1
        }))
        .await
        .assert_redirect();

    let (self_trt, visit) = app
        .scope(async || -> laravel::Result<_> {
            let self_trt = Treatment::query()
                .filter(Treatment::code.eq("TRT-SELF-01"))
                .first()
                .await?
                .unwrap();
            let mut visit = register_visit(RegisterVisitInput {
                company_id: branch.company_id,
                branch: branch.clone(),
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Stok Mandiri".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            laravel::model::update!(visit { status: "in_examination" }).await?;
            Ok((self_trt, visit))
        })
        .await?;

    // 2. Doctor orders qty=2 of TRT-SELF-01 (needs 2, branch has 1).
    app.post(format!("/clinical/visits/{}", visit.id))
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Kulit lelah",
            "subjective": "Butuh booster",
            "objective": "Kusam",
            "assessment_diagnosis": "Skin fatigue",
            "plan": "Injeksi booster 2x",
            "treatments": [{"treatment_id": self_trt.id, "qty": 2}],
            "finalize": true
        }))
        .await
        .assert_redirect();

    let order_id: laravel::str::Uuid = app
        .scope(async || {
            laravel::db::query!("SELECT id FROM treatment_orders WHERE visit_id = {visit.id} LIMIT 1")
                .scalar()
                .await
        })
        .await?
        .unwrap();

    app.post(format!("/treatments/orders/{order_id}/start"))
        .acting_as(&doctor)
        .json(json!({ "executor_id": doctor.id }))
        .await
        .assert_redirect();

    // Completion with shortage (1 < 2) must reject 422.
    app.post(format!("/treatments/orders/{order_id}/complete"))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_status(422);

    // 3. Add +5 stock_in via /treatments/master/{id}/stock -> total becomes 6.
    app.post(format!("/treatments/master/{}/stock", self_trt.id))
        .acting_as(&admin)
        .json(json!({ "direction": "in", "qty": 5, "notes": "Stok masuk ampul" }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "treatment_stocks",
        json!({ "treatment_id": self_trt.id, "branch_id": branch.id, "qty": 6 }),
    )
    .await;

    // 4. Complete order -> deducts 2 (6 -> 4) and logs stock_out in treatment_stock_movements.
    app.post(format!("/treatments/orders/{order_id}/complete"))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();

    app.assert_database_has(
        "treatment_stocks",
        json!({ "treatment_id": self_trt.id, "branch_id": branch.id, "qty": 4 }),
    )
    .await;
    app.assert_database_has(
        "treatment_stock_movements",
        json!({ "reference_type": "treatment_order", "reference_id": order_id, "qty_delta": -2 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn per_employee_and_override_commissions_flow_into_reports() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, doctor, doctor_emp_id, consult_trt, facial_trt, branch) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let doc_uid = doctor.id;
            let doctor_emp_id: laravel::str::Uuid = match laravel::db::query!(
                "SELECT id FROM employees WHERE user_id = {doc_uid} AND deleted_at IS NULL LIMIT 1"
            )
            .scalar()
            .await?
            {
                Some(id) => id,
                None => {
                    laravel::model::create!(app::models::Employee {
                        company_id: branch.company_id,
                        branch_id: branch.id,
                        user_id: Some(doc_uid),
                        employee_code: "DOC-COMM-01",
                        name: doctor.name.clone(),
                        is_active: true,
                    })
                    .await?
                    .id
                }
            };

            let consult_trt = laravel::model::create!(Treatment {
                company_id: branch.company_id,
                code: "TRT-KONS-COMM",
                name: "Konsultasi Komisi Khusus",
                service_type: "consultation",
                base_price: Decimal::from(100_000),
                commission_rate: Decimal::from(5),
                recommendation_rate: Decimal::from(0),
                duration_minutes: 20,
                requires_doctor: true,
                is_active: true,
            })
            .await?;
            let facial_trt = laravel::model::create!(Treatment {
                company_id: branch.company_id,
                code: "TRT-FAC-COMM",
                name: "Facial Komisi Khusus",
                service_type: "facial",
                base_price: Decimal::from(200_000),
                commission_rate: Decimal::from(5),
                recommendation_rate: Decimal::from(0),
                duration_minutes: 45,
                requires_doctor: false,
                is_active: true,
            })
            .await?;

            Ok((admin, doctor, doctor_emp_id, consult_trt, facial_trt, branch))
        })
        .await?;

    // 1. Configure doctor's individual commission: 30% consultation, 10% treatment, 20% override on facial_trt.
    app.post(format!("/hr/employees/{doctor_emp_id}/update"))
        .acting_as(&admin)
        .json(json!({
            "name": doctor.name,
            "branch_id": branch.id,
            "is_active": true,
            "consultation_commission_rate": 30.0,
            "treatment_commission_rate": 10.0,
            "treatment_commissions": [
                { "treatment_id": facial_trt.id, "commission_rate": 20.0 }
            ]
        }))
        .await
        .assert_redirect();

    // 2. Register and examine a visit ordering both treatments, then complete.
    let visit = app
        .scope(async || -> laravel::Result<_> {
            let mut visit = register_visit(RegisterVisitInput {
                company_id: branch.company_id,
                branch: branch.clone(),
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Uji Komisi SDM".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            laravel::model::update!(visit { status: "in_examination" }).await?;
            Ok(visit)
        })
        .await?;

    app.post(format!("/clinical/visits/{}", visit.id))
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Konsul + Facial",
            "subjective": "Ingin perawatan",
            "objective": "Normal",
            "assessment_diagnosis": "Perawatan rutin",
            "plan": "Konsultasi dan facial",
            "treatments": [
                {"treatment_id": consult_trt.id, "qty": 1},
                {"treatment_id": facial_trt.id, "qty": 1}
            ],
            "finalize": true
        }))
        .await
        .assert_redirect();

    let order_id: laravel::str::Uuid = app
        .scope(async || {
            laravel::db::query!("SELECT id FROM treatment_orders WHERE visit_id = {visit.id} LIMIT 1")
                .scalar()
                .await
        })
        .await?
        .unwrap();

    app.post(format!("/treatments/orders/{order_id}/start"))
        .acting_as(&doctor)
        .json(json!({ "executor_id": doctor.id }))
        .await
        .assert_redirect();

    app.post(format!("/treatments/orders/{order_id}/complete"))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();

    // Expected commission: 30% of 100,000 (30,000) + 20% of 200,000 (40,000) = 70,000 on 300,000 base.
    app.assert_database_has(
        "commissions",
        json!({
            "source_type": "treatment_order",
            "source_id": order_id,
            "employee_user_id": doctor.id,
            "base_amount": "300000.00",
            "commission_amount": "70000.00"
        }),
    )
    .await;

    // 3. Verify it renders in /reports/treatments.
    app.get("/reports/treatments")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("rows.0.commissionAmount", 70000.0);

    Ok(())
}
