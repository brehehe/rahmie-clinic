use app::models::{Branch, Product, User};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn qa_166_negative_and_boundary_scenarios_reject_with_422_never_500() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, doctor, branch, product) = app
        .scope(async || -> laravel::Result<_> {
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
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let product = Product::query().filter(Product::sku.eq("CR-0001")).first().await?.unwrap();
            Ok((admin, doctor, branch, product))
        })
        .await?;

    // #13, #14, #15: Supplier invalid email, phone letters, negative TOP -> 422
    app.post("/inventory/suppliers")
        .acting_as(&admin)
        .json(json!({ "code": "QA-SUP-99", "name": "Supplier Uji", "email": "bukan-email" }))
        .await
        .assert_status(422);
    app.post("/inventory/suppliers")
        .acting_as(&admin)
        .json(json!({ "code": "QA-SUP-99", "name": "Supplier Uji", "phone": "abcdefg" }))
        .await
        .assert_status(422);
    app.post("/inventory/suppliers")
        .acting_as(&admin)
        .json(json!({ "code": "QA-SUP-99", "name": "Supplier Uji", "payment_terms_days": -5 }))
        .await
        .assert_status(422);

    // #33-#37: Master Tindakan negative/zero price, 0/10000 duration, invalid service_type -> 422
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({ "code": "QA-TRT-99", "name": "Uji", "service_type": "Jasa", "base_price": -50000, "duration_minutes": 30 }))
        .await
        .assert_status(422);
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({ "code": "QA-TRT-99", "name": "Uji", "service_type": "Jasa", "base_price": 0, "duration_minutes": 30 }))
        .await
        .assert_status(422);
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({ "code": "QA-TRT-99", "name": "Uji", "service_type": "Jasa", "base_price": 100000, "duration_minutes": 0 }))
        .await
        .assert_status(422);
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({ "code": "QA-TRT-99", "name": "Uji", "service_type": "Jasa", "base_price": 100000, "duration_minutes": 10000 }))
        .await
        .assert_status(422);
    app.post("/treatments/master")
        .acting_as(&admin)
        .json(json!({ "code": "QA-TRT-99", "name": "Uji", "service_type": "hacker", "base_price": 100000, "duration_minutes": 30 }))
        .await
        .assert_status(422);

    // #42-#51: Patient invalid NIK, phone, email, birth_date (2030, 1800, 2026-02-31), gender, member_position -> 422
    for bad_patient in [
        json!({ "name": "Uji", "nik": "12345", "birth_date": "1995-01-01", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "ABCDEFGHIJKLMNOP", "birth_date": "1995-01-01", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "3525010101950001", "phone": "nomor-hp", "birth_date": "1995-01-01", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "3525010101950002", "email": "bukan@", "birth_date": "1995-01-01", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "3525010101950003", "birth_date": "2030-01-01", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "3525010101950004", "birth_date": "1800-01-01", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "3525010101950005", "birth_date": "2026-02-31", "gender": "Perempuan" }),
        json!({ "name": "Uji", "nik": "3525010101950006", "birth_date": "1995-01-01", "gender": "XYZ" }),
        json!({ "name": "Uji", "nik": "3525010101950007", "birth_date": "1995-01-01", "gender": "Perempuan", "member_position": "platinum-hack" }),
    ] {
        app.post("/patients")
            .acting_as(&admin)
            .json(bad_patient)
            .await
            .assert_status(422);
    }

    // #55, #57: Registration empty new patient name, invalid purpose/source -> 422
    app.post("/registrations")
        .acting_as(&admin)
        .json(json!({ "new_patient_name": "", "purpose": "doctor", "source": "offline" }))
        .await
        .assert_status(422);
    app.post("/registrations")
        .acting_as(&admin)
        .json(json!({ "new_patient_name": "Valid", "purpose": "hack", "source": "hack" }))
        .await
        .assert_status(422);

    // #120-#125, #129-#131: Marketing end < start, CMS javascript: & invalid content_type -> 422
    app.post("/marketing/events")
        .acting_as(&admin)
        .json(json!({
            "name": "Event Terbalik",
            "start_at": "2026-12-31",
            "end_at": "2026-12-01"
        }))
        .await
        .assert_status(422);
    app.post("/ecommerce/cms")
        .acting_as(&admin)
        .json(json!({
            "content_type": "banner",
            "title": "XSS Test",
            "image_url": "javascript:alert(1)"
        }))
        .await
        .assert_status(422);
    app.post("/ecommerce/cms")
        .acting_as(&admin)
        .json(json!({
            "content_type": "hack",
            "title": "Bad Type"
        }))
        .await
        .assert_status(422);

    // #133, #134, #140: Schedule end < start, 25:61, duplicate branch code -> 422
    app.post("/hr/schedules")
        .acting_as(&admin)
        .json(json!({
            "branch_id": branch.id,
            "doctor_id": doctor.id,
            "poli_name": "Poli Kecantikan",
            "day_of_week": 2,
            "start_time": "17:00",
            "end_time": "09:00"
        }))
        .await
        .assert_status(422);
    app.post("/hr/schedules")
        .acting_as(&admin)
        .json(json!({
            "branch_id": branch.id,
            "doctor_id": doctor.id,
            "poli_name": "Poli Kecantikan",
            "day_of_week": 2,
            "start_time": "25:61",
            "end_time": "26:00"
        }))
        .await
        .assert_status(422);
    app.post("/branches")
        .acting_as(&admin)
        .json(json!({ "code": "01", "name": "Cabang Duplikat" }))
        .await
        .assert_status(422);

    // Suppress unused product warning by checking price update with negative sell price (#22)
    app.post(format!("/inventory/prices/{}", product.id))
        .acting_as(&admin)
        .json(json!({ "purchase_price": 10000, "sell_price": -1 }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn client_reported_critical_and_medium_gaps_are_blocked() -> laravel::Result<()> {
    use app::actions::pharmacy_pos::{DirectSaleInput, DirectSaleLine, create_direct_pharmacy_sale};
    use app::actions::registrations::{CreateBookingInput, create_booking_appointment};
    use app::models::{Expense, PharmacyOrderItem};

    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, branch, product, order, expense_id, future_booking_id) = app
        .scope(async || -> laravel::Result<_> {
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let product = Product::query().filter(Product::sku.eq("CR-0001")).first().await?.unwrap();

            let (order, _invoice) = create_direct_pharmacy_sale(DirectSaleInput {
                branch: branch.clone(),
                pharmacist_id: admin.id,
                patient_id: None,
                customer_name: "Pembeli Edit Order".to_string(),
                customer_phone: "081200000000".to_string(),
                recommended_by_employee_id: None,
                items: vec![DirectSaleLine {
                    product_id: Some(product.id),
                    product_name: product.name.clone(),
                    qty: 1,
                }],
            })
            .await?;

            let exp_id = laravel::str::uuid7();
            laravel::db::query!(
                "INSERT INTO expenses (id, branch_id, invoice_number, title, amount, recorded_on, status, created_by, created_at, updated_at)
                 VALUES ({exp_id}, {branch.id}, 'EXP-TEST-SELF-01', 'Biaya Uji Self Approve', 50000, CURRENT_DATE, 'pending', {admin.id}, NOW(), NOW())"
            )
            .update()
            .await?;

            let future_date = app::support::business_date::clinic_date_now()
                .checked_add(laravel::time::Span::new().days(3))
                .unwrap();
            let booking = create_booking_appointment(CreateBookingInput {
                branch: branch.clone(),
                actor_id: admin.id,
                patient_id: None,
                new_patient_name: Some("Pasien Booking Masa Depan".to_string()),
                new_patient_phone: None,
                purpose: "doctor".to_string(),
                source: "offline".to_string(),
                consultant_id: None,
                scheduled_at: format!("{future_date}T10:00"),
                notes: None,
            })
            .await?;

            Ok((admin, branch, product, order, exp_id, booking.id))
        })
        .await?;

    // 1 & 3: Apotek Edit Order ignores tampered unit_price (1000) and blocks qty > branch stock (999)
    app.post(format!("/pharmacy/orders/{}/update", order.id))
        .acting_as(&admin)
        .json(json!({
            "customer_name": "Pembeli Edit Order",
            "items": [{ "product_id": product.id, "qty": 999, "unit_price": 1000 }]
        }))
        .await
        .assert_status(422);

    app.post(format!("/pharmacy/orders/{}/update", order.id))
        .acting_as(&admin)
        .json(json!({
            "customer_name": "Pembeli Edit Order",
            "items": [{ "product_id": product.id, "qty": 1, "unit_price": 1000 }]
        }))
        .await
        .assert_redirect();

    let saved_price = app
        .scope(async || {
            PharmacyOrderItem::query()
                .filter(PharmacyOrderItem::pharmacy_order_id.eq(order.id))
                .first()
                .await
                .map(|opt| opt.unwrap().unit_price_snapshot)
        })
        .await?;
    assert_eq!(saved_price, product.sell_price);

    // 2: Ecommerce online order blocks qty 9999 exceeding global stock
    app.post("/ecommerce/orders")
        .acting_as(&admin)
        .json(json!({
            "customer_name": "Pembeli Online",
            "customer_phone": "081234567890",
            "items": [{ "product_id": product.id, "qty": 9999 }]
        }))
        .await
        .assert_status(422);

    // 5a: Future booking cannot be checked in today
    app.post(format!("/registrations/bookings/{future_booking_id}/check-in"))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(422);

    // 5b: Expense creator cannot approve their own expense (403)
    app.post(format!("/finance/expenses/{expense_id}/approve"))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(403);
    app.assert_database_has("expenses", json!({ "id": expense_id, "status": "pending" }))
        .await;

    // 5c: Handover without received_by_name is rejected (422)
    app.post(format!("/pharmacy/orders/{}/handover", order.id))
        .acting_as(&admin)
        .json(json!({ "received_by_name": "   " }))
        .await
        .assert_status(422);

    let _ = (branch, Expense::query());
    Ok(())
}
