use app::actions::inventory::{
    CreatePurchaseInput, PurchaseLineInput, approve_goods_receipt, approve_stock_transfer, cancel_purchase_order,
    create_goods_receipt_from_po, create_stock_transfer, dispatch_stock_transfer, list_receivable_pos_data,
    receive_stock_transfer, reject_goods_receipt, submit_purchase_order,
};
use app::models::{Branch, Product, ProductBatch, ProductStock, Supplier, User, Warehouse};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn supplier(company_id: laravel::str::Uuid) -> laravel::Result<laravel::str::Uuid> {
    match Supplier::query().first().await? {
        Some(supplier) => Ok(supplier.id),
        None => Ok(laravel::model::create!(Supplier {
            company_id,
            code: "SUP-TEST".to_string(),
            name: "Pemasok Uji".to_string(),
        })
        .await?
        .id),
    }
}

async fn setup() -> laravel::Result<(User, User, Branch, Warehouse, Product)> {
    let maker = User::query()
        .filter(User::username.eq("gudang.cerme"))
        .first()
        .await?
        .unwrap();
    let checker = User::query()
        .filter(User::username.eq("admin.cerme"))
        .first()
        .await?
        .unwrap();
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let warehouse = Warehouse::query()
        .filter(Warehouse::code.eq("WH-CTR-01"))
        .first()
        .await?
        .unwrap();
    let product = Product::query()
        .filter(Product::sku.eq("CR-0001"))
        .first()
        .await?
        .unwrap();
    Ok((maker, checker, branch, warehouse, product))
}

fn purchase_input(
    warehouse_id: laravel::str::Uuid,
    supplier_id: laravel::str::Uuid,
    actor_id: laravel::str::Uuid,
    product_id: laravel::str::Uuid,
    qty: i32,
    batch_number: Option<&str>,
) -> CreatePurchaseInput {
    CreatePurchaseInput {
        warehouse_id,
        supplier_id,
        actor_id,
        delivery_note_no: None,
        discount_type: "nominal".to_string(),
        discount_value: Decimal::from(0),
        tax_percent: Decimal::from(0),
        shipping_cost: Decimal::from(0),
        payment_terms: None,
        expected_date: None,
        notes: None,
        items: vec![PurchaseLineInput {
            product_id,
            qty,
            unit_cost: Decimal::from(85_000),
            discount_amount: Decimal::from(0),
            batch_number: batch_number.map(str::to_string),
            expired_date: None,
        }],
    }
}

async fn on_hand(warehouse_id: laravel::str::Uuid, product_id: laravel::str::Uuid) -> laravel::Result<i32> {
    let row = ProductStock::query()
        .filter(ProductStock::warehouse_id.eq(warehouse_id) & ProductStock::product_id.eq(product_id))
        .first()
        .await?;
    Ok(row.map(|r| r.on_hand_qty).unwrap_or(0))
}

