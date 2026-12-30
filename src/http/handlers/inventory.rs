use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::inventory::{
    CreateProductInput, CreatePurchaseInput, CreateSupplierInput, PurchaseLineInput, approve_goods_receipt,
    approve_stock_opname, approve_stock_transfer, cancel_purchase_order, create_goods_receipt_from_po,
    create_inventory_product, create_inventory_supplier, create_purchase_order_full, create_stock_opname,
    create_stock_transfer, dispatch_stock_transfer, get_opname_detail, get_product_detail, get_purchase_catalog,
    get_purchase_detail, get_receipt_detail, get_supplier_detail, get_transfer_detail, list_mutations_data,
    list_opnames_data, list_products_and_categories, list_purchases_data, list_receipts_data, list_receivable_pos_data,
    list_stock_movements_filtered, list_stocks_workspace, list_suppliers_data, receive_purchase_order,
    receive_stock_transfer, reject_goods_receipt, submit_purchase_order,
    update_inventory_product, update_inventory_supplier, update_product_prices_only, update_purchase_order,
};
use crate::actions::rbac::{require_permission, require_warehouse_access, warehouse_ids_for_user};
use crate::models::{Branch, StockOpname, StockTransfer, User};

#[laravel::query]
pub struct StockFilters {
    pub warehouse_id: Option<Uuid>,
    pub search: Option<String>,
    pub tab: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProductForm {
    pub category_id: Option<Uuid>,
    #[validate(
        required.message("SKU produk wajib diisi."),
        max_length(64).message("SKU produk maksimal 64 karakter.")
    )]
    pub sku: String,
    #[validate(
        required.message("Nama produk wajib diisi."),
        max_length(255).message("Nama produk maksimal 255 karakter.")
    )]
    pub name: String,
    #[validate(
        required.message("Satuan produk wajib diisi."),
        max_length(32).message("Satuan produk maksimal 32 karakter.")
    )]
    pub unit: String,
    pub purchase_price: Decimal,
    pub sell_price: Decimal,
    #[serde(default)]
    pub min_stock: i32,
    #[serde(default)]
    pub requires_prescription: bool,
    #[serde(default)]
    pub track_expiry: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSupplierForm {
    #[validate(
        required.message("Kode supplier wajib diisi."),
        max_length(64).message("Kode supplier maksimal 64 karakter.")
    )]
    pub code: String,
    #[validate(
        required.message("Nama supplier wajib diisi."),
        max_length(255).message("Nama supplier maksimal 255 karakter.")
    )]
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    #[serde(default)]
    pub payment_terms_days: i32,
}

#[laravel::input]
pub struct PurchaseLineForm {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_cost: Decimal,
    #[serde(default)]
    pub discount_amount: Decimal,
    pub batch_number: Option<String>,
    pub expired_date: Option<String>,
}

