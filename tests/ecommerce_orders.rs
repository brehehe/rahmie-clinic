use app::models::{Product, User};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn online_orders_use_catalog_prices_and_follow_manual_fulfillment_states() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, product, foreign_product) = app
        .scope(async || -> laravel::Result<_> {
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let mut product = Product::query()
                .filter(Product::sku.eq("CR-0001"))
                .first()
                .await?
                .unwrap();
            laravel::model::update!(product {
                sell_price: "12999.99".parse::<Decimal>().unwrap()
            })
            .await?;
            let company = laravel::model::create!(app::models::Company {
                code: "ONLINE-OTHER".to_string(),
                name: "Perusahaan lain".to_string(),
            })
            .await?;
            let foreign = laravel::model::create!(Product {
                company_id: company.id,
                sku: "ONLINE-FOREIGN".to_string(),
                name: "Produk perusahaan lain".to_string(),
                sell_price: Decimal::from(10_000),
            })
            .await?;
            Ok((admin, product, foreign))
        })
        .await?;

    let order = |pid: Uuid| {
        json!({
            "customer_name": "Pembeli Uji Online", "customer_phone": "081212340000",
            "items": [{"product_id": pid,"qty": 3,"unit_price": 1}],
        })
    };
    app.post("/ecommerce/orders")
        .acting_as(&admin)
        .json(order(foreign_product.id))
        .await
        .assert_not_found();
    app.post("/ecommerce/orders")
        .acting_as(&admin)
        .json(order(product.id))
        .await
        .assert_redirect();

    let order_id = app
        .scope(async || -> laravel::Result<_> {
            let row =
                db::query!("SELECT id, grand_total FROM online_orders WHERE customer_name = 'Pembeli Uji Online'")
                    .select()
                    .await?;
            assert_eq!(row.len(), 1);
            assert_eq!(
                row[0].try_get::<Decimal>("grand_total")?,
                "38999.97".parse::<Decimal>().unwrap()
            );
            row[0].try_get::<Uuid>("id")
        })
        .await?;
    let url = format!("/ecommerce/orders/{order_id}/status");
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"fulfillment_status": "packing"}))
        .await
        .assert_status(409);
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"payment_status": "unknown"}))
        .await
        .assert_status(422);
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"payment_status": "paid", "fulfillment_status": "packing"}))
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"fulfillment_status": "shipped"}))
        .await
        .assert_status(422);
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"fulfillment_status": "shipped", "tracking_number": "RESI-UJI"}))
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"fulfillment_status": "delivered"}))
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&admin)
        .json(json!({"payment_status": "cancelled"}))
        .await
        .assert_status(409);
    app.assert_database_has(
        "online_orders",
        json!({
            "id": order_id,
            "payment_status": "paid",
            "fulfillment_status": "delivered",
            "tracking_number": "RESI-UJI",
        }),
    )
    .await;
    Ok(())
}