#[laravel::test]
async fn submit_only_advances_status_and_stock_waits_for_receipt_approval() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, _branch, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;

        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(warehouse.id, supplier_id, checker.id, product.id, 10, Some("BATCH-A")),
            false,
        )
        .await?;

        assert!(list_receivable_pos_data(&[warehouse.id]).await?.is_empty());

        // Submitting moves the PO to approved but creates no receipt and no stock.
        submit_purchase_order(po_id, checker.id).await?;
        let po_status: String = laravel::db::query!("SELECT status FROM purchase_orders WHERE id = {po_id}")
            .scalar()
            .await?
            .unwrap();
        assert_eq!(po_status, "approved");
        assert_eq!(on_hand(warehouse.id, product.id).await?, 0);

        let options = list_receivable_pos_data(&[warehouse.id]).await?;
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].id, po_id.to_string());
        assert_eq!(options[0].items.len(), 1);

        // Creating the receipt is a separate step and still does not move stock.
        let gr_id = create_goods_receipt_from_po(po_id, checker.id, None).await?;
        assert_eq!(on_hand(warehouse.id, product.id).await?, 0);

        assert!(list_receivable_pos_data(&[warehouse.id]).await?.is_empty());

        // Approving books the receipt once.
        approve_goods_receipt(gr_id, checker.id).await?;
        assert_eq!(on_hand(warehouse.id, product.id).await?, 10);

        // Retrying approval is refused and does not double the stock.
        let retry = approve_goods_receipt(gr_id, checker.id).await;
        assert!(retry.is_err(), "second approval must be rejected");
        assert_eq!(on_hand(warehouse.id, product.id).await?, 10);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn receipt_requires_an_approved_purchase_order() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let rejected = app
        .scope(async || -> laravel::Result<()> {
            let (_maker, checker, _branch, warehouse, product) = setup().await?;
            let supplier_id = supplier(warehouse.company_id).await?;
            let po_id = app::actions::inventory::create_purchase_order_full(
                purchase_input(warehouse.id, supplier_id, checker.id, product.id, 5, None),
                false,
            )
            .await?;
            // Still draft: receiving is not allowed.
            create_goods_receipt_from_po(po_id, checker.id, None).await?;
            Ok(())
        })
        .await;
    assert!(rejected.is_err());
    Ok(())
}

