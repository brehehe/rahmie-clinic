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
