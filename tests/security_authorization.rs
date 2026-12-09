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
        visit_number: format!("VST-TEST-{}", &laravel::str::uuid7().to_string()[..8]),
        purpose: "doctor".to_string(),
        queue_number: 901,
        status: "waiting".to_string(),
        checked_in_at: laravel::now(),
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
    app.post(&url)
        .acting_as(&admin)
        .json(json!({ "executor_id": admin.id }))
        .await
        .assert_forbidden();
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