#[laravel::test]
async fn partial_and_damaged_receipt_keeps_the_po_open() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, _branch, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;

        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(
                warehouse.id,
                supplier_id,
                checker.id,
                product.id,
                10,
                Some("BATCH-PART"),
            ),
            false,
        )
        .await?;
        submit_purchase_order(po_id, checker.id).await?;

        let gr_id = create_goods_receipt_from_po(po_id, checker.id, None).await?;

        // Receive 8 acceptable + 1 damaged of the expected 10.
        laravel::db::query!(
            "UPDATE goods_receipt_items SET qty_received = 8, qty_damaged = 1 WHERE goods_receipt_id = {gr_id}"
        )
        .update()
        .await?;

        approve_goods_receipt(gr_id, checker.id).await?;

        assert_eq!(on_hand(warehouse.id, product.id).await?, 8);
        let stock = ProductStock::query()
            .filter(ProductStock::warehouse_id.eq(warehouse.id) & ProductStock::product_id.eq(product.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stock.quarantined_qty, 1);

        let po_status: String = laravel::db::query!("SELECT status FROM purchase_orders WHERE id = {po_id}")
            .scalar()
            .await?
            .unwrap();
        assert_eq!(po_status, "partially_received");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn transfer_requires_approval_before_dispatch() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (maker, checker, _branch, _central, product) = setup().await?;
        // Use the pharmacy warehouse that actually holds seeded stock.
        let src_wh = Warehouse::query()
            .filter(Warehouse::code.eq("WH-APK-01"))
            .first()
            .await?
            .unwrap();
        let dst_wh = Warehouse::query()
            .filter(Warehouse::code.eq("WH-APK-02"))
            .first()
            .await?
            .unwrap();

        let before = on_hand(src_wh.id, product.id).await?;
        let destination = on_hand(dst_wh.id, product.id).await?;
        let transfer = create_stock_transfer(src_wh.id, dst_wh.id, maker.id, vec![(product.id, 2)]).await?;
        assert_eq!(transfer.status, "draft");

        // A draft cannot be dispatched.
        assert!(dispatch_stock_transfer(transfer.id, maker.id).await.is_err());

        // Maker cannot approve their own transfer.
        assert!(approve_stock_transfer(transfer.id, maker.id).await.is_err());

        let approved = approve_stock_transfer(transfer.id, checker.id).await?;
        assert_eq!(approved.status, "approved");

        let dispatched = dispatch_stock_transfer(transfer.id, maker.id).await?;
        assert_eq!(dispatched.status, "dispatched");
        assert!(dispatch_stock_transfer(transfer.id, maker.id).await.is_err());
        assert_eq!(on_hand(src_wh.id, product.id).await?, before - 2);
        assert_eq!(on_hand(dst_wh.id, product.id).await?, destination);
        receive_stock_transfer(transfer.id, checker.id).await?;
        assert!(receive_stock_transfer(transfer.id, checker.id).await.is_err());
        assert_eq!(on_hand(src_wh.id, product.id).await?, before - 2);
        assert_eq!(on_hand(dst_wh.id, product.id).await?, destination + 2);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn expired_batches_are_never_sold() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, branch, warehouse, product) = setup().await?;
        // A single batch holds all available stock and expires after billing.
        let batch = laravel::model::create!(ProductBatch {
            product_id: product.id,
            batch_number: "EXPIRING-1".to_string(),
            expired_date: Some(laravel::time::civil::Date::constant(2099, 1, 1)),
            cost_price: Decimal::from(1000),
        })
        .await?;
        let product_id = product.id;
        // Drain the other stock so only this batch can satisfy the invoice.
        laravel::db::query!("UPDATE product_stocks SET on_hand_qty = 0 WHERE product_id = {product_id}")
            .update()
            .await?;
        laravel::model::create!(ProductStock {
            warehouse_id: warehouse.id,
            product_id: product.id,
            product_batch_id: Some(batch.id),
            on_hand_qty: 5,
            updated_at: laravel::now(),
        })
        .await?;

        let line = || app::actions::pos::PosInvoiceLineInput {
            item_type: "pharmacy".to_string(),
            source_id: product.id,
            description: product.name.clone(),
            qty: 1,
            discount_amount: None,
            discount_reason: None,
        };
        let invoice = app::actions::pos::create_pos_invoice(branch.id, checker.id, None, vec![line()]).await?;

        let batch_id = batch.id;
        laravel::db::query!("UPDATE product_batches SET expired_date = DATE '2020-01-01' WHERE id = {batch_id}")
            .update()
            .await?;
        assert!(
            app::actions::pos::create_pos_invoice(branch.id, checker.id, None, vec![line()])
                .await
                .is_err(),
            "a new invoice must not offer expired stock"
        );

        open_shift(&branch.id, &checker.id).await?;
        let paid =
            app::actions::pharmacy_pos::process_invoice_payment(app::actions::pharmacy_pos::ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: branch.id,
                cashier_id: checker.id,
                payment_method: "cash".to_string(),
                amount: invoice.grand_total.clone(),
                cash_received: Some(invoice.grand_total.clone()),
                reference_no: None,
                idempotency_key: "inv-expired".to_string(),
                deposit_id: None,
            })
            .await;
        assert!(paid.is_err(), "expired batch must not be deducted/sold");
        laravel::db::query!("UPDATE product_batches SET expired_date = DATE '2099-01-01' WHERE id = {batch_id}")
            .update().await?;
        app::actions::pharmacy_pos::process_invoice_payment(app::actions::pharmacy_pos::ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: branch.id,
            cashier_id: checker.id,
            payment_method: "cash".into(),
            amount: invoice.grand_total.clone(),
            cash_received: Some(invoice.grand_total.clone()),
            reference_no: None,
            idempotency_key: "inv-handover".into(),
            deposit_id: None,
        }).await?;
        let order_id: laravel::str::Uuid = laravel::db::query!(
            "SELECT poi.pharmacy_order_id FROM pharmacy_order_items poi JOIN invoice_items ii ON ii.source_id = poi.id
             WHERE ii.invoice_id = {invoice.id}"
        ).scalar().await?.expect("a paid POS product must appear in the pharmacy queue");
        let stock = || async {
            laravel::db::query!(
                "SELECT on_hand_qty FROM product_stocks WHERE product_batch_id = {batch_id} AND warehouse_id = {warehouse.id}"
            ).scalar::<i32>().await
        };
        assert_eq!(stock().await?, Some(5), "payment must not deduct stock");
        laravel::db::query!("UPDATE product_batches SET expired_date = DATE '2020-01-01' WHERE id = {batch_id}")
            .update().await?;
        assert!(app::actions::pharmacy_pos::handover_pharmacy_order(order_id, branch.id, checker.id, None).await.is_err());
        assert_eq!(stock().await?, Some(5), "failed handover must not deduct stock");
        laravel::db::query!("UPDATE product_batches SET expired_date = DATE '2099-01-01' WHERE id = {batch_id}")
            .update().await?;
        app::actions::pharmacy_pos::handover_pharmacy_order(order_id, branch.id, checker.id, None).await?;
        assert_eq!(stock().await?, Some(4), "handover must deduct the sold item once");


        Ok(())
    })
    .await
}

