use app::models::{Branch, Patient, Permission, Role, User, UserRole, Visit, Warehouse};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn user_by_username(username: &str) -> laravel::Result<User> {
    User::query()
        .filter(User::username.eq(username))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("seed user {username} missing")))
}

/// Creates a throwaway account with one seeded role so permission tests do not rely on dev users.
/// Removes every role from an account, leaving only the permissions a plain user would have.
async fn strip_roles(user: &User) -> laravel::Result<()> {
    let user_id = user.id;
    laravel::db::query!("DELETE FROM user_roles WHERE user_id = {user_id}")
        .update()
        .await?;
    Ok(())
}

async fn user_with_role(username: &str, role_code: &str) -> laravel::Result<User> {
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let role = Role::query().filter(Role::code.eq(role_code)).first().await?.unwrap();

    let user = create!(User {
        company_id: Some(branch.company_id),
        default_branch_id: Some(branch.id),
        name: format!("Uji {role_code}"),
        username: username.to_string(),
        email: format!("{username}@rahmie.test"),
        email_verified_at: Some(laravel::now()),
        password: "password",
    })
    .await?;

    create!(UserRole {
        user_id: user.id,
        role_id: role.id,
        created_at: laravel::now(),
    })
    .await?;

    create!(app::models::UserBranch {
        user_id: user.id,
        branch_id: branch.id,
        is_default: true,
        created_at: laravel::now(),
    })
    .await?;

    Ok(user)
}

async fn seed_patient(branch: &Branch) -> laravel::Result<Patient> {
    create!(Patient {
        company_id: branch.company_id,
        origin_branch_id: branch.id,
        patient_code: format!("PL-TEST-{}", &laravel::str::uuid7().to_string()[..8]),
        name: "Pasien Uji".to_string(),
    })
    .await
}

async fn seed_visit(branch: &Branch, patient: &Patient) -> laravel::Result<Visit> {
    create!(Visit {
        company_id: branch.company_id,
        branch_id: branch.id,
        patient_id: patient.id,
        visit_number: format!("VST-TEST-{}", laravel::str::uuid7().simple()),
        purpose: "doctor".to_string(),
        queue_number: 901,
        status: "waiting".to_string(),
        checked_in_at: laravel::now(),
        business_date: Some(app::support::business_date::clinic_date_now()),
    })
    .await
}

async fn seed_treatment_order(
    branch: &Branch,
    visit: &Visit,
    patient: &Patient,
    doctor: &User,
) -> laravel::Result<app::models::TreatmentOrder> {
    create!(app::models::TreatmentOrder {
        branch_id: branch.id,
        visit_id: visit.id,
        patient_id: patient.id,
        doctor_id: doctor.id,
        order_number: format!("TRT-TEST-{}", &laravel::str::uuid7().to_string()[..8]),
        status: "ordered".to_string(),
    })
    .await
}

#[laravel::test]
async fn marketing_requires_marketing_permission() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (cashier, admin) = app
        .scope(async || -> laravel::Result<_> {
            Ok((
                user_by_username("kasir.cerme").await?,
                user_by_username("admin.cerme").await?,
            ))
        })
        .await?;

    app.get("/marketing/events")
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    app.post("/marketing/events")
        .acting_as(&cashier)
        .json(json!({
            "name": "Promo Nakal",
            "start_at": "2027-01-01T00:00:00Z",
            "end_at": "2027-01-31T00:00:00Z",
            "is_active": true
        }))
        .await
        .assert_forbidden();
    app.get("/marketing/member-discounts")
        .acting_as(&cashier)
        .await
        .assert_forbidden();

    app.get("/marketing/events")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();

    Ok(())
}

