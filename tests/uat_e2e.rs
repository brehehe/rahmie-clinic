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
use laravel::testing::InteractsWithDatabase;

#[laravel::test]
async fn uat_bp01_and_bp02_clinical_to_pharmacy_handover_after_payment() {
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
                product_id: None,
                product_name: "Radiance Serum".to_string(),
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

        // BP-02: Direct pharmacy sale -> Handover blocked before payment -> Idempotent payment -> Handover succeeds
        // The sale price now comes from the product master, not the request.
        let sunscreen = Product::query()
            .filter(Product::sku.eq("CR-0001"))
            .first()
            .await
            .unwrap()
            .expect("seeded sunscreen product should exist");
        let sunscreen_price = sunscreen.sell_price.clone();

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

        // UAT-06: Handover BEFORE payment must fail
        let unpaid_handover = handover_pharmacy_order(order.id, branch.id, pharmacist.id, None).await;
        assert!(unpaid_handover.is_err(), "handover must be rejected before payment");

        // Cash collection requires an open shift for the cashier.
        let _session = open_cashier_session(branch.id, cashier.id, Decimal::from(0))
            .await
            .expect("cashier shift should open");

        // UAT-10: Idempotent payment confirmation
        let idemp = "uat-pay-001".to_string();
        let pay1 = process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: branch.id,
            cashier_id: cashier.id,
            payment_method: "qris".to_string(),
            amount: sunscreen_price.clone(),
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
            amount: sunscreen_price.clone(),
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