#[laravel::query]
pub struct PurchaseFilters {
    pub warehouse_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StorePurchaseForm {
    #[validate(required)]
    pub warehouse_id: Uuid,
    #[validate(required)]
    pub supplier_id: Uuid,
    pub delivery_note_no: Option<String>,
    #[serde(default = "default_discount_type")]
    pub discount_type: String,
    #[serde(default)]
    pub discount_value: Decimal,
    #[serde(default)]
    pub tax_percent: Decimal,
    #[serde(default)]
    pub shipping_cost: Decimal,
    pub payment_terms: Option<String>,
    pub expected_date: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub submit_order: bool,
    pub items: Vec<PurchaseLineForm>,
}

fn default_discount_type() -> String {
    "nominal".to_string()
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReceivePurchaseForm {
    pub delivery_note_no: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreReceiptForm {
    pub purchase_order_id: Uuid,
    pub delivery_note_no: Option<String>,
}

#[laravel::input]
pub struct TransferLineForm {
    pub product_id: Uuid,
    pub qty_sent: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTransferForm {
    #[validate(required)]
    pub source_warehouse_id: Uuid,
    #[validate(required)]
    pub destination_warehouse_id: Uuid,
    pub items: Vec<TransferLineForm>,
}

#[laravel::input]
pub struct OpnameLineForm {
    pub product_id: Uuid,
    pub physical_qty: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreOpnameForm {
    #[validate(required)]
    pub warehouse_id: Uuid,
    #[validate(required, max_length(255))]
    pub pic_name: String,
    pub notes: Option<String>,
    pub items: Vec<OpnameLineForm>,
}

async fn resolve_company_id(session: &Session, user: &User) -> laravel::Result<Uuid> {
    if let Some(cid) = user.company_id {
        return Ok(cid);
    }
    let bid = session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
        .ok_or_else(|| laravel::abort(422))?;
    Branch::query()
        .filter(Branch::id.eq(bid))
        .first()
        .await?
        .map(|b| b.company_id)
        .ok_or_else(|| laravel::abort(404))
}

pub async fn stocks(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;

    if let Some(warehouse_id) = filters.warehouse_id {
        require_warehouse_access(user.id, warehouse_id).await?;
    }
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let data = list_stocks_workspace(&allowed, filters.warehouse_id, filters.search.as_deref()).await?;

    Ok(inertia::render(
        "inventory/Stocks",
        props! {
            stocks => data.stocks,
            purchases => data.purchases,
            products => data.products,
            suppliers => data.suppliers,
            movements => data.movements,
            warehouses => data.warehouses,
            categories => data.categories,
            summary => data.summary,
            filters => props! {
                warehouse_id => filters.warehouse_id,
                search => filters.search,
                tab => filters.tab,
            },
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePriceForm {
    pub purchase_price: Decimal,
    pub sell_price: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreManualMovementForm {
    #[validate(required)]
    pub warehouse_id: Uuid,
    #[validate(required)]
    pub product_id: Uuid,
    pub qty: i32,
    pub movement_type: Option<String>,
}

pub async fn products(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let (products, categories) = list_products_and_categories(filters.search.as_deref()).await?;
    Ok(inertia::render(
        "inventory/Products",
        props! {
            products,
            categories,
            filters => props! { search => filters.search },
        },
    ))
}

pub async fn create_product(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.manage").await?;
    let (_, categories) = list_products_and_categories(None).await?;
    Ok(inertia::render("inventory/ProductCreate", props! { categories }))
}

pub async fn show_product(
    Authenticated(user): Authenticated<User>,
    Params(product): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let item = get_product_detail(product).await?;
    Ok(inertia::render("inventory/ProductDetail", props! { product => item }))
}

pub async fn edit_product(
    Authenticated(user): Authenticated<User>,
    Params(product): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.manage").await?;
    let (item_res, cat_res) = tokio::join!(get_product_detail(product), list_products_and_categories(None),);
    let item = item_res?;
    let (_, categories) = cat_res?;
    Ok(inertia::render(
        "inventory/ProductEdit",
        props! { product => item, categories },
    ))
}

pub async fn update_product(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(product): Params<Uuid>,
    Valid(input): Valid<StoreProductForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    let company_id = resolve_company_id(&session, &user).await?;
    update_inventory_product(
        product,
        CreateProductInput {
            company_id,
            category_id: input.category_id,
            sku: input.sku,
            name: input.name,
            unit: input.unit,
            purchase_price: input.purchase_price,
            sell_price: input.sell_price,
            min_stock: input.min_stock,
            requires_prescription: input.requires_prescription,
            track_expiry: input.track_expiry,
        },
    )
    .await?;
    Ok(Redirect::to(format!("/inventory/products/{product}")))
}

pub async fn prices(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let (products, _) = list_products_and_categories(filters.search.as_deref()).await?;
    Ok(inertia::render(
        "inventory/Prices",
        props! {
            products,
            filters => props! { search => filters.search },
        },
    ))
}

pub async fn update_price(
    Authenticated(user): Authenticated<User>,
    Params(product): Params<Uuid>,
    Valid(input): Valid<UpdatePriceForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    update_product_prices_only(product, input.purchase_price, input.sell_price).await?;
    Ok(Redirect::back())
}

pub async fn suppliers(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let suppliers = list_suppliers_data(filters.search.as_deref()).await?;
    Ok(inertia::render(
        "inventory/Suppliers",
        props! {
            suppliers,
            filters => props! { search => filters.search },
        },
    ))
}

pub async fn create_supplier(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.manage").await?;
    Ok(inertia::render("inventory/SupplierCreate", props! {}))
}

pub async fn show_supplier(
    Authenticated(user): Authenticated<User>,
    Params(supplier): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let item = get_supplier_detail(supplier).await?;
    Ok(inertia::render("inventory/SupplierDetail", props! { supplier => item }))
}

pub async fn edit_supplier(
    Authenticated(user): Authenticated<User>,
    Params(supplier): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.manage").await?;
    let item = get_supplier_detail(supplier).await?;
    Ok(inertia::render("inventory/SupplierEdit", props! { supplier => item }))
}

pub async fn update_supplier(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(supplier): Params<Uuid>,
    Valid(input): Valid<StoreSupplierForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    let company_id = resolve_company_id(&session, &user).await?;
    update_inventory_supplier(
        supplier,
        CreateSupplierInput {
            company_id,
            code: input.code,
            name: input.name,
            contact_name: input.contact_name,
            phone: input.phone,
            email: input.email,
            address: input.address,
            payment_terms_days: input.payment_terms_days,
        },
    )
    .await?;
    Ok(Redirect::to(format!("/inventory/suppliers/{supplier}")))
}

pub async fn receipts(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let receipts = list_receipts_data(filters.search.as_deref()).await?;
    Ok(inertia::render(
        "inventory/Receipts",
        props! {
            receipts,
            filters => props! { search => filters.search },
        },
    ))
}

pub async fn create_receipt(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.receive").await?;
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let pending_pos = list_receivable_pos_data(&allowed).await?;
    Ok(inertia::render(
        "inventory/ReceiptCreate",
        props! { pendingPos => pending_pos },
    ))
}

pub async fn store_receipt(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreReceiptForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.receive").await?;
    let gr_id = create_goods_receipt_from_po(input.purchase_order_id, user.id, input.delivery_note_no).await?;
    Ok(Redirect::to(format!("/inventory/receipts/{gr_id}")))
}

pub async fn approve_receipt(
    Authenticated(user): Authenticated<User>,
    Params(receipt): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.receive").await?;
    let detail = get_receipt_detail(receipt).await?;
    let warehouse_id = detail
        .receipt
        .warehouse_id
        .parse::<Uuid>()
        .map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, warehouse_id).await?;
    approve_goods_receipt(receipt, user.id).await?;
    Ok(Redirect::back())
}

pub async fn reject_receipt(
    Authenticated(user): Authenticated<User>,
    Params(receipt): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.receive").await?;
    let detail = get_receipt_detail(receipt).await?;
    let warehouse_id = detail
        .receipt
        .warehouse_id
        .parse::<Uuid>()
        .map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, warehouse_id).await?;
    reject_goods_receipt(receipt, user.id).await?;
    Ok(Redirect::back())
}

pub async fn show_receipt(
    Authenticated(user): Authenticated<User>,
    Params(receipt): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let detail = get_receipt_detail(receipt).await?;
    let warehouse_id = detail
        .receipt
        .warehouse_id
        .parse::<Uuid>()
        .map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, warehouse_id).await?;
    Ok(inertia::render(
        "inventory/ReceiptDetail",
        props! {
            receipt => detail.receipt,
            items => detail.items,
            movements => detail.movements,
        },
    ))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TransferWarehouseStock {
    warehouse_id: String,
    product_id: String,
    on_hand_qty: i32,
    reserved_qty: i32,
    quarantined_qty: i32,
    available_qty: i32,
}

pub async fn create_transfer(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let data = list_mutations_data(&allowed).await?;
    let stock_rows = if allowed.is_empty() {
        Vec::new()
    } else {
        laravel::db::query!(
            "SELECT ps.warehouse_id::text AS warehouse_id,
                    ps.product_id::text AS product_id,
                    COALESCE(SUM(ps.on_hand_qty), 0)::int4 AS on_hand_qty,
                    COALESCE(SUM(ps.reserved_qty), 0)::int4 AS reserved_qty,
                    COALESCE(SUM(ps.quarantined_qty), 0)::int4 AS quarantined_qty,
                    COALESCE(SUM(
                        CASE
                            WHEN pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE
                            THEN GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0)
                            ELSE 0
                        END
                    ), 0)::int4 AS available_qty
             FROM product_stocks ps
             LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
             WHERE ps.warehouse_id IN ({...allowed})
             GROUP BY ps.warehouse_id, ps.product_id"
        )
        .select()
        .await
        .unwrap_or_default()
    };
    let stocks: Vec<TransferWarehouseStock> = stock_rows
        .into_iter()
        .map(|r| TransferWarehouseStock {
            warehouse_id: r.try_get("warehouse_id").unwrap_or_default(),
            product_id: r.try_get("product_id").unwrap_or_default(),
            on_hand_qty: r.try_get("on_hand_qty").unwrap_or(0),
            reserved_qty: r.try_get("reserved_qty").unwrap_or(0),
            quarantined_qty: r.try_get("quarantined_qty").unwrap_or(0),
            available_qty: r.try_get("available_qty").unwrap_or(0),
        })
        .collect();
    Ok(inertia::render(
        "inventory/TransferCreate",
        props! { warehouses => data.warehouses, products => data.products, stocks },
    ))
}

pub async fn show_transfer(
    Authenticated(user): Authenticated<User>,
    Params(transfer): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let item = get_transfer_detail(transfer).await?;
    let source = item
        .source_warehouse_id
        .parse::<Uuid>()
        .map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, source).await?;
    Ok(inertia::render("inventory/TransferDetail", props! { transfer => item }))
}

pub async fn create_opname(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.adjust").await?;
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let data = list_opnames_data(&allowed).await?;
    Ok(inertia::render(
        "inventory/OpnameCreate",
        props! { warehouses => data.warehouses, products => data.products },
    ))
}

pub async fn show_opname(
    Authenticated(user): Authenticated<User>,
    Params(opname): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    let item = get_opname_detail(opname).await?;
    let warehouse_id = item.warehouse_id.parse::<Uuid>().map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, warehouse_id).await?;
    Ok(inertia::render("inventory/OpnameDetail", props! { opname => item }))
}

pub async fn stock_in(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    if let Some(warehouse_id) = filters.warehouse_id {
        require_warehouse_access(user.id, warehouse_id).await?;
    }
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let (movements, warehouses, _) =
        list_stock_movements_filtered(&allowed, "in", filters.warehouse_id, filters.search.as_deref()).await?;
    Ok(inertia::render(
        "inventory/StockMovements",
        props! {
            direction => "in",
            movements,
            warehouses,
            filters => props! { warehouse_id => filters.warehouse_id, search => filters.search },
        },
    ))
}

pub async fn create_stock_in(Authenticated(_user): Authenticated<User>) -> laravel::Result<Redirect> {
    Ok(Redirect::to("/inventory/stock-in"))
}

pub async fn store_stock_in(
    Authenticated(_user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    Err(laravel::abort_with(
        403,
        "Input manual stok masuk dinonaktifkan. Gunakan Penerimaan PO, Mutasi Gudang, atau Stock Opname.",
    ))
}

pub async fn stock_out(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;
    if let Some(warehouse_id) = filters.warehouse_id {
        require_warehouse_access(user.id, warehouse_id).await?;
    }
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let (movements, warehouses, _) =
        list_stock_movements_filtered(&allowed, "out", filters.warehouse_id, filters.search.as_deref()).await?;
    Ok(inertia::render(
        "inventory/StockMovements",
        props! {
            direction => "out",
            movements,
            warehouses,
            filters => props! { warehouse_id => filters.warehouse_id, search => filters.search },
        },
    ))
}

pub async fn create_stock_out(Authenticated(_user): Authenticated<User>) -> laravel::Result<Redirect> {
    Ok(Redirect::to("/inventory/stock-out"))
}

pub async fn store_stock_out(
    Authenticated(_user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    Err(laravel::abort_with(
        403,
        "Input manual stok keluar dinonaktifkan. Gunakan Penjualan POS/Apotek, Mutasi Gudang, atau Stock Opname.",
    ))
}

pub async fn store_product(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreProductForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    let company_id = resolve_company_id(&session, &user).await?;
    create_inventory_product(CreateProductInput {
        company_id,
        category_id: input.category_id,
        sku: input.sku,
        name: input.name,
        unit: input.unit,
        purchase_price: input.purchase_price,
        sell_price: input.sell_price,
        min_stock: input.min_stock,
        requires_prescription: input.requires_prescription,
        track_expiry: input.track_expiry,
    })
    .await?;
    Ok(Redirect::back())
}

pub async fn store_supplier(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreSupplierForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    let company_id = resolve_company_id(&session, &user).await?;
    create_inventory_supplier(CreateSupplierInput {
        company_id,
        code: input.code,
        name: input.name,
        contact_name: input.contact_name,
        phone: input.phone,
        email: input.email,
        address: input.address,
        payment_terms_days: input.payment_terms_days,
    })
    .await?;
    Ok(Redirect::back())
}

pub async fn purchases(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PurchaseFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;

    if let Some(warehouse_id) = filters.warehouse_id {
        require_warehouse_access(user.id, warehouse_id).await?;
    }
    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let data = list_purchases_data(
        &allowed,
        filters.warehouse_id,
        filters.status.as_deref(),
        filters.search.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "inventory/Purchases",
        props! {
            purchases => data.purchases,
            warehouses => data.warehouses,
            suppliers => data.suppliers,
            summary => data.summary,
            filters => props! {
                warehouse_id => filters.warehouse_id,
                status => filters.status,
                search => filters.search,
            },
        },
    ))
}

pub async fn create_purchase(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.manage").await?;

    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let catalog = get_purchase_catalog(&allowed).await?;

    Ok(inertia::render(
        "inventory/PurchaseCreate",
        props! {
            warehouses => catalog.warehouses,
            suppliers => catalog.suppliers,
            products => catalog.products,
        },
    ))
}

pub async fn store_purchase(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StorePurchaseForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    require_warehouse_access(user.id, input.warehouse_id).await?;

    let po_id = create_purchase_order_full(
        CreatePurchaseInput {
            warehouse_id: input.warehouse_id,
            supplier_id: input.supplier_id,
            actor_id: user.id,
            delivery_note_no: input.delivery_note_no,
            discount_type: input.discount_type,
            discount_value: input.discount_value,
            tax_percent: input.tax_percent,
            shipping_cost: input.shipping_cost,
            payment_terms: input.payment_terms,
            expected_date: input.expected_date,
            notes: input.notes,
            items: input
                .items
                .into_iter()
                .map(|l| PurchaseLineInput {
                    product_id: l.product_id,
                    qty: l.qty,
                    unit_cost: l.unit_cost,
                    discount_amount: l.discount_amount,
                    batch_number: l.batch_number,
                    expired_date: l.expired_date,
                })
                .collect(),
        },
        input.submit_order,
    )
    .await?;

    Ok(Redirect::to(format!("/inventory/purchases/{po_id}")))
}

pub async fn show_purchase(
    Authenticated(user): Authenticated<User>,
    Params(purchase_order): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;

    let purchase = get_purchase_detail(purchase_order).await?;
    let warehouse_id = purchase.warehouse_id.parse::<Uuid>().map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, warehouse_id).await?;

    Ok(inertia::render("inventory/PurchaseDetail", props! { purchase }))
}

pub async fn edit_purchase(
    Authenticated(user): Authenticated<User>,
    Params(purchase_order): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.manage").await?;

    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let (purchase_res, catalog_res) =
        tokio::join!(get_purchase_detail(purchase_order), get_purchase_catalog(&allowed),);
    let purchase = purchase_res?;
    let warehouse_id = purchase.warehouse_id.parse::<Uuid>().map_err(|_| laravel::abort(404))?;
    require_warehouse_access(user.id, warehouse_id).await?;
    if !purchase.can_edit {
        return Err(laravel::abort(409));
    }
    let catalog = catalog_res?;

    Ok(inertia::render(
        "inventory/PurchaseEdit",
        props! {
            purchase,
            warehouses => catalog.warehouses,
            suppliers => catalog.suppliers,
            products => catalog.products,
        },
    ))
}

pub async fn update_purchase(
    Authenticated(user): Authenticated<User>,
    Params(purchase_order): Params<Uuid>,
    Valid(input): Valid<StorePurchaseForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;
    require_warehouse_access(user.id, input.warehouse_id).await?;

    update_purchase_order(
        purchase_order,
        CreatePurchaseInput {
            warehouse_id: input.warehouse_id,
            supplier_id: input.supplier_id,
            actor_id: user.id,
            delivery_note_no: input.delivery_note_no,
            discount_type: input.discount_type,
            discount_value: input.discount_value,
            tax_percent: input.tax_percent,
            shipping_cost: input.shipping_cost,
            payment_terms: input.payment_terms,
            expected_date: input.expected_date,
            notes: input.notes,
            items: input
                .items
                .into_iter()
                .map(|l| PurchaseLineInput {
                    product_id: l.product_id,
                    qty: l.qty,
                    unit_cost: l.unit_cost,
                    discount_amount: l.discount_amount,
                    batch_number: l.batch_number,
                    expired_date: l.expired_date,
                })
                .collect(),
        },
    )
    .await?;

    Ok(Redirect::to(format!("/inventory/purchases/{purchase_order}")))
}

pub async fn order_purchase(
    Authenticated(user): Authenticated<User>,
    Params(purchase_order): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.transfer").await?;

    submit_purchase_order(purchase_order, user.id).await?;
    Ok(Redirect::back())
}

pub async fn receive_purchase(
    Authenticated(user): Authenticated<User>,
    Params(purchase_order): Params<Uuid>,
    Valid(input): Valid<ReceivePurchaseForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.receive").await?;

    // "Terima" creates the pending receipt; stock is booked by its approval.
    let gr_id = receive_purchase_order(purchase_order, user.id, input.delivery_note_no).await?;
    Ok(Redirect::to(format!("/inventory/receipts/{gr_id}")))
}

pub async fn cancel_purchase(
    Authenticated(user): Authenticated<User>,
    Params(purchase_order): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.manage").await?;

    cancel_purchase_order(purchase_order, user.id).await?;
    Ok(Redirect::back())
}

pub async fn mutations(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;

    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let data = list_mutations_data(&allowed).await?;

    Ok(inertia::render(
        "inventory/Mutations",
        props! {
            transfers => data.transfers,
            warehouses => data.warehouses,
            products => data.products,
        },
    ))
}

pub async fn store_transfer(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTransferForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.transfer").await?;
    let user_id = user.id;
    require_warehouse_access(user_id, input.source_warehouse_id).await?;
    require_warehouse_access(user.id, input.destination_warehouse_id).await?;

    create_stock_transfer(
        input.source_warehouse_id,
        input.destination_warehouse_id,
        user.id,
        input.items.into_iter().map(|i| (i.product_id, i.qty_sent)).collect(),
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn approve_transfer(
    Authenticated(user): Authenticated<User>,
    transfer: StockTransfer,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.approve").await?;
    require_warehouse_access(user.id, transfer.source_warehouse_id).await?;

    approve_stock_transfer(transfer.id, user.id).await?;

    Ok(Redirect::back())
}

pub async fn dispatch_transfer(
    Authenticated(user): Authenticated<User>,
    transfer: StockTransfer,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.transfer").await?;
    require_warehouse_access(user.id, transfer.source_warehouse_id).await?;

    dispatch_stock_transfer(transfer.id, user.id).await?;

    Ok(Redirect::back())
}

pub async fn receive_transfer(
    Authenticated(user): Authenticated<User>,
    transfer: StockTransfer,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.receive").await?;
    require_warehouse_access(user.id, transfer.destination_warehouse_id).await?;

    receive_stock_transfer(transfer.id, user.id).await?;

    Ok(Redirect::back())
}

pub async fn opnames(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "inventory.view").await?;

    let allowed = warehouse_ids_for_user(user.id, None).await?;
    let data = list_opnames_data(&allowed).await?;

    Ok(inertia::render(
        "inventory/Opnames",
        props! {
            opnames => data.opnames,
            warehouses => data.warehouses,
            products => data.products,
        },
    ))
}

pub async fn store_opname(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreOpnameForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.adjust").await?;
    require_warehouse_access(user.id, input.warehouse_id).await?;

    create_stock_opname(
        input.warehouse_id,
        input.pic_name,
        input.notes,
        user.id,
        input
            .items
            .into_iter()
            .map(|i| (i.product_id, i.physical_qty))
            .collect(),
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn approve_opname(
    Authenticated(user): Authenticated<User>,
    opname: StockOpname,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "inventory.approve").await?;
    require_warehouse_access(user.id, opname.warehouse_id).await?;

    approve_stock_opname(opname.id, user.id).await?;

    Ok(Redirect::back())
}