#[laravel::test]
async fn ecommerce_requires_ecommerce_permission() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (warehouse_role, super_admin) = app
        .scope(async || -> laravel::Result<_> {
            Ok((
                user_by_username("gudang.cerme").await?,
                user_by_username("admin.cerme").await?,
            ))
        })
        .await?;

    for route in ["/ecommerce/allocations", "/ecommerce/orders", "/ecommerce/cms"] {
        app.get(route).acting_as(&warehouse_role).await.assert_forbidden();
    }

    for route in ["/ecommerce/allocations", "/ecommerce/orders", "/ecommerce/cms"] {
        app.get(route).acting_as(&super_admin).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn treatment_execution_requires_execute_permission() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (cashier, admin, doctor, order_id) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = user_by_username("kasir.cerme").await?;
            let admin = user_by_username("admin.cerme").await?;
            let doctor = user_by_username("dokter.cerme").await?;
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            let visit = seed_visit(&branch, &patient).await?;
            let order = seed_treatment_order(&branch, &visit, &patient, &doctor).await?;
            Ok((cashier, admin, doctor, order.id))
        })
        .await?;

    let url = format!("/treatments/orders/{order_id}/start");
    // Cashier (without treatments.execute) is forbidden, while super_admin (Gate::before) and doctor can start it.
    app.post(&url)
        .acting_as(&cashier)
        .json(json!({ "executor_id": cashier.id }))
        .await
        .assert_forbidden();

    // The clinical executor can start it.
    app.post(&url)
        .acting_as(&doctor)
        .json(json!({ "executor_id": doctor.id }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn inventory_master_data_requires_manage_permission() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (pharmacist, warehouse_role) = app
        .scope(async || -> laravel::Result<_> {
            Ok((
                user_by_username("apotek.cerme").await?,
                user_by_username("gudang.cerme").await?,
            ))
        })
        .await?;

    // Apoteker may look at stock but not edit master products, prices, or suppliers.
    app.get("/inventory/stocks").acting_as(&pharmacist).await.assert_ok();
    for route in [
        "/inventory/products/create",
        "/inventory/suppliers/create",
        "/inventory/purchases/create",
    ] {
        app.get(route).acting_as(&pharmacist).await.assert_forbidden();
    }

    // Warehouse roles own this area.
    for route in ["/inventory/products", "/inventory/suppliers", "/inventory/purchases"] {
        app.get(route).acting_as(&warehouse_role).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn opname_creation_requires_adjust_permission() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let pharmacist = app.scope(async || user_by_username("apotek.cerme").await).await?;
    app.get("/inventory/opnames/create")
        .acting_as(&pharmacist)
        .await
        .assert_forbidden();

    let warehouse_role = app.scope(async || user_by_username("gudang.cerme").await).await?;
    app.get("/inventory/opnames/create")
        .acting_as(&warehouse_role)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn finance_mutations_require_finance_permissions() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (cashier, finance) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = user_by_username("kasir.cerme").await?;
            strip_roles(&cashier).await?;
            Ok((cashier, user_with_role("keuangan.uji", "keuangan").await?))
        })
        .await?;

    // Cashier cannot record manual income; bookkeeping belongs to finance roles.
    app.post("/finance/incomes")
        .acting_as(&cashier)
        .json(json!({
            "title": "Pendapatan manual",
            "recorded_on": "2027-01-01",
            "amount": 100000
        }))
        .await
        .assert_forbidden();

    // Cashier cannot record expenses either.
    app.post("/finance/expenses")
        .acting_as(&cashier)
        .json(json!({
            "title": "Biaya operasional",
            "recorded_on": "2027-01-01",
            "amount": 50000
        }))
        .await
        .assert_forbidden();

    // Finance may open the page (the record itself is simply missing).
    app.get("/finance/expenses").acting_as(&finance).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn deposit_topup_requires_manage_permission() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (receptionist, patient_id) = app
        .scope(async || -> laravel::Result<_> {
            let user = user_by_username("resepsionis.cerme").await?;
            strip_roles(&user).await?;
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            Ok((user, patient.id))
        })
        .await?;

    app.post("/finance/deposits")
        .acting_as(&receptionist)
        .json(json!({
            "patient_id": patient_id,
            "service_type": "treatment",
            "label": "Deposit uji",
            "amount": 100000
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn inventory_warehouse_scope_rejects_other_branch() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (warehouse_role, foreign_warehouse) = app
        .scope(async || -> laravel::Result<_> {
            let user = user_by_username("gudang.cerme").await?;
            let warehouse = Warehouse::query()
                .filter(Warehouse::code.eq("WH-APK-02"))
                .first()
                .await?
                .unwrap();
            Ok((user, warehouse.id))
        })
        .await?;

    app.get(format!("/inventory/stocks?warehouse_id={foreign_warehouse}"))
        .acting_as(&warehouse_role)
        .await
        .assert_not_found();

    app.get("/inventory/stocks")
        .acting_as(&warehouse_role)
        .await
        .assert_ok()
        .assert_inertia();

    Ok(())
}

#[laravel::test]
async fn clinical_photos_are_only_served_to_clinical_users() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let cashier = app.scope(async || user_by_username("kasir.cerme").await).await?;
    let photo_id = laravel::str::uuid7();

    app.get(format!("/clinical/photos/{photo_id}"))
        .acting_as(&cashier)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn pos_report_export_is_owned_by_the_requesting_user() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let cashier = app.scope(async || user_by_username("kasir.cerme").await).await?;
    let foreign_export_id = "someone-elses-export";

    app.get(format!("/pos/reports/pdf-export/{foreign_export_id}/status"))
        .acting_as(&cashier)
        .await
        .assert_not_found();

    app.get(format!("/pos/reports/pdf-export/{foreign_export_id}/download"))
        .acting_as(&cashier)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn super_admin_cannot_read_medical_records_by_default() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (super_admin, visit_id) = app
        .scope(async || -> laravel::Result<_> {
            let user = user_by_username("admin.cerme").await?;
            strip_roles(&user).await?;
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            let visit = seed_visit(&branch, &patient).await?;
            Ok((user, visit.id))
        })
        .await?;

    app.get(format!("/clinical/visits/{visit_id}"))
        .acting_as(&super_admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_read_patient_visit_history_for_their_assigned_branches() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, super_admin, doctor, owner, patient, visit, hidden_visit) = app
        .scope(async || -> laravel::Result<_> {
            let admin = user_with_role("uji-riwayat-admin", "admin_cabang").await?;
            let super_admin = user_with_role("uji-riwayat-super-admin", "super_admin").await?;
            let doctor = user_with_role("uji-riwayat-dokter", "dokter").await?;
            let owner = user_with_role("uji-riwayat-owner", "owner").await?;
            let branch = Branch::find_or_fail(admin.default_branch_id.unwrap()).await?;
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            let visit = seed_visit(&branch, &patient).await?;
            let hidden_visit = seed_visit(&other_branch, &patient).await?;
            Ok((admin, super_admin, doctor, owner, patient, visit, hidden_visit))
        })
        .await?;

    let history = format!("/patients/history?patient={}", patient.patient_code);
    let legacy = format!("/clinical/history?patient={}", patient.patient_code);
    let clinical_visit = format!("/clinical/visits/{}", visit.id);

    for url in [&history, &legacy] {
        app.get(url.as_str())
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_dont_see(&hidden_visit.visit_number)
            .assert_inertia()
            .component("patients/VisitHistory")
            .equals("patientCode", &patient.patient_code)
            .equals("visits.0.visitNumber", &visit.visit_number)
            .missing("visits.1")
            .missing("visits.0.cancelReason")
            .missing("history");
    }
    app.get(&clinical_visit).acting_as(&admin).await.assert_forbidden();
    app.get("/clinical/history").acting_as(&admin).await.assert_forbidden();

    // Super Admin has all permissions via Gate::before while still respecting branch isolation.
    app.get(&history)
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_dont_see(&hidden_visit.visit_number)
        .assert_inertia()
        .component("patients/VisitHistory");
    app.get(&clinical_visit).acting_as(&super_admin).await.assert_ok();
    app.get("/clinical/history").acting_as(&super_admin).await.assert_ok();

    app.get(&legacy)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("clinical/Queue");
    app.get(&history).acting_as(&owner).await.assert_forbidden();
    app.get("/patients/history?patient=PL-TIDAK-ADA")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn enforced_permissions_exist_in_the_catalogue() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let missing = app
        .scope(async || -> laravel::Result<Vec<String>> {
            let expected = [
                "marketing.manage",
                "ecommerce.manage",
                "treatments.execute",
                "treatments.manage",
                "inventory.manage",
                "inventory.adjust",
                "inventory.approve",
                "finance.manage",
                "finance.approve",
            ];
            let mut missing = Vec::new();
            for code in expected {
                if Permission::query()
                    .filter(Permission::code.eq(code))
                    .first()
                    .await?
                    .is_none()
                {
                    missing.push(code.to_string());
                }
            }
            Ok(missing)
        })
        .await?;
    assert!(missing.is_empty(), "missing permissions: {missing:?}");

    Ok(())
}

/// `dummy:transactions` writes or deletes millions of rows, so it must be impossible to aim at an
/// operational database — `--force` only skips the prompt, not this check.
#[laravel::test]
async fn bulk_synthetic_commands_are_limited_to_local_and_testing() -> laravel::Result<()> {
    use app::support::environment::allows_bulk_writes;
    use laravel::config::app::Environment;

    assert!(allows_bulk_writes(&Environment::Local));
    assert!(allows_bulk_writes(&Environment::Testing));
    assert!(!allows_bulk_writes(&Environment::Staging));
    assert!(!allows_bulk_writes(&Environment::Production));
    assert!(!allows_bulk_writes(&Environment::Other("preview".to_string())));

    Ok(())
}

#[laravel::test]
async fn clinical_photo_upload_and_legacy_references_use_private_storage() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (doctor, other_doctor, cashier, visit, disk, public_disk) = app
        .scope(async || -> laravel::Result<_> {
            let doctor = user_with_role("uji-foto-dokter", "dokter").await?;
            let other_doctor = user_with_role("uji-foto-luar-cabang", "dokter").await?;
            let other_id = other_doctor.id;
            laravel::db::query!("DELETE FROM user_branches WHERE user_id = {other_id}")
                .update()
                .await?;
            let cashier = user_with_role("uji-foto-kasir", "kasir").await?;
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            let visit = seed_visit(&branch, &patient).await?;
            let disk = laravel::storage::fake("local")?;
            let public_disk = laravel::storage::fake("public")?;
            Ok((doctor, other_doctor, cashier, visit, disk, public_disk))
        })
        .await?;
    let visit_url = format!("/clinical/visits/{}", visit.id);
    let upload_url = format!("{visit_url}/photos");
    let image = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAACklEQVR4nGNgAAAAAgABSK+kcQAAAABJRU5ErkJggg==";

    app.get(&visit_url).acting_as(&cashier).await.assert_forbidden();
    app.get("/clinical/history")
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    app.get("/clinical/queue?tab=prescriptions")
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    app.post(format!("/registrations/{}/call", visit.id))
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();
    app.post(&visit_url)
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();
    for invalid in ["clinical/server-file.png", "data:image/png;base64,SGVsbG8="] {
        app.post(&upload_url)
            .acting_as(&doctor)
            .json(json!({ "photo_type": "progress", "image_data": invalid }))
            .await
            .assert_status(422);
    }
    app.assert_database_count("medical_record_photos", 0).await;

    app.post(&upload_url)
        .acting_as(&doctor)
        .json(json!({ "photo_type": "progress", "image_data": image }))
        .await
        .assert_redirect();

    let (photo_id, stored) = app
        .scope(async || -> laravel::Result<(laravel::str::Uuid, String)> {
            let row = laravel::db::query!("SELECT id, image_url FROM medical_record_photos")
                .select()
                .await?
                .pop()
                .unwrap();
            Ok((row.try_get("id")?, row.try_get("image_url")?))
        })
        .await?;
    assert_eq!(stored, format!("clinical/{photo_id}.png"));
    app.scope(async || {
        disk.assert_exists(&stored).await;
        public_disk.assert_missing(&stored).await;
    })
    .await;

    let photo_url = format!("/clinical/photos/{photo_id}");
    app.get(&photo_url).await.assert_redirect();
    app.get(&photo_url).acting_as(&other_doctor).await.assert_not_found();
    app.get(&photo_url)
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "private, no-store");

    let legacy = format!("/uploads/{stored}");
    app.scope(async || {
        laravel::db::query!("UPDATE medical_record_photos SET image_url = {legacy} WHERE id = {photo_id}")
            .update()
            .await
    })
    .await?;
    app.get(&legacy).await.assert_not_found();
    app.get(&photo_url).acting_as(&doctor).await.assert_ok();
    app.assert_database_has("medical_record_photos", json!({ "id": photo_id, "image_url": legacy }))
        .await;

    app.post(&visit_url)
        .acting_as(&doctor)
        .json(json!({
            "chief_complaint": "Kontrol kulit",
            "objective": "Kondisi stabil",
            "assessment_diagnosis": "Perawatan rutin",
            "plan": "Lanjutkan perawatan",
            "finalize": true
        }))
        .await
        .assert_redirect();
    app.scope(async || {
        laravel::db::query!("UPDATE visits SET status = 'completed' WHERE id = {visit.id}")
            .update()
            .await
    })
    .await?;
    app.post(format!("{upload_url}/delete"))
        .acting_as(&doctor)
        .json(json!({ "photo_id": photo_id }))
        .await
        .assert_status(409);
    app.scope(async || disk.assert_exists(&stored).await).await;

    Ok(())
}

