pub mod catalog;
pub mod inventory;
pub mod local_dev;
pub mod marketing;
pub mod organization;
pub mod rbac;

use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let company = organization::seed_organization().await?;
    rbac::seed_rbac(company.id).await?;
    inventory::seed_product_categories(company.id).await?;
    catalog::seed_catalog(company.id).await?;
    marketing::seed_member_discounts(company.id).await?;
    local_dev::seed_local_dev_users(company.id).await?;

    Ok(())
}
