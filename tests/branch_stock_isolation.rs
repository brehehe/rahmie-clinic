//! Stock deduction must never reach into another branch's warehouse.
//!
//! The FEFO lookup in `deduct_single_product_stock` orders the owning branch first but does not
//! stop there, so a sale in one branch can silently consume another branch's stock. That makes the
//! stock report of the other branch wrong, and it means a branch with no stock can still sell.

use app::actions::pharmacy_pos::{DirectSaleInput, DirectSaleLine, create_direct_pharmacy_sale};
use app::models::{Branch, Product, ProductStock, User, Warehouse};
use laravel::db;
use laravel::testing::prelude::*;

async fn product_with_stock() -> laravel::Result<Product> {
    Product::query()
        .filter(Product::sku.eq("CR-0001"))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn on_hand(branch_id: laravel::str::Uuid, product_id: laravel::str::Uuid) -> laravel::Result<i32> {
    let rows: Option<i32> = db::query!(
        "SELECT COALESCE(SUM(ps.on_hand_qty), 0)::int4 AS total
         FROM product_stocks ps
         INNER JOIN warehouses w ON w.id = ps.warehouse_id
         WHERE w.branch_id = {branch_id} AND ps.product_id = {product_id}"
    )
    .scalar()
    .await?;
    Ok(rows.unwrap_or(0))
}

/// Gives the given branch its own warehouse holding `qty` of the product, so the test controls
/// exactly which branch has stock.
async fn stock_branch(branch: &Branch, product_id: laravel::str::Uuid, qty: i32) -> laravel::Result<()> {
    let warehouse = laravel::model::create!(Warehouse {
        company_id: branch.company_id,
        branch_id: Some(branch.id),
        code: format!("WH-TEST-{}", &branch.code),
        name: format!("Gudang Uji {}", branch.code),
        warehouse_type: "branch".to_string(),
        is_active: true,
    })
    .await?;

    laravel::model::create!(ProductStock {
        warehouse_id: warehouse.id,
        product_id,
        on_hand_qty: qty,
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn a_sale_in_one_branch_does_not_consume_another_branchs_stock() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let product = product_with_stock().await?;
        let cerme = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
        // A second branch exists in the seed; give it its own stock.
        let other = Branch::query()
            .filter(Branch::code.ne("01") & Branch::is_active.eq(true))
            .first()
            .await?;
        let Some(other) = other else {
            return Ok(());
        };

        let other_before = on_hand(other.id, product.id).await?;
        stock_branch(&other, product.id, 50).await?;
        let other_after_setup = on_hand(other.id, product.id).await?;
        assert_eq!(other_after_setup, other_before + 50);

        let pharmacist = User::query()
            .filter(User::username.eq("apotek.cerme"))
            .first()
            .await?
            .unwrap();

        // Sell 10 in Cerme; Cerme has stock, so the sale should not need the other branch.
        create_direct_pharmacy_sale(DirectSaleInput {
            branch: cerme.clone(),
            pharmacist_id: pharmacist.id,
            patient_id: None,
            recommended_by_employee_id: None,
            customer_name: "Walk-in".to_string(),
            customer_phone: "0812".to_string(),
            items: vec![DirectSaleLine {
                product_id: Some(product.id),
                product_name: product.name.clone(),
                qty: 10,
            }],
        })
        .await?;

        let other_end = on_hand(other.id, product.id).await?;
        assert_eq!(
            other_end, other_after_setup,
            "stok cabang lain berkurang padahal penjualan terjadi di cabang berbeda"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_branch_without_stock_cannot_sell_by_draining_another_branch() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let product = product_with_stock().await?;
        let other = Branch::query()
            .filter(Branch::code.ne("01") & Branch::is_active.eq(true))
            .first()
            .await?;
        let Some(other) = other else {
            return Ok(());
        };
        // Only the other branch has stock; this branch has none.
        stock_branch(&other, product.id, 100).await?;

        let empty = Branch::query()
            .filter(Branch::code.ne("01") & Branch::is_active.eq(true) & Branch::id.ne(other.id))
            .first()
            .await?;
        let Some(empty) = empty else {
            return Ok(());
        };
        assert_eq!(on_hand(empty.id, product.id).await?, 0);

        let pharmacist = User::query()
            .filter(User::username.eq("apotek.cerme"))
            .first()
            .await?
            .unwrap();

        // Selling from a branch that holds none of this product must fail, not borrow.
        let sold = create_direct_pharmacy_sale(DirectSaleInput {
            branch: empty.clone(),
            pharmacist_id: pharmacist.id,
            patient_id: None,
            recommended_by_employee_id: None,
            customer_name: "Walk-in".to_string(),
            customer_phone: "0812".to_string(),
            items: vec![DirectSaleLine {
                product_id: Some(product.id),
                product_name: product.name.clone(),
                qty: 1,
            }],
        })
        .await;

        assert!(
            sold.is_err(),
            "cabang tanpa stok berhasil menjual dengan mengambil stok cabang lain: {:?}",
            sold.map(|(o, i)| (o.bill_number, i.invoice_number, i.grand_total))
        );
        let other_end = on_hand(other.id, product.id).await?;
        assert!(other_end >= 100, "stok cabang lain terpakai: {other_end}");
        Ok(())
    })
    .await
}