async fn open_shift(branch_id: &laravel::str::Uuid, user_id: &laravel::str::Uuid) -> laravel::Result<()> {
    app::actions::pos::open_cashier_session(*branch_id, *user_id, Decimal::from(0)).await?;
    Ok(())
}

#[laravel::test]
async fn oversell_is_rejected_instead_of_going_negative() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, branch, warehouse, product) = setup().await?;
        // Drain the warehouse stock, then try to sell more than exists.
        let product_id = product.id;
        laravel::db::query!("UPDATE product_stocks SET on_hand_qty = 0 WHERE product_id = {product_id}")
            .update()
            .await?;

        let invoice = app::actions::pos::create_pos_invoice(
            branch.id,
            checker.id,
            None,
            vec![app::actions::pos::PosInvoiceLineInput {
                item_type: "pharmacy".to_string(),
                source_id: product.id,
                description: product.name.clone(),
                qty: 3,
                discount_amount: None,
                discount_reason: None,
            }],
        )
        .await;
        let invoice = invoice.expect_err("stock validation should reject the invoice");
        let _ = invoice;
        let _ = warehouse;
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_submitted_purchase_order_can_still_be_cancelled() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, _branch, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;
        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(warehouse.id, supplier_id, checker.id, product.id, 4, None),
            false,
        )
        .await?;
        submit_purchase_order(po_id, checker.id).await?;

        // `submit` moves the PO to `approved`, so cancel must accept that status. It used to only
        // accept `draft`/`pending`, which made every submitted PO impossible to cancel.
        cancel_purchase_order(po_id, checker.id).await?;

        let status: String = laravel::db::query!("SELECT status FROM purchase_orders WHERE id = {po_id}")
            .scalar()
            .await?
            .unwrap();
        assert_eq!(status, "cancelled");
        assert_eq!(on_hand(warehouse.id, product.id).await?, 0);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_received_purchase_order_cannot_be_cancelled() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, _branch, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;
        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(warehouse.id, supplier_id, checker.id, product.id, 6, Some("BATCH-CAN")),
            false,
        )
        .await?;
        submit_purchase_order(po_id, checker.id).await?;
        let gr_id = create_goods_receipt_from_po(po_id, checker.id, None).await?;
        approve_goods_receipt(gr_id, checker.id).await?;

        // Stock is already booked, so cancelling the document must be refused.
        let cancelled = cancel_purchase_order(po_id, checker.id).await;
        assert!(cancelled.is_err(), "PO yang sudah diterima tidak boleh dibatalkan");

        let status: String = laravel::db::query!("SELECT status FROM purchase_orders WHERE id = {po_id}")
            .scalar()
            .await?
            .unwrap();
        assert_eq!(status, "received");
        assert_eq!(on_hand(warehouse.id, product.id).await?, 6);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn rejecting_a_pending_receipt_leaves_the_purchase_order_approved() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_maker, checker, _branch, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;
        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(warehouse.id, supplier_id, checker.id, product.id, 3, None),
            false,
        )
        .await?;
        submit_purchase_order(po_id, checker.id).await?;
        let gr_id = create_goods_receipt_from_po(po_id, checker.id, None).await?;

        reject_goods_receipt(gr_id, checker.id).await?;

        // The PO was approved before the receipt existed and stays approved while it waits for a
        // corrected delivery. The old code tried to reset it to `draft` with a filter that never
        // matched, so this asserts the real intent.
        let po_status: String = laravel::db::query!("SELECT status FROM purchase_orders WHERE id = {po_id}")
            .scalar()
            .await?
            .unwrap();
        assert_eq!(po_status, "approved");

        let gr_status: String = laravel::db::query!("SELECT status FROM goods_receipts WHERE id = {gr_id}")
            .scalar()
            .await?
            .unwrap();
        assert_eq!(gr_status, "rejected");
        assert_eq!(on_hand(warehouse.id, product.id).await?, 0);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn combined_purchase_can_be_received_again_after_rejection() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    app.scope(async || -> laravel::Result<()> {
        let (maker, checker, _, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;
        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(warehouse.id, supplier_id, maker.id, product.id, 3, Some("COMBINED")),
            true,
        )
        .await?;
        let receipt = laravel::db::query!(
            "SELECT id FROM goods_receipts WHERE purchase_order_id = {po_id} AND status = 'pending'"
        )
        .scalar::<laravel::str::Uuid>()
        .await?
        .unwrap();
        assert!(list_receivable_pos_data(&[warehouse.id]).await?.is_empty());
        assert!(create_goods_receipt_from_po(po_id, maker.id, None).await.is_err());
        reject_goods_receipt(receipt, checker.id).await?;
        assert!(reject_goods_receipt(receipt, checker.id).await.is_err());
        assert_eq!(on_hand(warehouse.id, product.id).await?, 0);
        let options = list_receivable_pos_data(&[warehouse.id]).await?;
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].id, po_id.to_string());
        let replacement = create_goods_receipt_from_po(po_id, maker.id, None).await?;
        approve_goods_receipt(replacement, checker.id).await?;
        assert!(reject_goods_receipt(replacement, checker.id).await.is_err());
        assert_eq!(on_hand(warehouse.id, product.id).await?, 3);
        assert!(list_receivable_pos_data(&[warehouse.id]).await?.is_empty());
        Ok(())
    })
    .await
}

