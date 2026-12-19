use app::actions::clinical::{
    ExaminationInput, PrescriptionLine, RegisterVisitInput, TreatmentOrderLine, register_visit, save_examination,
};
use app::actions::inventory::{approve_stock_opname, dispatch_stock_transfer, receive_stock_transfer};
use app::actions::pharmacy_pos::{
    DirectSaleInput, DirectSaleLine, ProcessPaymentInput, create_direct_pharmacy_sale, handover_pharmacy_order,
    process_invoice_payment,
};
use app::actions::pos::open_cashier_session;
use app::models::{
    Branch, Invoice, MedicalRecord, PharmacyOrder, Product, ProductStock, StockOpname, StockOpnameItem, StockTransfer,
    StockTransferItem, Treatment, User, Warehouse,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::{InteractsWithDatabase, MakesHttpRequests};

#[laravel::test]
async fn uat_bp01_and_bp02_clinical_to_pharmacy_handover_after_payment() {
    use serde_json::json;
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || {
        let branch = Branch::query()
            .filter(Branch::code.eq("01"))
            .first()
            .await
            .unwrap()
            .expect("Cerme branch should exist");

        let doctor = User::query()
            .filter(User::username.eq("dokter.cerme"))
            .first()
            .await
            .unwrap()
            .expect("doctor dev user should exist");

        let pharmacist = User::query()
            .filter(User::username.eq("apotek.cerme"))
            .first()
            .await
            .unwrap()
            .expect("pharmacist dev user should exist");

        let cashier = User::query()
            .filter(User::username.eq("kasir.cerme"))
            .first()
            .await
            .unwrap()
            .expect("cashier dev user should exist");

        let treatment = Treatment::query()
            .first()
            .await
            .unwrap()
            .expect("seeded treatment should exist");

        let sunscreen = Product::query()
            .filter(Product::sku.eq("CR-0001"))
            .first()
            .await
            .unwrap()
            .expect("seeded sunscreen product should exist");
        let sunscreen_price = sunscreen.sell_price.clone();

        // BP-01: Register visit -> Doctor examine -> Order treatment + prescription
        let visit = register_visit(RegisterVisitInput {
            company_id: branch.company_id,
            branch: branch.clone(),
            actor_id: doctor.id,
            patient_id: None,
            new_patient_name: Some("Siti Uji Coba".to_string()),
            new_patient_phone: Some("081200001111".to_string()),
            new_patient_gender: Some("Perempuan".to_string()),
            purpose: "doctor".to_string(),
            poli_name: Some("Poli Dokter Kecantikan".to_string()),
            source: "offline".to_string(),
            consultant_id: Some(doctor.id),
            appointment_id: None,
        })
        .await
        .expect("visit registration should succeed");
        app::actions::registrations::call_patient_visit(visit.id, doctor.id)
            .await
            .expect("call visit should succeed");
        let visit = app::models::Visit::find_or_fail(visit.id)
            .await
            .expect("reload visit should succeed");

        let record = save_examination(ExaminationInput {
            visit: visit.clone(),
            branch_code: branch.code.clone(),
            doctor_id: doctor.id,
            chief_complaint: Some("Jerawat ringan".to_string()),
            medical_history: None,
            subjective: Some("Keluhan jerawat ringan".to_string()),
            blood_pressure: Some("120/80 mmHg".to_string()),
            heart_rate: Some(78),
            temperature_c: None,
            weight_kg: None,
            height_cm: None,
            objective: Some("Komedo terbuka".to_string()),
            fitzpatrick_type: Some("Type IV".to_string()),
            skin_type: Some("Berminyak".to_string()),
            skin_problems: Some("Komedo terbuka".to_string()),
            skin_condition: Some("Berminyak".to_string()),
            icd10_code: Some("L70.0 - Acne vulgaris".to_string()),
            assessment_diagnosis: Some("Acne vulgaris ringan".to_string()),
            differential_diagnosis: None,
            contraindications: None,
            plan: Some("Facial + krim malam".to_string()),
            follow_up_date: None,
            clinical_notes: None,
            prescription_notes: None,
            treatments: vec![TreatmentOrderLine {
                treatment_id: treatment.id,
                qty: 1,
                instructions: None,
            }],
            prescriptions: vec![PrescriptionLine {
                product_id: Some(sunscreen.id),
                product_name: sunscreen.name.clone(),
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
        .await
        .expect("examination finalization should succeed");

        assert_eq!(record.status, "finalized");
        let saved_rec = MedicalRecord::query()
            .filter(MedicalRecord::id.eq(record.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(saved_rec.status, "finalized");

        let treatment_price = treatment.base_price.to_string().parse::<f64>().unwrap();
        let prescription_price = sunscreen_price.to_string().parse::<f64>().unwrap();
        let visit_total = treatment_price + prescription_price;
        app.get(format!("/clinical/visits/{}", visit.id))
            .acting_as(&doctor)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("existing_treatments.0.treatmentName", &treatment.name)
            .equals("existing_treatments.0.status", "ordered")
            .equals("billing.invoiceTotal", visit_total)
            .equals("billing.billedPrescriptionTotal", prescription_price)
            .equals("billing.billedTreatmentTotal", treatment_price)
            .equals("billing.unbilledTreatmentTotal", 0.0)
            .equals("billing.unbilledTreatmentCount", 0)
            .equals("patient_history.0.treatments.0", format!("{} (1x)", treatment.name));

        app.get("/clinical/history?tab=prescriptions")
            .acting_as(&doctor)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("prescriptions.0.visitId", visit.id.to_string());

        open_cashier_session(branch.id, cashier.id, Decimal::from(0))
            .await
            .unwrap();
        let visit_invoice = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        app.get("/pos")
            .acting_as(&cashier)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("invoices.0.grandTotal", visit_total)
            .equals("invoices.0.remainingAmount", visit_total)
            .equals("invoices.0.visitBilling.billedPrescriptionTotal", prescription_price)
            .equals("invoices.0.visitBilling.unbilledTreatmentTotal", 0.0)
            .equals("invoices.0.itemsEditable", false)
            .equals("invoices.0.pharmacyOrders.0.editable", true)
            .has_count("invoices.0.items", 2)
            .has_count("invoices.0.relatedInvoiceItems", 0)
            .equals("invoices.0.items.0.description", &treatment.name)
            .has_count("invoices.0.visitTreatments", 0);
        let pending_item = laravel::db::query!(
            "SELECT i.id FROM treatment_order_items i JOIN treatment_orders o ON o.id = i.treatment_order_id
             WHERE o.visit_id = {visit.id}"
        )
        .scalar::<laravel::str::Uuid>()
        .await
        .unwrap()
        .unwrap();
        let revise_line_url = format!("/pos/invoices/{}/items", visit_invoice.id);
        app.post(&revise_line_url)
            .acting_as(&cashier)
            .json(json!({
                "pending_treatment_id": pending_item, "qty": 2, "unit_price": treatment_price.to_string(),
            }))
            .await
            .assert_forbidden();
        app.assert_database_has("treatment_order_items", json!({ "id": pending_item, "qty": 1 }))
            .await;
        let prescription_order = PharmacyOrder::query()
            .filter(PharmacyOrder::visit_id.eq(visit.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        let order_edit = format!(
            "/pos/invoices/{}/pharmacy-orders/{}",
            visit_invoice.id, prescription_order.id
        );
        laravel::db::query!("UPDATE products SET requires_prescription = TRUE WHERE id = {sunscreen.id}")
            .update()
            .await
            .unwrap();
        let revised_catalog = json!({
            "items": [{ "product_id": sunscreen.id, "qty": 2, "unit_price": "75000" }]
        });
        app.post(&order_edit)
            .acting_as(&cashier)
            .json(revised_catalog.clone())
            .await
            .assert_forbidden();
        laravel::db::query!("UPDATE products SET requires_prescription = FALSE WHERE id = {sunscreen.id}")
            .update()
            .await
            .unwrap();
        app.post(&order_edit)
            .acting_as(&pharmacist)
            .json(revised_catalog.clone())
            .await
            .assert_redirect();
        app.assert_database_has(
            "pharmacy_order_items",
            json!({
                "pharmacy_order_id": prescription_order.id, "product_id": sunscreen.id, "qty": 2,
            }),
        )
        .await;
        laravel::db::query!("UPDATE products SET requires_prescription = TRUE WHERE id = {sunscreen.id}")
            .update()
            .await
            .unwrap();
        app.post(&order_edit)
            .acting_as(&pharmacist)
            .json(json!({
                "items": [{ "product_id": sunscreen.id, "qty": 1, "unit_price": "150000" }]
            }))
            .await
            .assert_redirect();
        app.assert_database_has(
            "pharmacy_order_items",
            json!({ "pharmacy_order_id": prescription_order.id, "product_id": sunscreen.id, "qty": 1 }),
        )
        .await;
        app.assert_database_has(
            "prescription_items",
            json!({ "prescription_id": prescription_order.prescription_id, "product_id": sunscreen.id, "qty": 1 }),
        )
        .await;
        laravel::db::query!("UPDATE products SET requires_prescription = FALSE WHERE id = {sunscreen.id}")
            .update()
            .await
            .unwrap();
        let include_treatments = format!("/pos/invoices/{}/visit-treatments", visit_invoice.id);
        app.post(&include_treatments)
            .acting_as(&doctor)
            .await
            .assert_forbidden();
        app.post(&include_treatments)
            .acting_as(&cashier)
            .header("Accept", "application/json")
            .header("Referer", "http://localhost/pharmacy/orders")
            .await
            .assert_ok()
            .assert_json_path("invoiceId", visit_invoice.id.to_string());
        app.post(&include_treatments)
            .acting_as(&cashier)
            .await
            .assert_redirect();
        app.get("/pos?status=issued")
            .acting_as(&cashier)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("invoices", 1)
            .equals("invoices.0.grandTotal", visit_total)
            .equals("invoices.0.remainingAmount", visit_total)
            .equals("invoices.0.visitBilling.invoiceTotal", visit_total)
            .equals("invoices.0.visitBilling.unbilledTreatmentTotal", 0.0)
            .has_count("invoices.0.visitTreatments", 0)
            .has_count("invoices.0.items", 2)
            .has_count("invoices.0.relatedInvoiceItems", 0);

        app.post(format!(
            "/pharmacy/orders/{}/ingredient-approval",
            prescription_order.id
        ))
        .acting_as(&pharmacist)
        .await
        .assert_redirect();
        let updated_invoice = Invoice::find_or_fail(visit_invoice.id).await.unwrap();
        process_invoice_payment(ProcessPaymentInput {
            invoice_id: updated_invoice.id,
            branch_id: branch.id,
            cashier_id: cashier.id,
            payment_method: "qris".into(),
            amount: updated_invoice.grand_total,
            cash_received: None,
            reference_no: Some("QRIS-E2E-001".into()),
            idempotency_key: "uat-bp01-combined-visit".into(),
            deposit_id: None,
        })
        .await
        .unwrap();
        app.post(&include_treatments)
            .acting_as(&cashier)
            .await
            .assert_status(409);
        app.post(&order_edit)
            .acting_as(&pharmacist)
            .json(revised_catalog)
            .await
            .assert_status(409);
        handover_pharmacy_order(prescription_order.id, branch.id, pharmacist.id, None)
            .await
            .unwrap();
        let pending_visit = app::models::Visit::find_or_fail(visit.id).await.unwrap();
        assert_eq!(pending_visit.status, "examined", "payment does not complete treatment");

        let treatment_order = app::models::TreatmentOrder::query()
            .filter(app::models::TreatmentOrder::visit_id.eq(visit.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        app.assert_database_missing(
            "commissions",
            json!({ "source_type": "treatment_order", "source_id": treatment_order.id }),
        )
        .await;
        app::actions::treatments::complete_treatment_order(treatment_order.clone(), doctor.id, None, None)
            .await
            .unwrap();
        assert!(
            app::actions::treatments::complete_treatment_order(treatment_order.clone(), doctor.id, None, None)
                .await
                .is_err()
        );
        app.assert_database_has(
            "commissions",
            json!({
                "source_type": "treatment_order", "source_id": treatment_order.id, "status": "earned",
            }),
        )
        .await;
        let visit_invoices = Invoice::query()
            .filter(Invoice::visit_id.eq(visit.id))
            .get()
            .await
            .unwrap();
        assert_eq!(
            visit_invoices.len(),
            1,
            "treatment completion must not bill a paid line twice"
        );
        let completed_visit = app::models::Visit::find_or_fail(visit.id).await.unwrap();
        assert_eq!(completed_visit.status, "completed");
        app.get(format!("/clinical/visits/{}", visit.id))
            .acting_as(&doctor)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("billing.invoiceTotal", visit_total)
            .equals("billing.billedPrescriptionTotal", prescription_price)
            .equals("billing.billedTreatmentTotal", treatment_price)
            .equals("billing.unbilledTreatmentTotal", 0.0)
            .equals("billing.unbilledTreatmentCount", 0);

        // BP-02: Direct pharmacy sale -> Handover blocked before payment -> Idempotent payment -> Handover succeeds
        let (order, invoice) = create_direct_pharmacy_sale(DirectSaleInput {
            branch: branch.clone(),
            pharmacist_id: pharmacist.id,
            patient_id: Some(visit.patient_id),
            recommended_by_employee_id: None,
            customer_name: "Siti Uji Coba".to_string(),
            customer_phone: "081200001111".to_string(),
            items: vec![DirectSaleLine {
                product_id: Some(sunscreen.id),
                product_name: "Hydra Whitening Sunscreen".to_string(),
                qty: 1,
            }],
        })
        .await
        .expect("direct pharmacy sale should create order and invoice");
        let additional_product = Product::query()
            .filter(Product::sku.eq("SB-0001"))
            .first()
            .await
            .unwrap()
            .unwrap();
        app.post(format!("/pos/invoices/{}/items", invoice.id))
            .acting_as(&cashier)
            .json(json!({ "product_id": additional_product.id, "qty": 1, "unit_price": "25000" }))
            .await
            .assert_redirect();
        app.post(format!("/pos/invoices/{}/items", invoice.id))
            .acting_as(&cashier)
            .json(json!({ "product_id": additional_product.id, "qty": 1 }))
            .await
            .assert_redirect();
        app.assert_database_has(
            "invoice_items",
            json!({
                "invoice_id": invoice.id, "source_id": additional_product.id, "item_type": "product",
                "unit_price": additional_product.sell_price, "qty": 2,
            }),
        )
        .await;
        let amount_to_pay = sunscreen_price.clone() + additional_product.sell_price.clone() * Decimal::from(2);

        // UAT-06: Handover BEFORE payment must fail
        let unpaid_handover = handover_pharmacy_order(order.id, branch.id, pharmacist.id, None).await;
        assert!(unpaid_handover.is_err(), "handover must be rejected before payment");

        // UAT-10: Idempotent payment confirmation
        let idemp = "uat-pay-001".to_string();
        let pay1 = process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: branch.id,
            cashier_id: cashier.id,
            payment_method: "qris".to_string(),
            amount: amount_to_pay.clone(),
            cash_received: None,
            reference_no: Some("QRIS-123".to_string()),
            idempotency_key: idemp.clone(),
            deposit_id: None,
        })
        .await
        .expect("first payment should succeed");

        let pay2 = process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: branch.id,
            cashier_id: cashier.id,
            payment_method: "qris".to_string(),
            amount: amount_to_pay,
            cash_received: None,
            reference_no: Some("QRIS-123".to_string()),
            idempotency_key: idemp,
            deposit_id: None,
        })
        .await
        .expect("duplicate idempotent payment should return existing payment");

        assert_eq!(pay1.id, pay2.id);

        let paid_invoice = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(paid_invoice.status, "paid");

        // UAT-07: Handover AFTER payment succeeds
        let handover = handover_pharmacy_order(order.id, branch.id, pharmacist.id, None)
            .await
            .expect("handover should succeed after paid invoice");
        assert_eq!(handover.pharmacy_order_id, order.id);

        let updated_order = PharmacyOrder::query()
            .filter(PharmacyOrder::id.eq(order.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(updated_order.handover_status, "handed_over");
    })
    .await;
}

#[laravel::test]
async fn uat_bp03_stock_transfer_in_transit_and_maker_checker_opname() {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || {
        let src_wh = Warehouse::query()
            .filter(Warehouse::code.eq("WH-APK-01"))
            .first()
            .await
            .unwrap()
            .unwrap();
        let dst_wh = Warehouse::query()
            .filter(Warehouse::code.eq("WH-APK-02"))
            .first()
            .await
            .unwrap()
            .unwrap();
        let product = Product::query()
            .filter(Product::sku.eq("CR-0001"))
            .first()
            .await
            .unwrap()
            .unwrap();

        let maker = User::query()
            .filter(User::username.eq("gudang.cerme"))
            .first()
            .await
            .unwrap()
            .unwrap();
        let checker = User::query()
            .filter(User::username.eq("admin.cerme"))
            .first()
            .await
            .unwrap()
            .unwrap();

        // UAT-13: Transfer 5 units from Cerme Apotik (25 -> 20) to Duduk Sampeyan (0 -> 5 in_transit -> 5 on_hand)
        let transfer = create!(StockTransfer {
            source_warehouse_id: src_wh.id,
            destination_warehouse_id: dst_wh.id,
            document_number: "00001/01/BKB/XII/2026",
            status: "approved",
            created_by: maker.id,
        })
        .await
        .unwrap();

        create!(StockTransferItem {
            stock_transfer_id: transfer.id,
            product_id: product.id,
            qty_sent: 5,
        })
        .await
        .unwrap();

        dispatch_stock_transfer(transfer.id, maker.id)
            .await
            .expect("dispatch should succeed");

        let src_after_dispatch = ProductStock::query()
            .filter(ProductStock::warehouse_id.eq(src_wh.id) & ProductStock::product_id.eq(product.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        let dst_after_dispatch = ProductStock::query()
            .filter(ProductStock::warehouse_id.eq(dst_wh.id) & ProductStock::product_id.eq(product.id))
            .first()
            .await
            .unwrap()
            .unwrap();

        assert_eq!(src_after_dispatch.on_hand_qty, 20);
        assert_eq!(dst_after_dispatch.on_hand_qty, 0);
        assert_eq!(dst_after_dispatch.in_transit_qty, 5);

        receive_stock_transfer(transfer.id, checker.id)
            .await
            .expect("receive should succeed");

        let dst_after_receive = ProductStock::query()
            .filter(ProductStock::warehouse_id.eq(dst_wh.id) & ProductStock::product_id.eq(product.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(dst_after_receive.on_hand_qty, 5);
        assert_eq!(dst_after_receive.in_transit_qty, 0);

        // UAT-16: Maker-Checker Stock Opname
        let opname = create!(StockOpname {
            warehouse_id: src_wh.id,
            document_number: "00001/01/STO/XII/2026",
            pic_name: "Petugas Gudang",
            status: "in_review",
            created_by: maker.id,
        })
        .await
        .unwrap();

        create!(StockOpnameItem {
            stock_opname_id: opname.id,
            product_id: product.id,
            product_batch_id: None,
            system_qty: 20,
            physical_qty: 18,
            variance_qty: -2,
        })
        .await
        .unwrap();

        // Same user cannot approve own opname
        assert!(approve_stock_opname(opname.id, maker.id).await.is_err());

        // Different checker approves and adjusts stock 20 -> 18
        let done_opname = approve_stock_opname(opname.id, checker.id)
            .await
            .expect("checker approval should succeed");
        assert_eq!(done_opname.status, "done");

        let src_after_opname = ProductStock::query()
            .filter(ProductStock::warehouse_id.eq(src_wh.id) & ProductStock::product_id.eq(product.id))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(src_after_opname.on_hand_qty, 18);
    })
    .await;
}

#[laravel::test]
async fn clinical_draft_can_be_revised_and_finalization_can_retry_after_billing_failure() -> laravel::Result<()> {
    use app::models::{Prescription, TreatmentOrder, Visit};
    use app::support::business_date::{clinic_date_now, document_period};
    use app::support::document_number::{DocumentType, format_document_number};
    use serde_json::json;

    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (doctor, visit, product, treatment, blocker) = app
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
                new_patient_name: Some("Pasien Uji Draft".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            let (year, month) = document_period(clinic_date_now());
            let bill_number = format_document_number(DocumentType::PharmacyBill, &branch.code, year, month, 1);
            let blocker = create!(PharmacyOrder {
                branch_id: branch.id,
                pharmacist_id: doctor.id,
                customer_name: "Uji Konflik Nomor Apotek",
                bill_number,
                sale_type: "direct_sale",
            })
            .await?;
            Ok((doctor, visit, product, treatment, blocker))
        })
        .await?;
    let clinical_url = format!("/clinical/visits/{}", visit.id);
    app.post(format!("/registrations/{}/call", visit.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();
    let visit_id = visit.id;
    let prescription = json!([{
        "product_id": product.id,
        "product_name": product.name,
        "qty": 1,
        "dosage_instruction": "1x malam",
        "frequency": "1x sehari",
        "route": "Topikal",
        "duration_days": 7
    }]);
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(json!({
            "treatments": [{ "treatment_id": treatment.id, "qty": 1, "instructions": "Instruksi uji" }],
            "prescriptions": prescription,
        }))
        .await
        .assert_redirect();
    app.assert_database_has("treatment_orders", json!({ "visit_id": visit_id, "status": "draft" }))
        .await;
    app.assert_database_has("prescriptions", json!({ "visit_id": visit_id, "status": "draft" }))
        .await;
    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("existing_treatments.0.treatmentName", &treatment.name)
        .equals("existing_treatments.0.instructions", "Instruksi uji")
        .equals("billing.hasInvoice", false)
        .equals("existing_treatments.0.status", "draft");
    let draft_order = app
        .scope(async || {
            TreatmentOrder::query()
                .filter(TreatmentOrder::visit_id.eq(visit_id))
                .first()
                .await
        })
        .await?
        .unwrap();
    app.post(format!("/treatments/orders/{}/complete", draft_order.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_status(409);

    let final_payload = json!({
        "chief_complaint": "Keluhan jerawat",
        "objective": "Komedo ringan",
        "assessment_diagnosis": "Acne vulgaris",
        "plan": "Krim malam topikal",
        "prescriptions": prescription,
        "finalize": true
    });
    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(final_payload.clone())
        .await
        .assert_status(500);
    app.assert_database_has("medical_records", json!({ "visit_id": visit_id, "status": "draft" }))
        .await;
    app.assert_database_missing("invoices", json!({ "visit_id": visit_id }))
        .await;
    app.assert_database_has("treatment_orders", json!({ "id": draft_order.id, "status": "draft" }))
        .await;
    let blocker_id = blocker.id;
    app.scope(async || {
        laravel::db::query!("DELETE FROM pharmacy_orders WHERE id = {blocker_id}")
            .update()
            .await
    })
    .await?;

    app.post(&clinical_url)
        .acting_as(&doctor)
        .json(final_payload)
        .await
        .assert_redirect();
    app.assert_database_has(
        "treatment_orders",
        json!({ "id": draft_order.id, "status": "cancelled" }),
    )
    .await;
    app.assert_database_has(
        "medical_records",
        json!({ "visit_id": visit_id, "status": "finalized" }),
    )
    .await;
    app.get(&clinical_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("existing_treatments", 0)
        .has_count("patient_history.0.treatments", 0);
    app.scope(async || -> laravel::Result<()> {
        let invoices = Invoice::query().filter(Invoice::visit_id.eq(visit_id)).get().await?;
        assert_eq!(invoices.len(), 1);
        assert_eq!(invoices[0].grand_total, product.sell_price);
        let prescriptions = Prescription::query()
            .filter(Prescription::visit_id.eq(visit_id))
            .get()
            .await?;
        assert_eq!(prescriptions.len(), 1);
        assert_eq!(prescriptions[0].status, "submitted");
        let visit = Visit::query().filter(Visit::id.eq(visit_id)).first().await?.unwrap();
        assert_eq!(visit.status, "examined");
        let label = "resep final tanpa order apotek atau tagihan lengkap";
        assert!(
            !app::console::db_verify::consistency_problems()
                .await?
                .iter()
                .any(|problem| problem.starts_with(label))
        );
        laravel::db::query!("UPDATE pharmacy_orders SET prescription_id = NULL WHERE visit_id = {visit_id}")
            .update()
            .await?;
        assert!(
            app::console::db_verify::consistency_problems()
                .await?
                .contains(&format!("{label}: 1 baris"))
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn compounded_prescription_split_payment_and_handover_deduct_each_ingredient_once() -> laravel::Result<()> {
    use serde_json::json;
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (doctor, pharmacist, cashier, visit, first, second, warehouse) = app
        .scope(async || -> laravel::Result<_> {
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let pharmacist = User::query()
                .filter(User::username.eq("apotek.cerme"))
                .first()
                .await?
                .unwrap();
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let warehouse = Warehouse::query()
                .filter(Warehouse::code.eq("WH-APK-01"))
                .first()
                .await?
                .unwrap();
            let first = Product::query()
                .filter(Product::sku.eq("CR-0001"))
                .first()
                .await?
                .unwrap();
            let second = Product::query()
                .filter(Product::sku.eq("SR-0001"))
                .first()
                .await?
                .unwrap();
            open_cashier_session(branch.id, cashier.id, Decimal::from(0)).await?;
            let visit = register_visit(RegisterVisitInput {
                company_id: branch.company_id,
                branch,
                actor_id: doctor.id,
                patient_id: None,
                new_patient_name: Some("Pasien Uji Racikan".into()),
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: "doctor".into(),
                poli_name: None,
                source: "offline".into(),
                consultant_id: Some(doctor.id),
                appointment_id: None,
            })
            .await?;
            Ok((doctor, pharmacist, cashier, visit, first, second, warehouse))
        })
        .await?;
    app.post(format!("/registrations/{}/call", visit.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();
    app.post(format!("/clinical/visits/{}", visit.id))
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Keluhan flek",
            "objective": "Hiperpigmentasi ringan",
            "assessment_diagnosis": "Melasma",
            "plan": "Krim racikan malam",
            "finalize": true,
            "prescriptions": [{
                "product_name": "Racikan UAT",
                "is_compounded": true,
                "qty": 1,
                "racikan_group": "UAT",
                "dosage_instruction": "Uji sistem",
                "frequency": "1x malam",
                "route": "Topikal",
                "duration_days": 14,
                "ingredients": [
                    { "product_id": first.id, "name": first.name, "qty": "2" },
                    { "product_id": second.id, "name": second.name, "qty": "1" }
                ]
            }]
        }))
        .await
        .assert_redirect();
    let (invoice, order) = app
        .scope(async || -> laravel::Result<_> {
            let invoice = Invoice::query()
                .filter(Invoice::visit_id.eq(visit.id))
                .first()
                .await?
                .unwrap();
            let order = PharmacyOrder::query()
                .filter(PharmacyOrder::visit_id.eq(visit.id))
                .first()
                .await?
                .unwrap();
            Ok((invoice, order))
        })
        .await?;
    assert_eq!(
        invoice.grand_total,
        first.sell_price * Decimal::from(2) + second.sell_price
    );
    let pay = format!("/pos/invoices/{}/pay", invoice.id);
    let handover = format!("/pharmacy/orders/{}/handover", order.id);
    app.post(&pay)
        .acting_as(&cashier)
        .json(json!({"payment_method":"cash","amount":"100000","cash_received":"100000","idempotency_key":"rx-cash"}))
        .await
        .assert_status(409);
    app.assert_database_empty("payments").await;
    let verify = format!("/pharmacy/orders/{}/ingredient-approval", order.id);
    app.post(&verify).acting_as(&cashier).await.assert_forbidden();
    app.post(&verify).acting_as(&pharmacist).await.assert_redirect();
    for (method, amount) in [("cash", 100_000), ("qris", 385_000)] {
        app.post(&handover)
            .acting_as(&pharmacist)
            .json(json!({"received_by_name": "Pasien Uji"}))
            .await
            .assert_status(409);
        let payload = json!({"payment_method":method,"amount":amount.to_string(),"cash_received":(method=="cash").then(||amount.to_string()),"reference_no":(method=="qris").then(||"QRIS-RX-001"),"idempotency_key":format!("rx-{method}")});
        for _ in 0..2 {
            app.post(&pay)
                .acting_as(&cashier)
                .json(payload.clone())
                .await
                .assert_redirect();
        }
    }
    app.assert_database_has("invoices", json!({"id":invoice.id,"status":"paid"}))
        .await;
    app.post(&handover)
        .acting_as(&pharmacist)
        .json(json!({"received_by_name": "Pasien Uji"}))
        .await
        .assert_redirect();
    app.post(&handover)
        .acting_as(&pharmacist)
        .json(json!({"received_by_name": "Pasien Uji"}))
        .await
        .assert_status(409);
    for (product_id, remaining) in [(first.id, 23), (second.id, 24)] {
        app.assert_database_has(
            "product_stocks",
            json!({"warehouse_id":warehouse.id,"product_id":product_id,"on_hand_qty":remaining}),
        )
        .await;
    }
    Ok(())
}