#[laravel::test]
async fn booking_creates_one_visit_and_invalid_time_creates_no_patient() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let front_desk = app
        .scope(async || user_with_role("uji-booking", "resepsionis").await)
        .await?;

    app.post("/registrations/bookings")
        .acting_as(&front_desk)
        .json(json!({ "new_patient_name": "Uji Jam Salah", "purpose": "doctor", "source": "booking", "scheduled_at": "jam salah" }))
        .await
        .assert_status(422);
    app.assert_database_missing("patients", json!({ "name": "Uji Jam Salah" }))
        .await;

    let today_booking_at = app
        .scope(async || -> laravel::Result<String> {
            Ok(format!("{}T23:50", app::support::business_date::clinic_date_now()))
        })
        .await?;
    app.post("/registrations/bookings")
        .acting_as(&front_desk)
        .json(json!({ "new_patient_name": "Uji Pasien Booking", "purpose": "doctor", "source": "booking", "scheduled_at": today_booking_at }))
        .await
        .assert_redirect();

    let appointment_id = app
        .scope(async || {
            laravel::db::query!(
                "SELECT a.id FROM appointments a JOIN patients p ON p.id = a.patient_id WHERE p.name = 'Uji Pasien Booking'"
            )
            .scalar::<laravel::str::Uuid>()
            .await
        })
        .await?
        .unwrap();
    let check_in = format!("/registrations/bookings/{appointment_id}/check-in");
    app.post(&check_in).acting_as(&front_desk).await.assert_redirect();
    app.post(&check_in).acting_as(&front_desk).await.assert_status(422);
    app.post(format!("/registrations/bookings/{appointment_id}/cancel"))
        .acting_as(&front_desk)
        .await
        .assert_status(422);
    app.assert_database_has("appointments", json!({ "id": appointment_id, "status": "checked_in" }))
        .await;
    app.assert_database_has(
        "visits",
        json!({ "appointment_id": appointment_id, "source": "booking" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn first_visit_and_patient_creation_succeed_or_roll_back_together() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let front_desk = app
        .scope(async || user_with_role("uji-visit-pertama", "resepsionis").await)
        .await?;

    app.post("/patients")
        .acting_as(&front_desk)
        .json(json!({
            "name": "Uji Pasien Gagal Kunjungan",
            "birth_date": "1995-05-10",
            "gender": "Perempuan",
            "nik": "3525010101950001",
            "phone": "081234567890",
            "address": "Jl. Mawar No. 10 Cerme",
            "visit_purpose": "doctor",
            "consultant_id": laravel::str::uuid7()
        }))
        .await
        .assert_status(500);
    app.assert_database_missing("patients", json!({ "name": "Uji Pasien Gagal Kunjungan" }))
        .await;

    app.post("/patients")
        .acting_as(&front_desk)
        .json(json!({
            "name": "Uji Pasien Visit Pertama",
            "birth_date": "1996-06-15",
            "gender": "Perempuan",
            "nik": "3525010101960002",
            "phone": "081234567891",
            "address": "Jl. Melati No. 12 Cerme",
            "visit_purpose": "doctor"
        }))
        .await
        .assert_redirect();
    let patient = app
        .scope(async || {
            Patient::query()
                .filter(Patient::name.eq("Uji Pasien Visit Pertama"))
                .first()
                .await
        })
        .await?
        .unwrap();
    app.assert_database_has("visits", json!({ "patient_id": patient.id, "status": "waiting" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn doctor_only_treatments_reject_non_doctor_execution() -> laravel::Result<()> {
    use app::models::{Treatment, TreatmentOrderItem};
    use laravel::model::update;

    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (doctor, nurse, order_id, item_id) = app
        .scope(async || -> laravel::Result<_> {
            let doctor = user_by_username("dokter.cerme").await?;
            let nurse = user_with_role("uji-pelaksana-wajib-dokter", "perawat").await?;
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            let visit = seed_visit(&branch, &patient).await?;
            let order = seed_treatment_order(&branch, &visit, &patient, &doctor).await?;
            let mut treatment = Treatment::query()
                .filter(Treatment::code.eq("TRT-FAC-01"))
                .first()
                .await?
                .unwrap();
            update!(treatment { requires_doctor: true }).await?;
            let item = create!(TreatmentOrderItem {
                treatment_order_id: order.id,
                treatment_id: treatment.id,
                qty: 1,
                unit_price_snapshot: treatment.base_price.clone(),
                subtotal: treatment.base_price,
                status: "ordered",
            })
            .await?;
            Ok((doctor, nurse, order.id, item.id))
        })
        .await?;

    let start = format!("/treatments/orders/{order_id}/start");
    let complete = format!("/treatments/orders/{order_id}/complete");
    app.post(&start)
        .acting_as(&doctor)
        .json(json!({ "executor_id": nurse.id }))
        .await
        .assert_forbidden();
    app.post(&complete)
        .acting_as(&nurse)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.assert_database_has("treatment_orders", json!({ "id": order_id, "status": "ordered" }))
        .await;

    app.post(&start)
        .acting_as(&nurse)
        .json(json!({ "executor_id": doctor.id }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "treatment_order_items",
        json!({ "id": item_id, "assigned_executor_id": doctor.id }),
    )
    .await;
    app.post(&complete)
        .acting_as(&doctor)
        .json(json!({}))
        .await
        .assert_redirect();
    app.assert_database_has("treatment_orders", json!({ "id": order_id, "status": "completed" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn patient_master_and_checkout_stay_within_the_staff_company() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (cashier, receptionist, foreign_patient, treatment_id) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = user_by_username("kasir.cerme").await?;
            let receptionist = user_with_role("scope.resepsionis", "resepsionis").await?;
            let local_branch = Branch::find_or_fail(cashier.default_branch_id.unwrap()).await?;
            create!(Patient {
                company_id: local_branch.company_id,
                origin_branch_id: local_branch.id,
                patient_code: "PL-PERUSAHAAN-SENDIRI".to_string(),
                name: "PasienPerusahaanSendiri".to_string(),
            })
            .await?;
            let company = create!(app::models::Company {
                code: "PAT-LUAR".to_string(),
                name: "Klinik Lain".to_string(),
            })
            .await?;
            let branch = create!(Branch {
                company_id: company.id,
                code: "PAT-X".to_string(),
                name: "Cabang Lain".to_string(),
            })
            .await?;
            let foreign_patient = create!(Patient {
                company_id: company.id,
                origin_branch_id: branch.id,
                patient_code: "PL-PERUSAHAAN-LAIN".to_string(),
                name: "PasienPerusahaanLain".to_string(),
                member_position: "anggota".to_string(),
            })
            .await?;
            let treatment_id = app::models::Treatment::query()
                .filter(app::models::Treatment::company_id.eq(cashier.company_id.unwrap()))
                .first()
                .await?
                .unwrap()
                .id;
            Ok((cashier, receptionist, foreign_patient, treatment_id))
        })
        .await?;

    app.get("/patients")
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_see("PasienPerusahaanSendiri");
    for route in [
        "/patients",
        "/patients/membership",
        "/patients/rewards",
        "/pos",
        "/finance/deposits",
    ] {
        app.get(route)
            .acting_as(&cashier)
            .await
            .assert_ok()
            .assert_dont_see("PasienPerusahaanLain");
    }
    for route in ["/registrations", "/registrations/bookings"] {
        app.get(route)
            .acting_as(&receptionist)
            .await
            .assert_ok()
            .assert_dont_see("PasienPerusahaanLain");
    }

    app.post(format!("/patients/{}/membership", foreign_patient.id))
        .acting_as(&receptionist)
        .json(json!({"member_position": "reseller"}))
        .await
        .assert_not_found();
    app.post("/pos/invoices")
        .acting_as(&cashier)
        .json(json!({
            "patient_id": foreign_patient.id,
            "items": [{"item_type": "treatment", "source_id": treatment_id, "description": "Tindakan", "qty": 1, "unit_price": "100000"}],
        }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn managing_employees_does_not_grant_role_administration() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (operator, hr, foreign_role, admin, role, branch, permission) = app
        .scope(async || -> laravel::Result<_> {
            let operator = user_with_role("scope.operator", "operator").await?;
            let hr = user_with_role("scope.hr", "hr").await?;
            let admin = user_by_username("admin.cerme").await?;
            let company_id = hr.company_id.unwrap();
            let branch = Branch::find_or_fail(hr.default_branch_id.unwrap()).await?;
            let role = Role::query()
                .filter(Role::company_id.eq(company_id) & Role::code.eq("kasir"))
                .first()
                .await?
                .unwrap();
            let operator_role = Role::query()
                .filter(Role::company_id.eq(company_id) & Role::code.eq("operator"))
                .first()
                .await?
                .unwrap();
            let manage_users = Permission::query()
                .filter(Permission::code.eq("users.manage"))
                .first()
                .await?
                .unwrap();
            create!(app::models::RolePermission {
                role_id: operator_role.id,
                permission_id: manage_users.id
            })
            .await?;
            let company = create!(app::models::Company {
                code: "ROLE-LUAR".to_string(),
                name: "Perusahaan Lain".to_string(),
            })
            .await?;
            let foreign_role = create!(Role {
                company_id: company.id,
                code: "role_luar".to_string(),
                name: "RolePerusahaanLain".to_string(),
            })
            .await?;
            Ok((operator, hr, foreign_role, admin, role, branch, manage_users))
        })
        .await?;

    app.get("/hr/employees").acting_as(&operator).await.assert_ok();
    app.get("/hr/roles").acting_as(&operator).await.assert_forbidden();
    app.get("/branches/permissions")
        .acting_as(&operator)
        .await
        .assert_forbidden();
    app.get("/hr/roles")
        .acting_as(&hr)
        .await
        .assert_ok()
        .assert_dont_see("RolePerusahaanLain");
    let access_url = format!("/hr/roles/users/{}", admin.id);
    app.post(&access_url)
        .acting_as(&operator)
        .json(json!({
            "role_ids": [role.id], "branch_ids": [branch.id], "default_branch_id": branch.id,
        }))
        .await
        .assert_forbidden();
    app.post(&access_url)
        .acting_as(&hr)
        .json(json!({
            "role_ids": [foreign_role.id], "branch_ids": [branch.id], "default_branch_id": branch.id,
        }))
        .await
        .assert_status(422);
    app.post("/branches/permissions/toggle")
        .acting_as(&hr)
        .json(json!({
            "role_id": foreign_role.id, "permission_id": permission.id,
        }))
        .await
        .assert_not_found();

    let payload = json!({ "role_id": role.id, "permission_id": permission.id });
    app.post("/branches/permissions/toggle")
        .acting_as(&hr)
        .json(payload.clone())
        .await
        .assert_redirect();
    app.assert_database_has("role_permissions", payload.clone()).await;
    app.post("/branches/permissions/toggle")
        .acting_as(&hr)
        .json(payload)
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn tv_queue_only_exposes_the_first_name_of_patients_actually_called() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let receptionist = app
        .scope(async || -> laravel::Result<_> {
            let receptionist = user_with_role("tv.uji", "resepsionis").await?;
            let branch = Branch::find_or_fail(receptionist.default_branch_id.unwrap()).await?;
            let mut patient = seed_patient(&branch).await?;
            laravel::model::update!(patient {
                name: "  Nadia NamaLengkapRahasia  "
            })
            .await?;
            let today = app::support::business_date::clinic_date_now();
            let mut calling = seed_visit(&branch, &patient).await?;
            laravel::model::update!(calling {
                status: "in_examination",
                business_date: Some(today),
                poli_name: Some("PoliMonitorTV".to_string()),
                called_at: Some(laravel::now()),
                queue_number: 902,
            })
            .await?;
            let previous_day = seed_visit(&branch, &patient).await?;
            let previous_id = previous_day.id;
            let today_text = today.to_string();
            laravel::db::query!(
                "UPDATE visits SET business_date = {today_text}::date - 1, poli_name = 'PoliKemarinTV'
                 WHERE id = {previous_id}"
            )
            .update()
            .await?;
            let waiting_patient = create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "PL-TEST-TV-WAIT",
                name: "NamaPasienMenunggu",
            })
            .await?;
            let mut waiting = seed_visit(&branch, &waiting_patient).await?;
            laravel::model::update!(waiting {
                business_date: Some(today),
                poli_name: Some("PoliMenungguTV".to_string()),
                queue_number: 903,
            })
            .await?;
            Ok(receptionist)
        })
        .await?;

    app.get("/queue-display")
        .acting_as(&receptionist)
        .await
        .assert_ok()
        .assert_see("PoliMonitorTV")
        .assert_see("PoliMenungguTV")
        .assert_dont_see("PoliKemarinTV")
        .assert_see("patientFirstName")
        .assert_see("Nadia")
        .assert_dont_see("NamaLengkapRahasia")
        .assert_dont_see("NamaPasienMenunggu")
        .assert_dont_see("PL-TEST-")
        .assert_dont_see("maskedName");
    Ok(())
}

#[laravel::test]
async fn doctor_queue_calls_broadcast_privately_and_numbers_restart_at_midnight_wib() -> laravel::Result<()> {
    use app::actions::clinical::{RegisterVisitInput, register_visit};
    use app::events::clinical::QueuePatientCalled;
    use laravel::config::broadcasting::Reverb;
    use laravel::time::Timestamp;

    let app = app::testing::configure()
        .with_config(|config, _| {
            config.broadcasting.default = "reverb".into();
            config
                .broadcasting
                .add_connection("reverb", Reverb::new("test", "test-key", "test-secret"));
        })
        .create();
    app.seed(app::seeders::database).await;
    let (doctor, pharmacist, branch, other_branch, patient) = app
        .scope(async || -> laravel::Result<_> {
            let doctor = user_with_role("dokter.antrean.uji", "dokter").await?;
            let pharmacist = user_with_role("apotek.antrean.uji", "apoteker").await?;
            let branch = Branch::find_or_fail(doctor.default_branch_id.unwrap()).await?;
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap();
            let patient = seed_patient(&branch).await?;
            Ok((doctor, pharmacist, branch, other_branch, patient))
        })
        .await?;
    let branch_id = branch.id;
    let channel = format!("private-branches.{branch_id}.queue-display");
    let subscribe = json!({ "socket_id": "1.42", "channel_name": channel });
    app.post("/broadcasting/auth")
        .form(subscribe.clone())
        .await
        .assert_forbidden();
    app.post("/broadcasting/auth")
        .acting_as(&pharmacist)
        .form(subscribe.clone())
        .await
        .assert_forbidden();
    app.post("/broadcasting/auth")
        .acting_as(&doctor)
        .form(subscribe)
        .await
        .assert_ok();
    app.post("/broadcasting/auth")
        .acting_as(&doctor)
        .form(json!({
            "socket_id": "1.42",
            "channel_name": format!("private-branches.{}.queue-display", other_branch.id),
        }))
        .await
        .assert_forbidden();

    let broadcasts = app.scope(async || laravel::broadcast::fake()).await;
    let register = || async {
        register_visit(RegisterVisitInput {
            company_id: branch.company_id,
            branch: branch.clone(),
            actor_id: doctor.id,
            patient_id: Some(patient.id),
            new_patient_name: None,
            new_patient_phone: None,
            new_patient_gender: None,
            purpose: "doctor".to_string(),
            poli_name: Some("Poli Umum".to_string()),
            source: "offline".to_string(),
            consultant_id: Some(doctor.id),
            appointment_id: None,
        })
        .await
    };

    app.travel_to("2027-01-11T16:59:58Z".parse::<Timestamp>().unwrap());
    let (visit, next) = app
        .scope(async || -> laravel::Result<_> { Ok((register().await?, register().await?)) })
        .await?;
    assert_eq!((visit.queue_number, next.queue_number), (1, 2));

    let call_path = format!("/registrations/{}/call", visit.id);
    app.get("/clinical/queue")
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_see("PUM001")
        .assert_see("PUM002");
    app.post(&call_path).acting_as(&doctor).await.assert_redirect();
    app.travel_to("2027-01-11T16:59:59Z".parse::<Timestamp>().unwrap());
    app.post(&call_path).acting_as(&doctor).await.assert_redirect();
    broadcasts.assert_broadcasted_times::<QueuePatientCalled>(2);
    let messages = broadcasts.broadcast_named("queue.patient.called");
    assert_eq!(
        messages[1].channels,
        [format!("private-branches.{branch_id}.queue-display")]
    );
    assert!(messages[1].payload["call_timestamp"].as_i64() > messages[0].payload["call_timestamp"].as_i64());
    assert_eq!(
        messages[1].payload,
        json!({
            "visit_id": visit.id,
            "queue_code": "PUM001",
            "poli_name": "Poli Umum",
            "patient_first_name": "Pasien",
            "call_timestamp": messages[1].payload["call_timestamp"],
        })
    );
    app.get("/queue-display")
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_see("PUM001")
        .assert_see(&messages[1].payload["call_timestamp"].to_string());

    app.travel_to("2027-01-11T17:00:00Z".parse::<Timestamp>().unwrap());
    app.post(&call_path).acting_as(&doctor).await.assert_status(422);
    broadcasts.assert_broadcasted_times::<QueuePatientCalled>(2);
    let today_visit = app.scope(register).await?;
    assert_eq!(today_visit.queue_number, 1);
    app.get("/queue-display")
        .acting_as(&doctor)
        .await
        .assert_ok()
        .assert_see("PUM001")
        .assert_dont_see("PUM002")
        .assert_dont_see(&visit.id.to_string());
    Ok(())
}

#[laravel::test]
async fn supplier_writes_and_duplicate_validation_follow_seeded_roles() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let writers = ["super_admin", "admin_gudang", "gudang_cabang", "gudang_pusat"];
    let others = [
        "owner",
        "admin_cabang",
        "resepsionis",
        "dokter",
        "perawat",
        "beauty_therapist",
        "apoteker",
        "kasir",
        "keuangan",
        "akunting",
        "hr",
        "admin_ecommerce",
        "data_entry",
        "operator",
        "it_admin",
    ];
    app.assert_database_count("roles", (writers.len() + others.len()) as u64)
        .await;
    for role in writers.into_iter().chain(others) {
        let user = app
            .scope(async || user_with_role(&format!("supplier_{role}"), role).await)
            .await?;
        let code = format!("SUP-{}", role.to_uppercase());
        let response = app
            .post("/inventory/suppliers")
            .acting_as(&user)
            .json(json!({"code": code, "name": role, "payment_terms_days": 14}))
            .await;

        if !writers.contains(&role) {
            response.assert_forbidden();
            app.assert_database_missing("suppliers", json!({"code": code})).await;
            continue;
        }

        response.assert_redirect();
        app.assert_database_has("suppliers", json!({"code": code, "name": role}))
            .await;
        app.post("/inventory/suppliers")
            .acting_as(&user)
            .json(json!({"code": format!(" sup-{role} "), "name": "Duplikat", "payment_terms_days": 14}))
            .await
            .assert_invalid(&["code"]);
        app.assert_database_has("suppliers", json!({"code": code, "name": role}))
            .await;
    }
    app.assert_database_missing("suppliers", json!({"name": "Duplikat"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn transfer_between_branches_requires_destination_access_and_separate_roles() -> laravel::Result<()> {
    use app::models::{Product, StockTransfer, UserBranch};
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (maker, checker, receiver, source, target, product) = app
        .scope(async || -> laravel::Result<_> {
            let maker = user_by_username("gudang.cerme").await?;
            let checker = user_with_role("uat_checker", "admin_gudang").await?;
            let receiver = user_with_role("uat_receiver", "gudang_cabang").await?;
            let source = Warehouse::query()
                .filter(Warehouse::code.eq("WH-APK-01"))
                .first()
                .await?
                .unwrap();
            let target = Warehouse::query()
                .filter(Warehouse::code.eq("WH-APK-02"))
                .first()
                .await?
                .unwrap();
            let product = Product::query()
                .filter(Product::sku.eq("CR-0001"))
                .first()
                .await?
                .unwrap();
            Ok((maker, checker, receiver, source, target, product))
        })
        .await?;
    let payload = json!({"source_warehouse_id":source.id,"destination_warehouse_id":target.id,"items":[{"product_id":product.id,"qty_sent":4}]});
    app.post("/inventory/transfers")
        .acting_as(&maker)
        .json(payload.clone())
        .await
        .assert_not_found();
    app.assert_database_empty("stock_transfers").await;
    let branch_id = target.branch_id.unwrap();
    app.scope(async || {
        create!(UserBranch {
            user_id: maker.id,
            branch_id,
            is_default: false,
            created_at: laravel::now()
        })
        .await
    })
    .await?;
    app.post("/inventory/transfers")
        .acting_as(&maker)
        .json(payload)
        .await
        .assert_redirect();
    let transfer = app.scope(async || StockTransfer::query().first().await).await?.unwrap();
    let base = format!("/inventory/transfers/{}", transfer.id);
    app.get(&base).acting_as(&maker).await.assert_ok();
    app.post(format!("{base}/approve"))
        .acting_as(&maker)
        .await
        .assert_forbidden();
    app.post(format!("{base}/approve"))
        .acting_as(&checker)
        .await
        .assert_redirect();
    app.post(format!("{base}/dispatch"))
        .acting_as(&maker)
        .await
        .assert_redirect();
    app.post(format!("{base}/receive"))
        .acting_as(&receiver)
        .await
        .assert_not_found();
    app.assert_database_has(
        "product_stocks",
        json!({"warehouse_id":target.id,"product_id":product.id,"in_transit_qty":4,"on_hand_qty":0}),
    )
    .await;
    app.scope(async || {
        create!(UserBranch {
            user_id: receiver.id,
            branch_id,
            is_default: false,
            created_at: laravel::now()
        })
        .await
    })
    .await?;
    app.post(format!("{base}/receive"))
        .acting_as(&receiver)
        .await
        .assert_redirect();
    app.post(format!("{base}/receive"))
        .acting_as(&receiver)
        .await
        .assert_status(409);
    app.assert_database_has(
        "product_stocks",
        json!({"warehouse_id":target.id,"product_id":product.id,"in_transit_qty":0,"on_hand_qty":4}),
    )
    .await;
    app.assert_database_has(
        "product_stocks",
        json!({"warehouse_id":source.id,"product_id":product.id,"on_hand_qty":21}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn stock_opname_approval_posts_the_count_once() -> laravel::Result<()> {
    use app::models::{Product, StockOpname};
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (maker, checker, warehouse, product) = app
        .scope(async || -> laravel::Result<_> {
            let maker = user_by_username("gudang.cerme").await?;
            let checker = user_with_role("uat_checker", "admin_gudang").await?;
            let warehouse = Warehouse::query()
                .filter(Warehouse::code.eq("WH-APK-01"))
                .first()
                .await?
                .unwrap();
            let product = Product::query()
                .filter(Product::sku.eq("CR-0001"))
                .first()
                .await?
                .unwrap();
            Ok((maker, checker, warehouse, product))
        })
        .await?;
    app.post("/inventory/opnames")
        .acting_as(&maker)
        .json(json!({
            "pic_name":"UAT","warehouse_id":warehouse.id,"items":[{"product_id":product.id,"physical_qty":22}]
        }))
        .await
        .assert_redirect();
    let opname = app.scope(async || StockOpname::query().first().await).await?.unwrap();
    let path = format!("/inventory/opnames/{}", opname.id);
    app.get(&path).acting_as(&checker).await.assert_ok();
    let approve = format!("{path}/approve");
    app.post(&approve).acting_as(&maker).await.assert_forbidden();
    app.post(&approve).acting_as(&checker).await.assert_redirect();
    app.post(&approve).acting_as(&checker).await.assert_forbidden();
    app.assert_database_has(
        "product_stocks",
        json!({"warehouse_id":warehouse.id,"product_id":product.id,"on_hand_qty":22}),
    )
    .await;
    Ok(())
}