#[laravel::test]
async fn warehouse_scoped_lists_and_submit_order_populate_items() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (maker, checker, _, warehouse, product) = setup().await?;
        let supplier_id = supplier(warehouse.company_id).await?;
        let allowed = [warehouse.id];

        let catalog = app::actions::inventory::get_purchase_catalog(&allowed).await?;
        assert!(catalog.warehouses.iter().any(|w| w.id == warehouse.id.to_string()));

        let po_id = app::actions::inventory::create_purchase_order_full(
            purchase_input(warehouse.id, supplier_id, maker.id, product.id, 4, Some("AUTO-LPB")),
            true,
        )
        .await?;

        let purchases = app::actions::inventory::list_purchases_data(&allowed, None, None, None).await?;
        assert!(purchases.warehouses.iter().any(|w| w.id == warehouse.id.to_string()));
        assert!(purchases.purchases.iter().any(|p| p.id == po_id.to_string()));

        let receipt = laravel::db::query!(
            "SELECT id FROM goods_receipts WHERE purchase_order_id = {po_id} AND status = 'pending'"
        )
        .scalar::<laravel::str::Uuid>()
        .await?
        .unwrap();
        approve_goods_receipt(receipt, checker.id).await?;
        assert_eq!(on_hand(warehouse.id, product.id).await?, 4);

        let stocks = app::actions::inventory::list_stocks_workspace(&allowed, None, None).await?;
        assert!(stocks.warehouses.iter().any(|w| w.id == warehouse.id.to_string()));
        assert!(stocks.stocks.iter().any(|s| s.product_id == product.id.to_string() && s.on_hand_qty == 4));

        let opnames = app::actions::inventory::list_opnames_data(&allowed).await?;
        assert!(opnames.warehouses.iter().any(|w| w.id == warehouse.id.to_string()));

        let allocations =
            app::actions::ecommerce::list_allocations_data(warehouse.company_id, &allowed, None, None).await?;
        assert!(allocations.warehouses.iter().any(|w| w.id == warehouse.id.to_string()));
        Ok(())
    })
    .await
}
