use app::models::{Branch, User, Warehouse};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn warehouse_reports_scope_options_and_reject_unauthorized_warehouse() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (user, allowed, forbidden) = app
        .scope(async || -> laravel::Result<_> {
            let user = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let allowed = Warehouse::query()
                .filter(Warehouse::code.eq("WH-CTR-01"))
                .first()
                .await?
                .unwrap();
            let forbidden = Warehouse::query()
                .filter(Warehouse::code.eq("WH-APK-02"))
                .first()
                .await?
                .unwrap();
            Ok((user, allowed.id, forbidden.id))
        })
        .await?;

    for route in ["/reports/inventory", "/reports/mutations-detail"] {
        app.get(route)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("warehouses", 2);
        app.get(format!("{route}?warehouse_id={allowed}"))
            .acting_as(&user)
            .await
            .assert_ok();
        app.get(format!("{route}?warehouse_id={forbidden}"))
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn reports_with_no_active_or_default_branch_use_an_assignment() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (user, branch_id) = app
        .scope(async || -> laravel::Result<_> {
            let mut user = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            user.default_branch_id = None;
            let user_id = user.id;
            db::query!("UPDATE users SET default_branch_id = NULL WHERE id = {user_id}")
                .update()
                .await?;
            Ok((user, branch.id))
        })
        .await?;

    app.get("/reports/transactions")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.branch_id", branch_id)
        .has_count("branches", 1)
        .equals("branches.0.id", branch_id);

    app.scope(async || {
        let user_id = user.id;
        db::query!("DELETE FROM user_branches WHERE user_id = {user_id}")
            .delete()
            .await
    })
    .await?;

    app.get("/reports/transactions")
        .acting_as(&user)
        .await
        .assert_forbidden();
    Ok(())
}
